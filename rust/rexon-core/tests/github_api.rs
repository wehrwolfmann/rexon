//! The shared GitHub API cache (`github_api`): answers reused without a
//! request, conditional requests with `ETag`, the request limit kept for the
//! whole program, and the words for a person when it is used up.
//!
//! The network takes no part: the transport answers from a recorded queue.

use rexon_core::cinnamon_spices::{CondReply, ConditionalNet};
use rexon_core::github_api::*;
use rexon_core::net::{NetError, NetIo};
use std::collections::VecDeque;

const NOW: i64 = 1_765_000_000;
const URL: &str = "https://api.github.com/repos/o/r/git/trees/HEAD?recursive=1";

fn temp_cache(tag: &str) -> String {
    let dir = std::env::temp_dir().join(format!("rexon-github-api-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(CACHE_FILE).to_string_lossy().into_owned()
}

/// Recorded answers in order; remembers the `If-None-Match` of each request.
#[derive(Default)]
struct Replay {
    answers: VecDeque<(Result<CondReply, NetError>, Option<RateInfo>)>,
    asked: Vec<(String, String)>,
    rate: Option<RateInfo>,
}

impl Replay {
    fn then(mut self, reply: Result<CondReply, NetError>, rate: Option<RateInfo>) -> Self {
        self.answers.push_back((reply, rate));
        self
    }
}

fn body(text: &str, etag: &str) -> Result<CondReply, NetError> {
    Ok(CondReply::Body {
        body: text.as_bytes().to_vec(),
        etag: etag.to_string(),
        last_modified: String::new(),
    })
}

fn status(code: u16) -> Result<CondReply, NetError> {
    Err(NetError::Status {
        code,
        reason: String::new(),
    })
}

fn rate(remaining: i64, reset_at: i64) -> Option<RateInfo> {
    Some(RateInfo {
        remaining,
        reset_at,
    })
}

impl ConditionalNet for Replay {
    fn conditional_get(
        &mut self,
        url: &str,
        _: &str,
        etag: &str,
        _: &str,
        _: u64,
    ) -> Result<CondReply, NetError> {
        self.asked.push((url.to_string(), etag.to_string()));
        let (reply, rate) = self.answers.pop_front().expect("an unexpected request");
        self.rate = rate;
        reply
    }
    fn rate_limit(&self) -> Option<RateInfo> {
        self.rate
    }
}

#[test]
fn reused_then_revalidated_with_the_etag() {
    let cache = temp_cache("etag");
    let net = Replay::default()
        .then(body("{\"tree\":[]}", "W/\"abc\""), rate(59, NOW + 3600))
        .then(Ok(CondReply::NotModified), rate(58, NOW + 3600));
    let mut gh = GithubApi::new(net, &cache).at(NOW);
    assert_eq!(gh.get(URL, "Rexon", 5).unwrap(), b"{\"tree\":[]}");
    // Within REUSE_SECS: from the disk, no request.
    let mut gh = GithubApi::new(gh_inner(gh), &cache).at(NOW + REUSE_SECS - 1);
    assert_eq!(gh.get(URL, "Rexon", 5).unwrap(), b"{\"tree\":[]}");
    assert_eq!(gh.reused, 1);
    // Later: a conditional request with the kept ETag; a 304 gives the body.
    let mut gh = GithubApi::new(gh_inner(gh), &cache).at(NOW + REUSE_SECS + 1);
    assert_eq!(gh.get(URL, "Rexon", 5).unwrap(), b"{\"tree\":[]}");
    let asked = &gh.inner().asked;
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(asked[0].1, "", "the first request is unconditional");
    assert_eq!(asked[1].1, "W/\"abc\"");
}

/// Take the transport back out of a `GithubApi` (to go on with its queue).
fn gh_inner(gh: GithubApi<Replay>) -> Replay {
    let inner = gh.inner();
    Replay {
        answers: inner
            .answers
            .iter()
            .map(|(r, rt)| (r.clone(), *rt))
            .collect(),
        asked: inner.asked.clone(),
        rate: inner.rate,
    }
}

#[test]
fn used_up_limit_gives_the_kept_answer_without_asking() {
    let cache = temp_cache("limit");
    let reset = NOW + 3 * REUSE_SECS;
    // The last request of the hour: remaining 0.
    let net = Replay::default().then(body("[1]", "e1"), rate(0, reset));
    let mut gh = GithubApi::new(net, &cache).at(NOW);
    assert_eq!(gh.get(URL, "Rexon", 5).unwrap(), b"[1]");
    assert_eq!(exhausted_until(&cache, NOW + 1), Some(reset));
    // Past REUSE_SECS but before the reset: the kept answer, no request.
    let mut gh = GithubApi::new(gh_inner(gh), &cache).at(NOW + REUSE_SECS + 5);
    assert_eq!(gh.get(URL, "Rexon", 5).unwrap(), b"[1]");
    // Another address: nothing kept — a refusal at once, still no request.
    let other = "https://api.github.com/repos/o/other";
    assert!(matches!(
        gh.get(other, "Rexon", 5),
        Err(NetError::Status { code: 403, .. })
    ));
    assert_eq!(gh.inner().asked.len(), 1);
}

#[test]
fn refusal_for_the_limit_blocks_every_caller() {
    let cache = temp_cache("refusal");
    let net = Replay::default().then(status(403), rate(0, NOW + 900));
    let mut gh = GithubApi::new(net, &cache).at(NOW);
    assert!(gh.get(URL, "Rexon", 5).is_err());
    assert_eq!(exhausted_until(&cache, NOW), Some(NOW + 900));
    // A 403 that is not about the limit (a private repository) blocks nothing.
    let cache2 = temp_cache("forbidden");
    let net = Replay::default().then(status(403), rate(42, NOW + 900));
    let mut gh = GithubApi::new(net, &cache2).at(NOW);
    assert!(gh.get(URL, "Rexon", 5).is_err());
    assert_eq!(exhausted_until(&cache2, NOW), None);
    // 429 without headers: an hour.
    let cache3 = temp_cache("429");
    let net = Replay::default().then(status(429), None);
    let mut gh = GithubApi::new(net, &cache3).at(NOW);
    assert!(gh.get(URL, "Rexon", 5).is_err());
    assert_eq!(
        exhausted_until(&cache3, NOW),
        Some(NOW + DEFAULT_BLOCK_SECS)
    );
}

#[test]
fn network_failure_gives_the_kept_answer_but_not_found_stays_not_found() {
    let cache = temp_cache("offline");
    let net = Replay::default()
        .then(body("[2]", "e2"), rate(50, NOW + 3600))
        .then(
            Err(NetError::Transport {
                detail: "offline".into(),
            }),
            None,
        )
        .then(status(404), rate(49, NOW + 3600));
    let mut gh = GithubApi::new(net, &cache).at(NOW);
    gh.get(URL, "Rexon", 5).unwrap();
    let mut gh = GithubApi::new(gh_inner(gh), &cache).at(NOW + REUSE_SECS + 1);
    assert_eq!(gh.get(URL, "Rexon", 5).unwrap(), b"[2]");
    assert!(matches!(
        gh.get(URL, "Rexon", 5),
        Err(NetError::Status { code: 404, .. })
    ));
}

#[test]
fn the_note_names_the_limit_and_the_time() {
    let note = limit_note(NOW + 600);
    assert!(note.contains("60"), "{note}");
    let at = local_hhmm(NOW + 600);
    assert_eq!(at.len(), 5);
    assert!(note.contains(&at), "{note}");
}
