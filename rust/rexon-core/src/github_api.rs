//! GitHub REST API answers kept between requests, sections and sessions,
//! and the one shared view of the request limit.
//!
//! Why a module of its own. Without a token GitHub allows 60 API requests an
//! hour per address — for the whole program: the wallpaper set pictures
//! (`repo_pictures`), the AUR source check (`aur_trust`) and the Spices theme
//! tree (`cinnamon_spices`) take from the same 60. Each of them used to count
//! and remember on its own, so one could spend the hour while another kept
//! asking and getting 403. Here:
//!
//! * every answer is kept on disk (`~/.cache/rexon/github_api.json`) with its
//!   `ETag`; the same address asked again within [`REUSE_SECS`] is answered
//!   from the disk without any request, later — with a conditional request
//!   (`If-None-Match`), and a `304` gives the kept body back;
//! * the limit headers of every answer (`x-ratelimit-remaining`,
//!   `x-ratelimit-reset`) are remembered; when the hour's requests are used up
//!   no request leaves until the reset time, and a kept answer (even an old
//!   one) is given instead; without one — a 403 at once, without the network;
//! * [`limit_note`] says it to a person in plain words, with the time.
//!
//! The engine update check (`rexon-gui` `we_update_workers`: waywallen and
//! OWE releases) asks through here as well.
//!
//! ⚠️ GitHub's documentation ("Best practices for using the REST API",
//! read 07.12.2026): a `304` does not count against the limit only for a
//! request "made while correctly authorized with an `Authorization`
//! header". Rexon asks without an account, so a conditional request saves
//! the traffic (a tree of several hundred kilobytes) but is still counted —
//! the real saving is [`REUSE_SECS`] and the long cache times of the callers.
//! The 304 branch stays: it costs nothing and pays off the day a token
//! appears.

use crate::cinnamon_spices::{CondReply, ConditionalNet};
use crate::net::{LogLevel, NetError, NetIo};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// The cache file name next to the other caches (`~/.cache/rexon`).
pub const CACHE_FILE: &str = "github_api.json";
const CACHE_VERSION: u32 = 1;
/// An answer younger than this is given without asking GitHub at all: tiles,
/// the card and the source check of one package ask the same addresses
/// within minutes.
pub const REUSE_SECS: i64 = 30 * 60;
/// How long a kept answer may serve for a conditional request and, when the
/// limit is used up, instead of a new one.
pub const KEEP_SECS: i64 = 30 * 24 * 3600;
/// A larger answer is not kept (a huge tree is cut off by GitHub anyway).
pub const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
/// The whole cache stays under this size: the least recently used answers go.
pub const MAX_TOTAL_BYTES: usize = 12 * 1024 * 1024;
/// When GitHub refused for the limit without saying until when: an hour, the
/// length of its window.
pub const DEFAULT_BLOCK_SECS: i64 = 3600;
/// Requests an hour without an account (GitHub's documentation).
pub const GUEST_LIMIT_PER_HOUR: i64 = 60;
/// API answers can be large (a recursive tree): read compressed, at most this.
pub const MAX_ANSWER_BYTES: u64 = 16 << 20;

/// The limit headers of an answer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RateInfo {
    /// `x-ratelimit-remaining`.
    pub remaining: i64,
    /// `x-ratelimit-reset`, seconds since the epoch.
    pub reset_at: i64,
}

/// One kept answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub etag: String,
    pub body: String,
    /// When the answer was received or confirmed by a 304.
    pub fetched_at: i64,
    /// When it was last given to a caller (the least recently used go first).
    pub used_at: i64,
}

/// The whole cache: answers by address and the limit as GitHub last told it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiCache {
    pub version: u32,
    pub entries: BTreeMap<String, Entry>,
    /// No request goes to GitHub before this time (the limit is used up).
    pub blocked_until: i64,
    /// The last limit headers seen and when.
    pub rate: Option<RateInfo>,
    pub rate_seen_at: i64,
}

impl ApiCache {
    /// Until when the limit is used up; `None` — requests may go.
    pub fn exhausted_until(&self, now: i64) -> Option<i64> {
        (self.blocked_until > now).then_some(self.blocked_until)
    }

    /// Take the limit headers of an answer into account.
    pub fn note_rate(&mut self, rate: RateInfo, now: i64) {
        self.rate = Some(rate);
        self.rate_seen_at = now;
        if rate.remaining <= 0 && rate.reset_at > now {
            self.blocked_until = self.blocked_until.max(rate.reset_at);
        }
    }

    /// GitHub refused for the limit (403 with no requests left, or 429).
    pub fn note_refusal(&mut self, rate: Option<RateInfo>, now: i64) {
        let until = rate
            .filter(|r| r.reset_at > now)
            .map(|r| r.reset_at)
            .unwrap_or(now + DEFAULT_BLOCK_SECS);
        self.blocked_until = self.blocked_until.max(until);
    }

    /// Drop old answers, then the least recently used ones over the size
    /// ceiling.
    pub fn prune(&mut self, now: i64) {
        self.entries.retain(|_, e| now - e.fetched_at < KEEP_SECS);
        let mut total: usize = self.entries.values().map(|e| e.body.len()).sum();
        if total <= MAX_TOTAL_BYTES {
            return;
        }
        let mut by_use: Vec<(i64, String)> = self
            .entries
            .iter()
            .map(|(k, e)| (e.used_at.max(e.fetched_at), k.clone()))
            .collect();
        by_use.sort();
        for (_, key) in by_use {
            if total <= MAX_TOTAL_BYTES {
                break;
            }
            if let Some(e) = self.entries.remove(&key) {
                total -= e.body.len();
            }
        }
    }
}

/// The cache file path for the home directory.
pub fn cache_path(home: &str) -> String {
    format!("{}/{CACHE_FILE}", crate::appearance_cache::cache_dir(home))
}

/// The cache file of this process.
pub fn live_cache_path() -> String {
    cache_path(&std::env::var("HOME").unwrap_or_default())
}

/// The cache in memory (read from the file once per path).
static MEMORY: Mutex<Option<(String, ApiCache)>> = Mutex::new(None);

fn load(path: &str) -> ApiCache {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<ApiCache>(&t).ok())
        .filter(|c| c.version == CACHE_VERSION)
        .unwrap_or(ApiCache {
            version: CACHE_VERSION,
            ..ApiCache::default()
        })
}

/// Work with the cache under the lock; `save` — prune and write it back. The
/// network is never asked under this lock.
pub fn with_cache<R>(path: &str, now: i64, save: bool, f: impl FnOnce(&mut ApiCache) -> R) -> R {
    let mut guard = MEMORY.lock().unwrap_or_else(|e| e.into_inner());
    if guard.as_ref().map(|(p, _)| p != path).unwrap_or(true) {
        *guard = Some((path.to_string(), load(path)));
    }
    let (_, cache) = guard.as_mut().expect("the cache was just loaded");
    cache.version = CACHE_VERSION;
    let out = f(cache);
    if save {
        cache.prune(now);
        let text = serde_json::to_string(cache).unwrap_or_default();
        if let Some(dir) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = crate::utils::atomic_write_str_err(path, &text) {
            crate::log_warn!("github", "GitHub answers cache not written: {e}");
        }
    }
    out
}

/// Until when GitHub's limit is used up (by the shared cache); `None` —
/// requests may go.
pub fn exhausted_until(path: &str, now: i64) -> Option<i64> {
    with_cache(path, now, false, |c| c.exhausted_until(now))
}

/// "HH:MM" of a moment, local time ("" — the time zone cannot be read).
pub fn local_hhmm(secs: i64) -> String {
    crate::qt_app::Timestamp::from_epoch_local(secs.max(0) as u64)
        .map(|t| format!("{:02}:{:02}", t.hour, t.minute))
        .unwrap_or_default()
}

/// The words for a person when the hour's requests are used up: why, and when
/// it will work again.
pub fn limit_note(reset_at: i64) -> String {
    let at = local_hhmm(reset_at);
    if at.is_empty() {
        return crate::i18n::trf(
            "GitHub answers a program without an account at most %1 times an hour, and this hour's requests are used up. Try again in an hour.",
            &[&GUEST_LIMIT_PER_HOUR],
        );
    }
    crate::i18n::trf(
        // TRANSLATORS: %1 is a number of requests (60), %2 a time of day (14:35).
        "GitHub answers a program without an account at most %1 times an hour, and this hour's requests are used up. It will work again after %2.",
        &[&GUEST_LIMIT_PER_HOUR, &at],
    )
}

/// The refusal given instead of a request while the limit is used up.
fn limit_refusal() -> NetError {
    NetError::Status {
        code: 403,
        reason: "rate limit exceeded (Rexon waits for the reset)".to_string(),
    }
}

/// A GitHub API transport with the shared cache and limit: `get` answers
/// from the disk, asks conditionally, gives a kept answer while the limit is
/// used up. Only `get` is for the API; the download methods of [`NetIo`] are
/// not (an API answer is never a file to save) and refuse.
pub struct GithubApi<C: ConditionalNet> {
    net: C,
    path: String,
    now: Option<i64>,
    /// How many answers came from the disk without a request (for checks).
    pub reused: usize,
}

impl GithubApi<crate::cinnamon_spices::UreqConditional> {
    /// The live transport: compressed answers, GitHub's headers, this
    /// process's cache file.
    pub fn live() -> Self {
        Self::live_cancellable(crate::net::CancelToken::new())
    }

    /// [`GithubApi::live`] whose request in progress stops on `cancel` (the
    /// engine update check: closing the window must not wait for GitHub).
    pub fn live_cancellable(cancel: crate::net::CancelToken) -> Self {
        let net = crate::cinnamon_spices::UreqConditional::gzip_up_to(MAX_ANSWER_BYTES)
            .with_headers(crate::aur_trust::github_api_headers())
            .with_cancel(cancel);
        GithubApi::new(net, &live_cache_path())
    }
}

impl<C: ConditionalNet> GithubApi<C> {
    pub fn new(net: C, cache_path: &str) -> Self {
        GithubApi {
            net,
            path: cache_path.to_string(),
            now: None,
            reused: 0,
        }
    }

    /// A fixed clock (checks).
    pub fn at(mut self, now: i64) -> Self {
        self.now = Some(now);
        self
    }

    fn now(&self) -> i64 {
        self.now.unwrap_or_else(crate::aur_trust::now_secs)
    }

    /// The transport inside (checks look at what it was asked).
    pub fn inner(&self) -> &C {
        &self.net
    }

    fn kept(&self, url: &str, now: i64) -> Option<Vec<u8>> {
        with_cache(&self.path, now, false, |c| {
            c.entries.get_mut(url).map(|e| {
                e.used_at = now;
                e.body.clone().into_bytes()
            })
        })
    }
}

impl<C: ConditionalNet> NetIo for GithubApi<C> {
    fn get(&mut self, url: &str, user_agent: &str, timeout_secs: u64) -> Result<Vec<u8>, NetError> {
        let now = self.now();
        // 1. A fresh answer: no request. 2. The limit is used up: a kept answer
        // or a refusal, no request.
        let (fresh, exhausted, etag) = with_cache(&self.path, now, false, |c| {
            let e = c.entries.get(url);
            (
                e.is_some_and(|e| now >= e.fetched_at && now - e.fetched_at < REUSE_SECS),
                c.exhausted_until(now).is_some(),
                e.map(|e| e.etag.clone()).unwrap_or_default(),
            )
        });
        if fresh || exhausted {
            if let Some(body) = self.kept(url, now) {
                self.reused += 1;
                return Ok(body);
            }
            return Err(limit_refusal());
        }
        let reply = self
            .net
            .conditional_get(url, user_agent, &etag, "", timeout_secs);
        let rate = self.net.rate_limit();
        match reply {
            Ok(CondReply::NotModified) => {
                with_cache(&self.path, now, true, |c| {
                    if let Some(r) = rate {
                        c.note_rate(r, now);
                    }
                    if let Some(e) = c.entries.get_mut(url) {
                        e.fetched_at = now;
                    }
                });
                // A 304 without a kept body (the cache was cleaned in between):
                // ask once more, unconditionally.
                match self.kept(url, now) {
                    Some(body) => Ok(body),
                    None => match self
                        .net
                        .conditional_get(url, user_agent, "", "", timeout_secs)
                    {
                        Ok(CondReply::Body { body, .. }) => Ok(body),
                        Ok(CondReply::NotModified) => Err(NetError::Status {
                            code: 304,
                            reason: "Not Modified".into(),
                        }),
                        Err(e) => Err(e),
                    },
                }
            }
            Ok(CondReply::Body { body, etag, .. }) => {
                with_cache(&self.path, now, true, |c| {
                    if let Some(r) = rate {
                        c.note_rate(r, now);
                    }
                    if body.len() <= MAX_BODY_BYTES {
                        if let Ok(text) = String::from_utf8(body.clone()) {
                            c.entries.insert(
                                url.to_string(),
                                Entry {
                                    etag,
                                    body: text,
                                    fetched_at: now,
                                    used_at: now,
                                },
                            );
                        }
                    }
                });
                Ok(body)
            }
            Err(e) => {
                let limited = match &e {
                    NetError::Status { code: 429, .. } => true,
                    NetError::Status { code: 403, .. } => {
                        rate.map(|r| r.remaining <= 0).unwrap_or(true)
                    }
                    _ => false,
                };
                if limited {
                    with_cache(&self.path, now, true, |c| c.note_refusal(rate, now));
                    crate::log_warn!("github", "GitHub API limit used up ({url})");
                }
                // A refusal for the limit or a network failure: a kept answer is
                // better than none. A real answer of the server (404) stays.
                let fallback = limited || matches!(e, NetError::Transport { .. });
                if fallback {
                    if let Some(body) = self.kept(url, now) {
                        self.reused += 1;
                        return Ok(body);
                    }
                }
                Err(e)
            }
        }
    }

    fn open(&mut self, _: &str, _: &str, _: u64) -> Result<i64, NetError> {
        Err(NetError::Transport {
            detail: "the GitHub API transport does not download files".into(),
        })
    }
    fn read(&mut self, _: usize) -> Result<Vec<u8>, NetError> {
        Ok(Vec::new())
    }
    fn close(&mut self) {}
    fn makedirs(&mut self, _: &str) {}
    fn create(&mut self, _: &str) -> Result<(), NetError> {
        Err(NetError::Transport {
            detail: "the GitHub API transport does not write files".into(),
        })
    }
    fn write(&mut self, _: &[u8]) -> Result<(), NetError> {
        Ok(())
    }
    fn close_file(&mut self) {}
    fn exists(&mut self, _: &str) -> bool {
        false
    }
    fn remove(&mut self, _: &str) {}
    fn progress(&mut self, _: i64, _: i64) {}
    fn log(&mut self, level: LogLevel, message: &str) {
        match level {
            LogLevel::Info => crate::log_info!("github", "{message}"),
            _ => crate::log_warn!("github", "{message}"),
        }
    }
    fn sleep(&mut self, ms: u64) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
    fn content_type(&mut self) -> String {
        String::new()
    }
}

/// A conditional transport that keeps to the shared limit: while it is used
/// up nothing leaves, and every answer's limit headers are remembered. For
/// callers that keep their own cache of the answer (the Spices theme tree).
pub struct Limited<C: ConditionalNet> {
    net: C,
    path: String,
}

impl<C: ConditionalNet> Limited<C> {
    pub fn new(net: C, cache_path: &str) -> Self {
        Limited {
            net,
            path: cache_path.to_string(),
        }
    }
}

impl<C: ConditionalNet> ConditionalNet for Limited<C> {
    fn conditional_get(
        &mut self,
        url: &str,
        user_agent: &str,
        etag: &str,
        last_modified: &str,
        timeout_secs: u64,
    ) -> Result<CondReply, NetError> {
        let now = crate::aur_trust::now_secs();
        if exhausted_until(&self.path, now).is_some() {
            return Err(limit_refusal());
        }
        let reply = self
            .net
            .conditional_get(url, user_agent, etag, last_modified, timeout_secs);
        let rate = self.net.rate_limit();
        let refused = matches!(&reply, Err(NetError::Status { code: 429, .. }))
            || (matches!(&reply, Err(NetError::Status { code: 403, .. }))
                && rate.map(|r| r.remaining <= 0).unwrap_or(true));
        if rate.is_some() || refused {
            with_cache(&self.path, now, true, |c| {
                if let Some(r) = rate {
                    c.note_rate(r, now);
                }
                if refused {
                    c.note_refusal(rate, now);
                }
            });
        }
        reply
    }

    fn rate_limit(&self) -> Option<RateInfo> {
        self.net.rate_limit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prune_drops_old_then_least_used() {
        let mut c = ApiCache::default();
        let big = "x".repeat(MAX_TOTAL_BYTES / 2 + 1);
        for (k, used) in [("a", 10), ("b", 30), ("c", 20)] {
            c.entries.insert(
                k.into(),
                Entry {
                    body: big.clone(),
                    fetched_at: 5,
                    used_at: used,
                    ..Entry::default()
                },
            );
        }
        c.entries.insert(
            "old".into(),
            Entry {
                fetched_at: -KEEP_SECS,
                ..Entry::default()
            },
        );
        c.prune(100);
        assert_eq!(c.entries.keys().collect::<Vec<_>>(), vec!["b"]);
    }

    #[test]
    fn refusal_blocks_until_reset_or_an_hour() {
        let mut c = ApiCache::default();
        c.note_refusal(
            Some(RateInfo {
                remaining: 0,
                reset_at: 1_500,
            }),
            1_000,
        );
        assert_eq!(c.exhausted_until(1_000), Some(1_500));
        assert_eq!(c.exhausted_until(1_500), None);
        let mut c = ApiCache::default();
        c.note_refusal(None, 1_000);
        assert_eq!(c.exhausted_until(1_000), Some(1_000 + DEFAULT_BLOCK_SECS));
        let mut c = ApiCache::default();
        c.note_rate(
            RateInfo {
                remaining: 0,
                reset_at: 2_000,
            },
            1_000,
        );
        assert_eq!(c.exhausted_until(1_999), Some(2_000));
    }
}
