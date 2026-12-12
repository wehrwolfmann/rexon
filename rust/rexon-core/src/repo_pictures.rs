//! Real pictures of an AUR package from its source repository.
//!
//! An AUR wallpaper set carries its pictures inside the package, and the
//! project README usually has none (system76-wallpapers, elementary) or a
//! picture that is not a wallpaper (nordic-wallpapers: a "before/after"
//! comparison). The repository itself, though, lists the wallpapers: one
//! request to the hosting's official API gives the file tree, and every
//! picture is then a plain "raw" address that needs no API at all.
//!
//! What lives here (all decisions, no I/O of its own):
//!
//! * where the repository is: the AUR `URL` field or a `source=` entry of
//!   `.SRCINFO` → hosting, project path and ref ([`repo_of_url`],
//!   [`repo_of_srcinfo`]);
//! * the tree requests of each hosting and their answers
//!   ([`tree_urls`], [`parse_github_tree`], [`parse_gitlab_tree`]);
//! * which files are wallpapers and which are README pictures, screenshots,
//!   icons and logos ([`pick_wallpapers`]);
//! * the cache (a week; a month for a tag or commit, which never change) and
//!   the GitHub request budget ([`resolve`]).
//!
//! Hostings and their official APIs (documentation read 29.11.2026):
//!
//! * GitHub — REST "Get a tree" `GET /repos/{owner}/{repo}/git/trees/{ref}?recursive=1`
//!   (one request for the whole tree, with blob sizes). Without a token the
//!   limit is 60 requests an hour per address, shared with the source check
//!   (`aur_trust`), so this module spends at most [`GITHUB_TILE_BUDGET`] an
//!   hour on tiles and [`GITHUB_BUDGET`] in all, and stops for an hour after
//!   a 403/429. Raw files (`raw.githubusercontent.com`) are not API calls.
//! * GitLab (gitlab.com, invent.kde.org, gitlab.gnome.org, …) — REST
//!   `GET /api/v4/projects/{id}/repository/tree` (100 entries a page, no
//!   sizes): first the root, then the wallpaper folder recursively.
//! * Gitea / Forgejo (codeberg.org) — `GET /api/v1/repos/{owner}/{repo}/git/trees/{sha}?recursive=true`,
//!   the same shape as GitHub's.
//! * sourcehut is NOT covered: its API (GraphQL) needs an OAuth token.
//!
//! Plus the KDE Store / Pling products (an AUR `URL` like
//! `pling.com/p/1054951/`): their screenshots come from the store's own OCS
//! API, which the store tab already uses ([`ocs_marker`]).

use crate::aur_trust::{parse_srcinfo, srcinfo_url, SrcInfo};
use crate::net::{NetError, NetIo};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// The marker "the pictures are the wallpapers of this repository"
/// (`repo-pictures:github.com/pop-os/system76-wallpapers[@ref]`): resolved by
/// [`resolve`], not by the image cache.
pub const REPO_PICTURES_SCHEME: &str = "repo-pictures:";

/// The marker "find the repository in the package's `.SRCINFO` sources"
/// (`aur-source:pictures:<pkgbase>` — its wallpapers,
/// `aur-source:readme:<pkgbase>` — the first README picture).
pub const AUR_SOURCE_SCHEME: &str = "aur-source:";

/// The marker "the screenshots of this KDE Store / Pling product"
/// (`ocs-item:1054951`): resolved through the store client.
pub const OCS_ITEM_SCHEME: &str = "ocs-item:";

/// At most this many pictures in the details gallery: every frame is a
/// full-size original (often several megabytes), downloaded one by one.
pub const MAX_GALLERY: usize = 6;
/// A picture smaller than this is an icon or a badge, not a wallpaper.
pub const MIN_PICTURE_BYTES: u64 = 10_000;
/// A picture larger than this is not downloaded for a preview (the image
/// loader refuses files over 20 MB anyway: `ocs::PREVIEW_MAX_SIZE`).
pub const MAX_PICTURE_BYTES: u64 = 12 * 1024 * 1024;
/// A resolution in the name (`1280x800`) narrower than this is a thumbnail.
pub const MIN_NAMED_WIDTH: u32 = 800;
/// For the tile, prefer a picture of at most this size: it is shown 240 px
/// wide, and the whole first page loads at once.
pub const TILE_LIGHT_BYTES: u64 = 3 * 1024 * 1024;
/// ... but not one smaller than this (a tiny flat picture says little).
pub const TILE_MIN_BYTES: u64 = 60_000;

/// How long an answer of a hosting is trusted: a week. A wallpaper set
/// changes a few times a year, and GitHub allows 60 requests an hour for the
/// whole program: cache more often and for longer.
pub const CACHE_TTL_SECS: i64 = 7 * 24 * 3600;
/// ... a month for a tag or a commit (`@v1.2`, `@0.7`, `@3f2a…`): what they
/// name never changes.
pub const PINNED_TTL_SECS: i64 = 30 * 24 * 3600;
/// An answer past its time is still kept this long and given when the
/// hosting cannot be asked (the limit is used up, no network): an old list
/// of wallpapers is better than an empty tile.
pub const STALE_SECS: i64 = 60 * 24 * 3600;
/// How long a package's repository from `.SRCINFO` is trusted (a new upload
/// may move the sources).
pub const SOURCE_TTL_SECS: i64 = 3 * 24 * 3600;
/// How long a failed request is not repeated.
pub const FAIL_TTL_SECS: i64 = 15 * 60;
/// How long GitHub is left alone after a 403/429 (the limit window is an hour).
pub const BLOCK_SECS: i64 = 3600;
/// GitHub API requests an hour this module may make for tiles.
pub const GITHUB_TILE_BUDGET: usize = 25;
/// GitHub API requests an hour this module may make in all (a details
/// panel the person opened may use the rest of this).
pub const GITHUB_BUDGET: usize = 40;
/// GitLab: at most this many tree pages per repository.
pub const GITLAB_MAX_PAGES: usize = 2;

const GITHUB_API: &str = "https://api.github.com";
/// `User-Agent` of API requests (GitHub answers 403 without one).
pub const API_USER_AGENT: &str = "Rexon";
const TIMEOUT_SECS: u64 = 25;

// ── Hostings and repositories ─────────────────────────────────────────────

/// The kind of hosting: which API lists the files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Forge {
    GitHub,
    GitLab,
    Gitea,
}

/// The hosting kind by host name. `None` — a hosting without a supported
/// public file listing (sourcehut, Bitbucket, Gitee, a project site).
pub fn forge_of_host(host: &str) -> Option<Forge> {
    let h = host.to_ascii_lowercase();
    match h.as_str() {
        "github.com" | "www.github.com" => Some(Forge::GitHub),
        "codeberg.org" | "gitea.com" | "next.forgejo.org" => Some(Forge::Gitea),
        "invent.kde.org" | "salsa.debian.org" | "framagit.org" | "code.videolan.org" => {
            Some(Forge::GitLab)
        }
        _ if h == "gitlab.com" || h.starts_with("gitlab.") => Some(Forge::GitLab),
        _ => None,
    }
}

/// A repository on a hosting, with the ref the package is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    pub forge: Forge,
    /// Host name, lower case (`github.com`).
    pub host: String,
    /// The project path: `owner/repo` (GitLab: `group/sub/repo`).
    pub path: String,
    /// Branch, tag or commit; empty — the default branch.
    pub git_ref: String,
}

/// Whether a ref names something that never changes: a commit (hex) or a
/// version tag (has a digit: `v1.2`, `0.7`, `26.04`). Branch names
/// (`master`, `develop`) usually have none — and a mistaken guess only
/// means a month instead of a week.
pub fn is_pinned_ref(r: &str) -> bool {
    let hex = r.len() >= 7 && r.chars().all(|c| c.is_ascii_hexdigit());
    hex || r.chars().any(|c| c.is_ascii_digit())
}

impl Repo {
    /// `host/path[@ref]` — the key of the cache and the marker body.
    pub fn spec(&self) -> String {
        if self.git_ref.is_empty() {
            format!("{}/{}", self.host, self.path)
        } else {
            format!("{}/{}@{}", self.host, self.path, self.git_ref)
        }
    }

    /// The tile/details marker of this repository's wallpapers.
    pub fn marker(&self) -> String {
        format!("{REPO_PICTURES_SCHEME}{}", self.spec())
    }

    /// Parse [`Repo::spec`] back.
    pub fn from_spec(spec: &str) -> Option<Repo> {
        let (head, git_ref) = match spec.split_once('@') {
            Some((h, r)) => (h, r.to_string()),
            None => (spec, String::new()),
        };
        let (host, path) = head.split_once('/')?;
        let forge = forge_of_host(host)?;
        let path = path.trim_matches('/');
        if path.split('/').filter(|s| !s.is_empty()).count() < 2 {
            return None;
        }
        Some(Repo {
            forge,
            host: host.to_ascii_lowercase(),
            path: path.to_string(),
            git_ref,
        })
    }

    /// The ref for addresses: the one given, otherwise `HEAD` (the default
    /// branch; all three hostings accept it in the tree API and in raw links).
    fn ref_or_head(&self) -> &str {
        if self.git_ref.is_empty() {
            "HEAD"
        } else {
            &self.git_ref
        }
    }

    /// The direct address of a file of the repository.
    pub fn raw_url(&self, file: &str) -> String {
        let file = encode_path(file);
        let r = encode_segment(self.ref_or_head());
        match self.forge {
            Forge::GitHub => format!("https://raw.githubusercontent.com/{}/{r}/{file}", self.path),
            Forge::GitLab => format!("https://{}/{}/-/raw/{r}/{file}", self.host, self.path),
            Forge::Gitea => format!("https://{}/{}/raw/{r}/{file}", self.host, self.path),
        }
    }
}

/// Percent-encode one path segment (RFC 3986 unreserved characters stay).
fn encode_segment(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Percent-encode a path segment by segment (the `/` stay).
fn encode_path(p: &str) -> String {
    p.split('/')
        .map(encode_segment)
        .collect::<Vec<_>>()
        .join("/")
}

/// Cut `.git`, a trailing slash and an archive extension.
fn strip_archive_ext(s: &str) -> &str {
    for ext in [".tar.gz", ".tar.xz", ".tar.bz2", ".tar.zst", ".tgz", ".zip"] {
        if let Some(stripped) = s.strip_suffix(ext) {
            return stripped;
        }
    }
    s
}

/// The repository from an address: a project page, a clone address, an
/// archive of a tag, a release file, a raw file. `None` — not a supported
/// hosting or not a repository address.
///
/// The ref is taken where the address names it: `archive/refs/tags/v1.0.1.tar.gz`,
/// `archive/0.7.tar.gz`, `releases/download/v0.9.0/…`, `tree/<ref>`,
/// GitLab `-/archive/<ref>/…`, `raw.githubusercontent.com/o/r/<ref>/…`,
/// `codeload.github.com/o/r/tar.gz/<ref>`.
pub fn repo_of_url(url: &str) -> Option<Repo> {
    let url = url.trim();
    let url = url.strip_prefix("git+").unwrap_or(url);
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .or_else(|| url.strip_prefix("git://"))
        .or_else(|| url.strip_prefix("ssh://git@"))?;
    let rest = rest.split(['?', '#']).next().unwrap_or("");
    let (host, path) = rest.split_once('/')?;
    let host = host
        .rsplit('@')
        .next()?
        .split(':')
        .next()?
        .to_ascii_lowercase();
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let ok = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    let clean = |s: &str| s.strip_suffix(".git").unwrap_or(s).to_string();

    // GitHub's file hosts.
    if host == "raw.githubusercontent.com" || host == "codeload.github.com" {
        if segs.len() < 2 || !ok(segs[0]) || !ok(segs[1]) {
            return None;
        }
        let git_ref = if host == "raw.githubusercontent.com" {
            segs.get(2).map(|s| s.to_string()).unwrap_or_default()
        } else {
            segs.get(3).map(|s| s.to_string()).unwrap_or_default()
        };
        return Some(Repo {
            forge: Forge::GitHub,
            host: "github.com".to_string(),
            path: format!("{}/{}", segs[0], clean(segs[1])),
            git_ref: if git_ref == "HEAD" {
                String::new()
            } else {
                git_ref
            },
        });
    }

    let forge = forge_of_host(&host)?;
    let host = if host == "www.github.com" {
        "github.com".to_string()
    } else {
        host
    };
    match forge {
        Forge::GitHub | Forge::Gitea => {
            if segs.len() < 2 || !ok(segs[0]) || !ok(&clean(segs[1])) {
                return None;
            }
            let path = format!("{}/{}", segs[0], clean(segs[1]));
            let tail = &segs[2..];
            let git_ref = match tail {
                ["archive", "refs", "tags", file, ..] => strip_archive_ext(file).to_string(),
                ["archive", "refs", "heads", file, ..] => strip_archive_ext(file).to_string(),
                ["archive", file, ..] => strip_archive_ext(file).to_string(),
                ["releases", "download", tag, ..] => tag.to_string(),
                ["releases", "tag", tag, ..] => tag.to_string(),
                ["tree", r, ..] | ["src", "branch", r, ..] | ["src", "tag", r, ..] => r.to_string(),
                _ => String::new(),
            };
            Some(Repo {
                forge,
                host,
                path,
                git_ref,
            })
        }
        Forge::GitLab => {
            // Everything before `/-/` is the project path (groups may nest).
            let dash = segs.iter().position(|s| *s == "-");
            let (proj, tail): (&[&str], &[&str]) = match dash {
                Some(i) => (&segs[..i], &segs[i + 1..]),
                None => (&segs[..], &[]),
            };
            if proj.len() < 2 || !proj.iter().all(|s| ok(&clean(s))) {
                return None;
            }
            let mut parts: Vec<String> = proj.iter().map(|s| s.to_string()).collect();
            if let Some(last) = parts.last_mut() {
                *last = clean(last);
            }
            let git_ref = match tail {
                ["archive", r, ..] | ["tree", r, ..] | ["raw", r, ..] => r.to_string(),
                ["releases", tag, ..] => tag.to_string(),
                _ => String::new(),
            };
            Some(Repo {
                forge,
                host,
                path: parts.join("/"),
                git_ref,
            })
        }
    }
}

/// The repository of a `.SRCINFO`: the first source on a supported hosting
/// (with its `#tag=`/`#commit=`/`#branch=`), otherwise the project address.
pub fn repo_of_srcinfo(src: &SrcInfo) -> Option<Repo> {
    for s in &src.sources {
        if let Some(mut repo) = repo_of_url(&s.url) {
            for key in ["tag=", "commit=", "branch="] {
                if let Some(v) = s.fragment.strip_prefix(key) {
                    repo.git_ref = v.to_string();
                }
            }
            return Some(repo);
        }
    }
    repo_of_url(&src.url)
}

/// The KDE Store / Pling product number in an address
/// (`pling.com/s/Wallpapers/p/1054951/`, `store.kde.org/p/1294174`,
/// `gnome-look.org/p/…`, old `content/show.php?content=…`).
pub fn ocs_product_id(url: &str) -> Option<String> {
    let rest = url
        .trim()
        .strip_prefix("https://")
        .or_else(|| url.trim().strip_prefix("http://"))?;
    let (host, path) = rest.split_once('/')?;
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let store = matches!(
        host,
        "pling.com"
            | "store.kde.org"
            | "opendesktop.org"
            | "gnome-look.org"
            | "xfce-look.org"
            | "kde-look.org"
            | "cinnamon-look.org"
            | "enlightenment-themes.org"
            | "box-look.org"
    );
    if !store {
        return None;
    }
    let digits = |s: &str| -> Option<String> {
        let d: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
        (!d.is_empty()).then_some(d)
    };
    let segs: Vec<&str> = path.split(['/', '?', '#']).collect();
    if let Some(i) = segs.iter().position(|s| *s == "p") {
        return segs.get(i + 1).and_then(|s| digits(s));
    }
    path.split_once("content=").and_then(|(_, v)| digits(v))
}

/// The marker of the store product's screenshots, if the address is one.
pub fn ocs_marker(url: &str) -> Option<String> {
    ocs_product_id(url).map(|id| format!("{OCS_ITEM_SCHEME}{id}"))
}

/// What an `aur-source:` marker asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceWant {
    /// The wallpapers of the repository.
    Pictures,
    /// The first README picture (GitHub).
    Readme,
}

/// The `aur-source:` marker for the package base.
pub fn aur_source_marker(want: SourceWant, pkgbase: &str) -> String {
    let kind = match want {
        SourceWant::Pictures => "pictures",
        SourceWant::Readme => "readme",
    };
    format!("{AUR_SOURCE_SCHEME}{kind}:{pkgbase}")
}

/// Parse an `aur-source:` marker.
pub fn parse_aur_source_marker(marker: &str) -> Option<(SourceWant, &str)> {
    let rest = marker.strip_prefix(AUR_SOURCE_SCHEME)?;
    let (kind, base) = rest.split_once(':')?;
    let want = match kind {
        "pictures" => SourceWant::Pictures,
        "readme" => SourceWant::Readme,
        _ => return None,
    };
    (!base.is_empty()).then_some((want, base))
}

/// The marker of a wallpaper set's pictures: the repository of the project
/// address when it is one (no request to the AUR site), otherwise the
/// sources of `.SRCINFO`. A store product — its screenshots.
pub fn wallpaper_marker(upstream_url: &str, pkgbase: &str) -> String {
    if let Some(m) = ocs_marker(upstream_url) {
        return m;
    }
    if let Some(repo) = repo_of_url(upstream_url) {
        return repo.marker();
    }
    if pkgbase.is_empty() {
        return String::new();
    }
    aur_source_marker(SourceWant::Pictures, pkgbase)
}

/// One of this module's markers (resolved by [`resolve`]; `ocs-item:` by the
/// store client).
pub fn is_marker(src: &str) -> bool {
    src.starts_with(REPO_PICTURES_SCHEME)
        || src.starts_with(AUR_SOURCE_SCHEME)
        || src.starts_with(OCS_ITEM_SCHEME)
}

// ── Tree requests and answers ─────────────────────────────────────────────

/// A file of the repository tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoFile {
    pub path: String,
    /// Size in bytes when the hosting gives it (GitHub, Gitea).
    pub size: Option<u64>,
}

/// The address of the whole tree (GitHub, Gitea): one request.
pub fn tree_url(repo: &Repo) -> String {
    let r = encode_segment(repo.ref_or_head());
    match repo.forge {
        Forge::GitHub => format!("{GITHUB_API}/repos/{}/git/trees/{r}?recursive=1", repo.path),
        Forge::Gitea => format!(
            "https://{}/api/v1/repos/{}/git/trees/{r}?recursive=true&per_page=1000",
            repo.host, repo.path
        ),
        Forge::GitLab => gitlab_tree_url(repo, "", false, 1),
    }
}

/// A GitLab tree page: `dir` (empty — the root), recursively or not.
pub fn gitlab_tree_url(repo: &Repo, dir: &str, recursive: bool, page: usize) -> String {
    let mut url = format!(
        "https://{}/api/v4/projects/{}/repository/tree?per_page=100&page={page}",
        repo.host,
        encode_segment(&repo.path)
    );
    if recursive {
        url.push_str("&recursive=true");
    }
    if !dir.is_empty() {
        url.push_str(&format!("&path={}", encode_segment(dir)));
    }
    if !repo.git_ref.is_empty() {
        url.push_str(&format!("&ref={}", encode_segment(&repo.git_ref)));
    }
    url
}

/// The files of a GitHub or Gitea tree answer (`tree[]` with `type: blob`).
/// A cut-off answer (`truncated`) gives what it has.
pub fn parse_github_tree(json: &Value) -> Vec<RepoFile> {
    json.get("tree")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter(|t| t.get("type").and_then(Value::as_str) == Some("blob"))
                .filter_map(|t| {
                    Some(RepoFile {
                        path: t.get("path")?.as_str()?.to_string(),
                        size: t.get("size").and_then(Value::as_u64),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A GitLab tree page → files and folders (no sizes in this API).
pub fn parse_gitlab_tree(json: &Value) -> (Vec<RepoFile>, Vec<String>) {
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    for t in json.as_array().into_iter().flatten() {
        let Some(path) = t.get("path").and_then(Value::as_str) else {
            continue;
        };
        match t.get("type").and_then(Value::as_str) {
            Some("blob") => files.push(RepoFile {
                path: path.to_string(),
                size: None,
            }),
            Some("tree") => dirs.push(path.to_string()),
            _ => {}
        }
    }
    (files, dirs)
}

// ── Which files are wallpapers ────────────────────────────────────────────

/// Folder names that hold the wallpapers themselves.
const WALLPAPER_DIRS: &[&str] = &[
    "wallpapers",
    "wallpaper",
    "backgrounds",
    "background",
    "original",
    "originals",
    "pictures",
    "walls",
];

/// Folders whose pictures are never wallpapers: README material, screenshots,
/// icons, logos.
const EXCLUDED_DIRS: &[&str] = &[
    "docs",
    "doc",
    "screenshots",
    "screenshot",
    "previews",
    "preview",
    "thumbnails",
    "thumbnail",
    "thumbs",
    "icons",
    "icon",
    "logo",
    "logos",
    "badges",
    "readme",
];

/// File name words of a picture that is about the set, not one of it — in
/// any folder.
const EXCLUDED_WORDS: &[&str] = &[
    "screenshot",
    "screenshots",
    "screen",
    "preview",
    "previews",
    "thumb",
    "thumbs",
    "thumbnail",
    "before",
    "after",
    "comparison",
    "compare",
    "readme",
    "demo",
];

/// File name words of a project picture outside a wallpaper folder (inside
/// one, "System76 Logo Blue" is a wallpaper).
const EXCLUDED_WORDS_OUTSIDE: &[&str] = &[
    "icon", "icons", "logo", "logos", "banner", "badge", "avatar", "favicon", "social", "header",
    "button",
];

/// Picture extensions the program shows. SVG (sources of the art, a
/// different picture size every time) and JPEG XL (Qt reads it only with
/// an extra image plugin) are left out.
const PICTURE_EXTS: &[&str] = &["jpg", "jpeg", "png", "webp"];

/// The width of a `WIDTHxHEIGHT` in the name (`1920x1080`, `64x64`).
fn named_width(name: &str) -> Option<u32> {
    let b = name.as_bytes();
    let mut best = None;
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() && (i == 0 || !b[i - 1].is_ascii_digit()) {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let w = &name[start..i];
            if i < b.len() && (b[i] == b'x' || b[i] == b'X') {
                let h_start = i + 1;
                let mut j = h_start;
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                if (2..=5).contains(&w.len()) && (2..=5).contains(&(j - h_start)) {
                    best = w.parse().ok();
                }
            }
            continue;
        }
        i += 1;
    }
    best
}

/// Words of a file name: split on non-letters and at lowercase→uppercase.
fn name_words(stem: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for c in stem.chars() {
        if !c.is_alphanumeric() {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur).to_lowercase());
            }
            prev_lower = false;
            continue;
        }
        if c.is_uppercase() && prev_lower && !cur.is_empty() {
            words.push(std::mem::take(&mut cur).to_lowercase());
        }
        prev_lower = c.is_lowercase() || c.is_ascii_digit();
        cur.push(c);
    }
    if !cur.is_empty() {
        words.push(cur.to_lowercase());
    }
    words
}

/// How a file fits as a wallpaper: `None` — not at all, `Some(0)` — in a
/// wallpaper folder, `Some(1)` — elsewhere.
fn classify(f: &RepoFile) -> Option<u8> {
    let path = f.path.as_str();
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let (stem, ext) = name.rsplit_once('.')?;
    if !PICTURE_EXTS.contains(&ext.to_ascii_lowercase().as_str()) {
        return None;
    }
    let dirs: Vec<String> = dir
        .split('/')
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect();
    if dirs.iter().any(|d| d.starts_with('.')) || name.starts_with('.') {
        return None;
    }
    if dirs.iter().any(|d| EXCLUDED_DIRS.contains(&d.as_str())) {
        return None;
    }
    // A KDE wallpaper package: `<Name>/contents/images/1920x1080.jpg`.
    let kde_images =
        dirs.len() >= 2 && dirs[dirs.len() - 1] == "images" && dirs[dirs.len() - 2] == "contents";
    let tier = if kde_images || dirs.iter().any(|d| WALLPAPER_DIRS.contains(&d.as_str())) {
        0
    } else {
        1
    };
    let words = name_words(stem);
    if words.iter().any(|w| EXCLUDED_WORDS.contains(&w.as_str())) {
        return None;
    }
    if tier == 1
        && words
            .iter()
            .any(|w| EXCLUDED_WORDS_OUTSIDE.contains(&w.as_str()))
    {
        return None;
    }
    if let Some(w) = named_width(name) {
        if w < MIN_NAMED_WIDTH {
            return None;
        }
    }
    if let Some(size) = f.size {
        if !(MIN_PICTURE_BYTES..=MAX_PICTURE_BYTES).contains(&size) {
            return None;
        }
    }
    Some(tier)
}

/// The "set" a picture belongs to: a KDE package's folder (its
/// `contents/images` holds the same wallpaper in several sizes), otherwise
/// the picture's folder.
fn set_key(path: &str) -> (String, bool) {
    let lower = path.to_lowercase();
    if let Some(i) = lower.find("/contents/images/") {
        return (path[..i].to_string(), true);
    }
    let dir = path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    (dir.to_string(), false)
}

/// The wallpapers of a repository tree, at most `max`, the tile's picture
/// first.
///
/// * only pictures (`jpg`/`png`/`webp`), not in README/screenshot/icon/logo
///   folders, without "screenshot/preview/thumbnail/before/after" in the
///   name, not narrower than [`MIN_NAMED_WIDTH`] by the name, between
///   [`MIN_PICTURE_BYTES`] and [`MAX_PICTURE_BYTES`] when the size is known;
/// * pictures in a wallpaper folder (`wallpapers/`, `backgrounds/`,
///   `contents/images/`…) win: the rest of the repository is then left out;
/// * one picture per KDE wallpaper package (the size closest to 1920 from
///   above), and the folders take turns, so the gallery shows the variety
///   of the set rather than eight sizes of one picture;
/// * the tile's picture (first) is a light one: between [`TILE_MIN_BYTES`]
///   and [`TILE_LIGHT_BYTES`] when sizes are known.
pub fn pick_wallpapers(files: &[RepoFile], max: usize) -> Vec<RepoFile> {
    let classified: Vec<(u8, &RepoFile)> = files
        .iter()
        .filter_map(|f| classify(f).map(|t| (t, f)))
        .collect();
    let best_tier = classified.iter().map(|(t, _)| *t).min();
    let Some(best_tier) = best_tier else {
        return Vec::new();
    };
    let mut chosen: Vec<&RepoFile> = classified
        .into_iter()
        .filter(|(t, _)| *t == best_tier)
        .map(|(_, f)| f)
        .collect();
    chosen.sort_by_key(|f| f.path.to_lowercase());

    // Group by set; a KDE package keeps one size.
    let mut groups: Vec<(String, Vec<&RepoFile>)> = Vec::new();
    for f in chosen {
        let (key, kde) = set_key(&f.path);
        let key = if kde { format!("kde:{key}") } else { key };
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => v.push(f),
            None => groups.push((key, vec![f])),
        }
    }
    for (key, v) in groups.iter_mut() {
        if key.starts_with("kde:") && v.len() > 1 {
            let width =
                |f: &RepoFile| named_width(f.path.rsplit('/').next().unwrap_or("")).unwrap_or(0);
            let pick = v
                .iter()
                .copied()
                .filter(|f| width(f) >= 1920)
                .min_by_key(|f| width(f))
                .or_else(|| v.iter().copied().max_by_key(|f| width(f)));
            *v = pick.into_iter().collect();
        }
    }

    // The folders take turns.
    let mut out: Vec<RepoFile> = Vec::new();
    let mut round = 0;
    while out.len() < max {
        let mut took = false;
        for (_, v) in &groups {
            if let Some(f) = v.get(round) {
                out.push((*f).clone());
                took = true;
                if out.len() >= max {
                    break;
                }
            }
        }
        if !took {
            break;
        }
        round += 1;
    }

    // The tile's picture first: a light one when sizes are known.
    if let Some(i) = out.iter().position(|f| {
        f.size
            .is_some_and(|s| (TILE_MIN_BYTES..=TILE_LIGHT_BYTES).contains(&s))
    }) {
        let f = out.remove(i);
        out.insert(0, f);
    }
    out
}

// ── Cache and budget ──────────────────────────────────────────────────────

/// File name of the cache (next to the store cache, `~/.cache/rexon`).
pub const CACHE_FILE: &str = "repo_pictures.json";
/// 2 — the source entries know the source archive (`SourceEntry::archive`).
const CACHE_VERSION: u32 = 2;

/// The cache file path for the home directory.
pub fn cache_path(home: &str) -> String {
    format!("{}/{CACHE_FILE}", crate::appearance_cache::cache_dir(home))
}

/// The pictures of one marker.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PicturesEntry {
    pub checked_at: i64,
    /// The request failed (network, limit): kept only [`FAIL_TTL_SECS`].
    pub failed: bool,
    /// The repository ref never changes ([`is_pinned_ref`]): trusted
    /// [`PINNED_TTL_SECS`].
    pub pinned: bool,
    /// Direct picture addresses, the tile's first.
    pub pictures: Vec<String>,
}

/// The repository found in a package's `.SRCINFO`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceEntry {
    pub checked_at: i64,
    pub failed: bool,
    /// [`Repo::spec`]; empty — the sources name no supported repository.
    pub spec: String,
    /// The source archive when there is no repository
    /// ([`crate::archive_pictures::archive_of_srcinfo`]); empty — none.
    pub archive: String,
}

/// The whole cache: answers, the GitHub requests of the last hour, the
/// hostings left alone after a refusal.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PictureCache {
    pub version: u32,
    pub pictures: BTreeMap<String, PicturesEntry>,
    pub sources: BTreeMap<String, SourceEntry>,
    /// Times of this module's GitHub API requests (the last hour is kept).
    pub github_calls: Vec<i64>,
    /// Host → until when no requests go there.
    pub blocked_until: BTreeMap<String, i64>,
}

fn fresh_for(checked_at: i64, ttl: i64, now: i64) -> bool {
    checked_at > 0 && now >= checked_at && now - checked_at < ttl
}

impl PicturesEntry {
    fn ttl(&self) -> i64 {
        match (self.failed, self.pinned) {
            (true, _) => FAIL_TTL_SECS,
            (false, true) => PINNED_TTL_SECS,
            (false, false) => CACHE_TTL_SECS,
        }
    }

    fn is_fresh(&self, now: i64) -> bool {
        fresh_for(self.checked_at, self.ttl(), now)
    }

    /// Past its time but still kept for when the hosting cannot be asked.
    fn is_usable_stale(&self, now: i64) -> bool {
        !self.failed && !self.pictures.is_empty() && fresh_for(self.checked_at, STALE_SECS, now)
    }
}

impl SourceEntry {
    fn is_fresh(&self, now: i64) -> bool {
        let ttl = if self.failed {
            FAIL_TTL_SECS
        } else {
            SOURCE_TTL_SECS
        };
        fresh_for(self.checked_at, ttl, now)
    }
}

impl PictureCache {
    /// Drop what is too old to be used (an answer with pictures stays
    /// [`STALE_SECS`] for when the hosting cannot be asked).
    pub fn prune(&mut self, now: i64) {
        self.pictures
            .retain(|_, e| e.is_fresh(now) || e.is_usable_stale(now));
        self.sources.retain(|_, e| e.is_fresh(now));
        self.github_calls.retain(|t| now - *t < 3600 && *t <= now);
        self.blocked_until.retain(|_, until| *until > now);
    }

    /// A fresh answer for the marker.
    pub fn fresh_pictures(&self, marker: &str, now: i64) -> Option<&PicturesEntry> {
        self.pictures.get(marker).filter(|e| e.is_fresh(now))
    }

    /// The pictures of an answer past its time (see [`STALE_SECS`]).
    pub fn stale_pictures(&self, marker: &str, now: i64) -> Option<Vec<String>> {
        self.pictures
            .get(marker)
            .filter(|e| e.is_usable_stale(now))
            .map(|e| e.pictures.clone())
    }

    /// Whether a GitHub API request may go now (and count it if so).
    /// `tile` — a request for a tile, not for a card the person opened.
    pub fn take_github_call(&mut self, now: i64, tile: bool) -> bool {
        self.github_calls.retain(|t| now - *t < 3600 && *t <= now);
        if self
            .blocked_until
            .get("github.com")
            .is_some_and(|u| *u > now)
        {
            return false;
        }
        let cap = if tile {
            GITHUB_TILE_BUDGET
        } else {
            GITHUB_BUDGET
        };
        if self.github_calls.len() >= cap {
            return false;
        }
        self.github_calls.push(now);
        true
    }

    /// Whether the host is being left alone.
    pub fn blocked(&self, host: &str, now: i64) -> bool {
        self.blocked_until.get(host).is_some_and(|u| *u > now)
    }
}

/// The cache in memory (read from the file once per path).
static MEMORY: Mutex<Option<(String, PictureCache)>> = Mutex::new(None);

fn load_cache(path: &str) -> PictureCache {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<PictureCache>(&t).ok())
        .filter(|c| c.version == CACHE_VERSION)
        .unwrap_or(PictureCache {
            version: CACHE_VERSION,
            ..PictureCache::default()
        })
}

fn save_cache(path: &str, cache: &PictureCache) -> std::io::Result<()> {
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, serde_json::to_vec(cache).unwrap_or_default())?;
    std::fs::rename(&tmp, path)
}

/// Work with the cache under the lock (memory, the file on first access);
/// `save` — write it back. The network is never asked under this lock.
fn with_cache<R>(path: &str, now: i64, save: bool, f: impl FnOnce(&mut PictureCache) -> R) -> R {
    let mut guard = MEMORY.lock().unwrap_or_else(|e| e.into_inner());
    if guard.as_ref().map(|(p, _)| p != path).unwrap_or(true) {
        *guard = Some((path.to_string(), load_cache(path)));
    }
    let (_, cache) = guard.as_mut().expect("the cache was just loaded");
    cache.version = CACHE_VERSION;
    let out = f(cache);
    if save {
        cache.prune(now);
        if let Err(e) = save_cache(path, cache) {
            crate::log_warn!("aur", "repository pictures cache not written: {e}");
        }
    }
    out
}

// ── Resolving a marker ────────────────────────────────────────────────────

/// The network of [`resolve`]: the AUR site (`.SRCINFO`, with the site's
/// pause between pages), the GitHub API (its headers), the other hostings
/// and raw files.
pub struct Fetchers<'a> {
    pub aur: &'a mut dyn NetIo,
    pub github: &'a mut dyn NetIo,
    pub forge: &'a mut dyn NetIo,
    /// The pause before a request to the AUR site (the shared page queue).
    pub pause: &'a mut dyn FnMut(),
}

/// Who asks: a tile (spends at most [`GITHUB_TILE_BUDGET`]) or the details
/// panel the person opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Tile,
    Details,
}

/// Why the tree was not received.
enum TreeError {
    /// The hosting refused for the limit (403/429): leave it alone.
    Blocked,
    /// Over our own budget: do not cache, try later.
    Budget,
    /// Network or a broken answer: cache as failed for a while.
    Failed,
    /// No such repository or ref (404): a real answer, "no pictures".
    Missing,
}

fn status_of(e: &NetError) -> Option<u16> {
    match e {
        NetError::Status { code, .. } => Some(*code),
        NetError::Transport { .. } => None,
    }
}

fn get_json(net: &mut dyn NetIo, url: &str) -> Result<Value, TreeError> {
    match net.get(url, API_USER_AGENT, TIMEOUT_SECS) {
        Ok(body) => serde_json::from_slice(&body).map_err(|_| TreeError::Failed),
        Err(e) => Err(match status_of(&e) {
            Some(403 | 429) => TreeError::Blocked,
            Some(404) => TreeError::Missing,
            _ => TreeError::Failed,
        }),
    }
}

/// The repository's files by its hosting's API.
fn fetch_tree(
    f: &mut Fetchers,
    repo: &Repo,
    cache_path: &str,
    now: i64,
    purpose: Purpose,
) -> Result<Vec<RepoFile>, TreeError> {
    if with_cache(cache_path, now, false, |c| c.blocked(&repo.host, now)) {
        return Err(TreeError::Blocked);
    }
    match repo.forge {
        Forge::GitHub => {
            let allowed = with_cache(cache_path, now, true, |c| {
                c.take_github_call(now, purpose == Purpose::Tile)
            });
            if !allowed {
                return Err(TreeError::Budget);
            }
            get_json(f.github, &tree_url(repo)).map(|v| parse_github_tree(&v))
        }
        Forge::Gitea => get_json(f.forge, &tree_url(repo)).map(|v| parse_github_tree(&v)),
        Forge::GitLab => {
            // The root first: if it has a wallpaper folder, only that folder is
            // listed (a theme repository has hundreds of other files).
            let root = get_json(f.forge, &gitlab_tree_url(repo, "", false, 1))?;
            let (mut files, dirs) = parse_gitlab_tree(&root);
            let wall_dir = dirs
                .iter()
                .find(|d| WALLPAPER_DIRS.contains(&d.to_lowercase().as_str()));
            let dir = wall_dir.cloned().unwrap_or_default();
            if wall_dir.is_some() || !dirs.is_empty() {
                for page in 1..=GITLAB_MAX_PAGES {
                    let v = get_json(f.forge, &gitlab_tree_url(repo, &dir, true, page))?;
                    let (more, _) = parse_gitlab_tree(&v);
                    let full = more.len() >= 100;
                    files.extend(more);
                    if !full {
                        break;
                    }
                }
            }
            files.sort_by(|a, b| a.path.cmp(&b.path));
            files.dedup();
            Ok(files)
        }
    }
}

/// The repository of a package base from its `.SRCINFO` (cached).
fn source_repo(f: &mut Fetchers, cache_path: &str, pkgbase: &str, now: i64) -> Option<Repo> {
    Repo::from_spec(&source_entry(f, cache_path, pkgbase, now).spec)
}

/// The source archive of a wallpaper set whose sources name no repository
/// (`ubuntu-wallpapers`: `archive.ubuntu.com/…orig.tar.gz`): `None` — there
/// is a repository, or no archive. Only the `.SRCINFO` is asked (and kept,
/// the same entry [`resolve`] uses) — the archive itself is downloaded only
/// on the person's request (`archive_pictures`).
pub fn archive_source(
    f: &mut Fetchers,
    cache_path: &str,
    pkgbase: &str,
    now: i64,
) -> Option<String> {
    let e = source_entry(f, cache_path, pkgbase, now);
    (e.spec.is_empty() && !e.archive.is_empty()).then_some(e.archive)
}

fn source_entry(f: &mut Fetchers, cache_path: &str, pkgbase: &str, now: i64) -> SourceEntry {
    let known = with_cache(cache_path, now, false, |c| {
        c.sources.get(pkgbase).filter(|e| e.is_fresh(now)).cloned()
    });
    let entry = match known {
        Some(e) => e,
        None => {
            (f.pause)();
            let got = f
                .aur
                .get(&srcinfo_url(pkgbase), crate::aur::USER_AGENT, TIMEOUT_SECS)
                .ok()
                .map(|b| String::from_utf8_lossy(&b).into_owned());
            let entry = match got.as_deref().map(parse_srcinfo) {
                Some(Some(src)) => {
                    let spec = repo_of_srcinfo(&src).map(|r| r.spec()).unwrap_or_default();
                    let archive = if spec.is_empty() {
                        crate::archive_pictures::archive_of_srcinfo(&src).unwrap_or_default()
                    } else {
                        String::new()
                    };
                    SourceEntry {
                        checked_at: now,
                        failed: false,
                        spec,
                        archive,
                    }
                }
                // No answer, or the site's bot protection instead of the file.
                _ => SourceEntry {
                    checked_at: now,
                    failed: true,
                    ..SourceEntry::default()
                },
            };
            with_cache(cache_path, now, true, |c| {
                c.sources.insert(pkgbase.to_string(), entry.clone());
            });
            entry
        }
    };
    entry
}

/// The wallpapers of a repository (cached for a day). When the repository
/// has none, the first README picture (GitHub) — the set's own showcase is
/// better than no picture, and only then.
fn repo_pictures(
    f: &mut Fetchers,
    cache_path: &str,
    repo: &Repo,
    now: i64,
    purpose: Purpose,
) -> Vec<String> {
    let marker = repo.marker();
    if let Some(e) = with_cache(cache_path, now, false, |c| {
        c.fresh_pictures(&marker, now).cloned()
    }) {
        return e.pictures;
    }
    let stale = with_cache(cache_path, now, false, |c| c.stale_pictures(&marker, now));
    let pinned = is_pinned_ref(&repo.git_ref);
    let entry = match fetch_tree(f, repo, cache_path, now, purpose) {
        Ok(files) => {
            let mut pictures: Vec<String> = pick_wallpapers(&files, MAX_GALLERY)
                .iter()
                .map(|p| repo.raw_url(&p.path))
                .collect();
            if pictures.is_empty() && repo.forge == Forge::GitHub {
                let readme = format!("{}{}", crate::aur::README_PREVIEW_SCHEME, repo.path);
                pictures.extend(crate::aur::resolve_readme_preview(f.forge, &readme));
            }
            PicturesEntry {
                checked_at: now,
                failed: false,
                pinned,
                pictures,
            }
        }
        Err(TreeError::Missing) => PicturesEntry {
            checked_at: now,
            failed: false,
            pinned,
            pictures: Vec::new(),
        },
        Err(TreeError::Budget) => {
            // Not cached: the next hour has a new budget. The list of the last
            // time, or the README picture (a raw file, free) meanwhile.
            if let Some(old) = stale {
                return old;
            }
            return readme_fallback(f, repo);
        }
        Err(TreeError::Blocked) => {
            with_cache(cache_path, now, true, |c| {
                c.blocked_until.insert(repo.host.clone(), now + BLOCK_SECS);
            });
            if let Some(old) = stale {
                return old;
            }
            return readme_fallback(f, repo);
        }
        Err(TreeError::Failed) => {
            if let Some(old) = stale {
                // The old list serves; the hosting is asked again after
                // FAIL_TTL_SECS, not on every tile showing.
                with_cache(cache_path, now, true, |c| {
                    if let Some(e) = c.pictures.get_mut(&marker) {
                        e.checked_at = now - e.ttl() + FAIL_TTL_SECS;
                    }
                });
                return old;
            }
            PicturesEntry {
                checked_at: now,
                failed: true,
                pinned,
                pictures: Vec::new(),
            }
        }
    };
    let out = entry.pictures.clone();
    with_cache(cache_path, now, true, |c| {
        c.pictures.insert(marker, entry);
    });
    out
}

fn readme_fallback(f: &mut Fetchers, repo: &Repo) -> Vec<String> {
    if repo.forge != Forge::GitHub {
        return Vec::new();
    }
    let readme = format!("{}{}", crate::aur::README_PREVIEW_SCHEME, repo.path);
    crate::aur::resolve_readme_preview(f.forge, &readme)
        .into_iter()
        .collect()
}

/// Direct picture addresses for a `repo-pictures:` or `aur-source:` marker,
/// the tile's picture first; empty — nothing to show (the tile keeps its
/// honest label). `ocs-item:` is not resolved here (the store client does).
pub fn resolve(
    f: &mut Fetchers,
    cache_path: &str,
    marker: &str,
    now: i64,
    purpose: Purpose,
) -> Vec<String> {
    if let Some(spec) = marker.strip_prefix(REPO_PICTURES_SCHEME) {
        return match Repo::from_spec(spec) {
            Some(repo) => repo_pictures(f, cache_path, &repo, now, purpose),
            None => Vec::new(),
        };
    }
    if let Some((want, base)) = parse_aur_source_marker(marker) {
        let Some(repo) = source_repo(f, cache_path, base, now) else {
            return Vec::new();
        };
        return match want {
            SourceWant::Pictures => repo_pictures(f, cache_path, &repo, now, purpose),
            SourceWant::Readme => readme_fallback(f, &repo),
        };
    }
    Vec::new()
}

/// The pictures already taken out of a wallpaper set's source archive
/// (`archive_pictures`), the tile's first, for an `aur-source:pictures:`
/// marker; `None` — not taken (yet), or not such a set. After "Show
/// pictures" the tile shows them too, and after a restart without the
/// network: the `.SRCINFO` the marker needs anyway is kept a day.
pub fn kept_archive_pictures(
    f: &mut Fetchers,
    cache_path: &str,
    archive_root: &str,
    marker: &str,
    now: i64,
) -> Option<Vec<String>> {
    let (SourceWant::Pictures, base) = parse_aur_source_marker(marker)? else {
        return None;
    };
    let url = archive_source(f, cache_path, base, now)?;
    crate::archive_pictures::cached_pictures(
        &crate::archive_pictures::set_dir(archive_root, base, &url),
        now,
    )
}

/// Seconds since the epoch.
pub fn now_secs() -> i64 {
    crate::aur_trust::now_secs()
}

// ── The card gallery of a wallpaper set: the collage ──────────────────────
//
// The tile keeps one large picture; in the card the FIRST frame is that
// picture and the SECOND a 2×2 collage of other wallpapers of the set — the
// set at a glance, before paging through it. The rest follow one by one.

/// The collage size: a 16:9 frame, as the card shows it.
pub const COLLAGE_WIDTH: u32 = 1920;
pub const COLLAGE_HEIGHT: u32 = 1080;
/// The gap between the cells, px (the background shows through).
pub const COLLAGE_GAP: u32 = 8;
/// The collage is made of at most this many pictures (2×2).
pub const COLLAGE_CELLS: usize = 4;
/// A collage needs at least this many pictures besides the first one.
pub const COLLAGE_MIN: usize = 2;
/// The file name prefix of a collage in the preview cache.
pub const COLLAGE_PREFIX: &str = "collage-";

/// The pictures that go into the collage (the frames after the first).
pub fn collage_members(pictures: &[String]) -> &[String] {
    let end = pictures.len().min(1 + COLLAGE_CELLS);
    pictures.get(1..end).unwrap_or(&[])
}

/// The collage's file name for its pictures (the same pictures — the same
/// file: made once, reused by the next opening).
pub fn collage_name(members: &[String]) -> String {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    for m in members {
        h.update(m.as_bytes());
        h.update([0u8]);
    }
    let digest = h.finalize();
    let mark: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("{COLLAGE_PREFIX}{mark}.jpg")
}

/// All collages in the preview cache stay under this; the least recently
/// shown go first (`archive_pictures::lru_victims`, the same rule as the
/// archive pictures). A collage is ~0.3–0.6 MB.
pub const COLLAGE_CACHE_MAX_BYTES: u64 = 64 * 1024 * 1024;
/// A collage not shown for this long is removed.
pub const COLLAGE_CACHE_MAX_AGE_SECS: i64 = crate::archive_pictures::CACHE_MAX_AGE_SECS;

/// The collage of `members` in the preview folder `dir`: the one made
/// before (marked as shown now, by its file time), otherwise made now, and
/// the folder's collages kept within [`COLLAGE_CACHE_MAX_BYTES`] and
/// [`COLLAGE_CACHE_MAX_AGE_SECS`]. Returns its path.
pub fn collage_for(members: &[String], dir: &str, now: i64) -> std::io::Result<String> {
    let out = format!("{dir}/{}", collage_name(members));
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(now.max(0) as u64);
    if std::path::Path::new(&out).is_file() {
        // The file time is the collage's "last shown" for the cleaning.
        let _ = std::fs::File::options()
            .write(true)
            .open(&out)
            .and_then(|f| f.set_modified(at));
        return Ok(out);
    }
    std::fs::create_dir_all(dir)?;
    make_collage(members, &out)?;
    let _ = std::fs::File::options()
        .write(true)
        .open(&out)
        .and_then(|f| f.set_modified(at));
    prune_collages(dir, now, &out);
    Ok(out)
}

/// Keep the collages of the preview folder `dir` within their limits
/// (`keep` — the one just made, never removed). Only `collage-…` files are
/// looked at: the store previews next to them are not this rule's.
pub fn prune_collages(dir: &str, now: i64, keep: &str) {
    use crate::archive_pictures::{lru_victims, CacheEntry, CacheLimits};
    let keep = std::path::Path::new(keep);
    let mut kept_bytes = 0;
    let mut entries = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = e.path();
        let ours = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with(COLLAGE_PREFIX));
        let Some(meta) = e.metadata().ok().filter(|m| ours && m.is_file()) else {
            continue;
        };
        if path == keep {
            kept_bytes = meta.len();
            continue;
        }
        let used_at = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        entries.push(CacheEntry {
            path,
            used_at,
            bytes: meta.len(),
        });
    }
    let limits = CacheLimits {
        max_bytes: COLLAGE_CACHE_MAX_BYTES,
        max_age_secs: COLLAGE_CACHE_MAX_AGE_SECS,
    };
    for path in lru_victims(entries, kept_bytes, now, limits) {
        let _ = std::fs::remove_file(path);
    }
}

/// Whether a gallery frame is a collage (by its file name).
pub fn is_collage(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .is_some_and(|n| n.starts_with(COLLAGE_PREFIX))
}

/// The rectangle of cell `i` (0..4, row by row) in the collage.
pub fn collage_cell(i: usize) -> (u32, u32, u32, u32) {
    let w = (COLLAGE_WIDTH - COLLAGE_GAP) / 2;
    let h = (COLLAGE_HEIGHT - COLLAGE_GAP) / 2;
    let col = (i % 2) as u32;
    let row = (i / 2) as u32;
    (col * (w + COLLAGE_GAP), row * (h + COLLAGE_GAP), w, h)
}

/// Make the 2×2 collage of `members` (local picture files) into `out`
/// (JPEG): each picture fills its cell, cut to the cell's proportions from
/// the middle; a cell without a picture stays the dark background. A picture
/// that cannot be read leaves its cell empty; none readable — an error.
pub fn make_collage(members: &[String], out: &str) -> std::io::Result<()> {
    use image::imageops::FilterType;
    let mut canvas =
        image::RgbImage::from_pixel(COLLAGE_WIDTH, COLLAGE_HEIGHT, image::Rgb([24, 26, 30]));
    let mut placed = 0;
    for (i, path) in members.iter().take(COLLAGE_CELLS).enumerate() {
        let Ok(reader) = image::ImageReader::open(path).and_then(|r| r.with_guessed_format())
        else {
            continue;
        };
        let Ok(img) = reader.decode() else {
            continue;
        };
        let (x, y, w, h) = collage_cell(i);
        // A quick shrink first (wallpapers are 4K and more), then the fill.
        let small = img.thumbnail(w * 2, h * 2);
        let cell = small.resize_to_fill(w, h, FilterType::Triangle).to_rgb8();
        image::imageops::replace(&mut canvas, &cell, i64::from(x), i64::from(y));
        placed += 1;
    }
    if placed == 0 {
        return Err(std::io::Error::other("no collage picture could be read"));
    }
    let tmp = format!("{out}.part");
    {
        let file = std::fs::File::create(&tmp)?;
        let mut w = std::io::BufWriter::new(file);
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut w, 88)
            .encode_image(&canvas)
            .map_err(std::io::Error::other)?;
        std::io::Write::flush(&mut w)?;
    }
    std::fs::rename(&tmp, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, size: u64) -> RepoFile {
        RepoFile {
            path: path.to_string(),
            size: Some(size),
        }
    }

    #[test]
    fn named_width_reads_the_resolution() {
        assert_eq!(named_width("1920x1080.jpg"), Some(1920));
        assert_eq!(named_width("logo-64x64.png"), Some(64));
        assert_eq!(
            named_width("bluebird-2010-08-1920x1200-xubuntu.png"),
            Some(1920)
        );
        assert_eq!(named_width("Arch10.jpg"), None);
    }

    #[test]
    fn name_words_split_camel_case_and_punctuation() {
        assert_eq!(
            name_words("System76_Logo_Blue-by_Kate"),
            vec!["system76", "logo", "blue", "by", "kate"]
        );
        assert_eq!(name_words("BeforeAfter"), vec!["before", "after"]);
    }

    #[test]
    fn logo_wallpapers_survive_inside_a_wallpaper_folder_only() {
        assert_eq!(
            classify(&file("backgrounds/System76_Logo_Blue.jpg", 900_000)),
            Some(0)
        );
        assert_eq!(classify(&file("art/project-logo.png", 90_000)), None);
        assert_eq!(classify(&file("screenshots/a.png", 900_000)), None);
        assert_eq!(classify(&file(".github/preview.png", 900_000)), None);
        assert_eq!(
            classify(&file("Matchama/contents/screenshot.jpg", 90_000)),
            None
        );
        assert_eq!(classify(&file("before_after.png", 900_000)), None);
        assert_eq!(classify(&file("wallpapers/tiny.png", 4_000)), None);
        assert_eq!(classify(&file("wallpapers/huge.png", 30_000_000)), None);
        assert_eq!(classify(&file("wallpapers/art.svg", 90_000)), None);
        assert_eq!(classify(&file("wallpapers/art.jxl", 90_000)), None);
    }

    #[test]
    fn the_tile_takes_a_light_picture() {
        let files = vec![
            file("backgrounds/a.jpg", 9_000_000),
            file("backgrounds/b.jpg", 30_000),
            file("backgrounds/c.jpg", 400_000),
        ];
        let got = pick_wallpapers(&files, 6);
        assert_eq!(got[0].path, "backgrounds/c.jpg");
        assert_eq!(got.len(), 3);
    }

    #[test]
    fn budget_and_block() {
        let mut c = PictureCache::default();
        let now = 1_000_000;
        for _ in 0..GITHUB_TILE_BUDGET {
            assert!(c.take_github_call(now, true));
        }
        assert!(!c.take_github_call(now, true), "tile budget spent");
        assert!(
            c.take_github_call(now, false),
            "the opened card has the rest"
        );
        assert!(
            c.take_github_call(now + 3600, true),
            "a new hour, a new budget"
        );
        c.blocked_until.insert("github.com".into(), now + 10);
        assert!(!c.take_github_call(now + 5, false));
    }
}
