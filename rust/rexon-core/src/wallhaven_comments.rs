//! Wallhaven comments: the picture page read under the person's own account.
//!
//! Why a page and why an account. API v1 has no comments, and the picture page
//! (`https://wallhaven.cc/w/<id>`, robots.txt allows it) carries them only for
//! signed-in members: a guest gets the page without any comment markup
//! (checked on 07.12.2026 on two of the most favourited pictures). So:
//!
//! * not signed in — no request at all: the card says that the comments are
//!   on the site for members and offers to sign in;
//! * signed in — the page is asked with the session cookie through the shared
//!   Wallhaven request counter and reply memory ([`crate::wallhaven::fetch_with`]),
//!   parsed here; the collapsed replies of a thread come from the same JSON
//!   request the site's own script makes (`.toggle-comment-replies` → `{views}`).
//!
//! Signing in: Rexon never sees the password. The person signs in on the real
//! `wallhaven.cc/login` page in a browser window of the wallpaper host
//! (`rexon-wallpaper-host --mode web --login …`, captcha and two-factor work
//! as on the site); its browser profile lives in the runtime directory, the
//! session cookies are taken from it ([`read_profile_cookies`], the Chromium
//! cookie DB reader is the shared one of `steam_token`) and the profile is
//! removed. The cookies go to the desktop keyring ([`crate::secret_store`]);
//! without a keyring they live in memory until Rexon closes and are NEVER
//! written to disk. The cookie is sent only to `https://wallhaven.cc/` and
//! never follows a redirect ([`cookie_allowed`], `UreqNet::without_redirects`).
//!
//! Markup changes: the page is someone else's. Whatever is not recognised
//! becomes "no comments" in the card plus one line in the log, never an error
//! window. A page that suddenly looks like a guest's means the session has
//! expired: Rexon quietly forgets it and the card offers to sign in again.
//!
//! ⚠️ The markup of a member's page is RECONSTRUCTED from the site's own script
//! (`#comments`, `.comment[data-author]`, `.comment-body`, `.comment-replies`,
//! `.comment-is-reply`, `.toggle-comment-replies`) and from the guest page
//! (avatar, `.username`, `<time datetime>` as in the uploader block). The test
//! fixtures say so; a real page is saved with `REXON_WALLHAVEN_SAVE_PAGES`
//! ([`save_dir`]) to replace them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::aur::{element_inner, html_to_text, strip_tags};
use crate::net::NetError;
use crate::wallhaven::{self, FetchError};

/// Pages and JSON requests that may carry the sign-in cookie: the site itself
/// over https, nothing else (not the picture hosts, not other domains).
pub const COOKIE_PREFIX: &str = "https://wallhaven.cc/";
/// The site's sign-in page — what the login window opens.
pub const LOGIN_URL: &str = "https://wallhaven.cc/login";
/// The session cookie of the site.
pub const SESSION_COOKIE: &str = "wallhaven_session";
/// "Remember me" cookies start with this.
pub const REMEMBER_PREFIX: &str = "remember_";
/// How many collapsed reply threads of one page are opened (each is one more
/// request to the site).
pub const MAX_REPLY_REQUESTS: usize = 5;
/// The `--login` value of the wallpaper host for this site.
pub const LOGIN_SITE: &str = "wallhaven";
/// Environment variable: a directory where signed-in pages are saved
/// (redacted) to become test fixtures.
pub const SAVE_PAGES_ENV: &str = "REXON_WALLHAVEN_SAVE_PAGES";
/// Log area.
const LOG: &str = "wallhaven";

// ═══════════════════════════════════════════════════════════════════════
//  Parsing the page
// ═══════════════════════════════════════════════════════════════════════

/// One comment as the card shows it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Comment {
    pub author: String,
    /// As the site gives it: ISO time (`2026-07-25T05:49:02+00:00`) or its text.
    pub date: String,
    /// Avatar address on wallhaven.cc, or empty.
    pub avatar: String,
    /// Plain text, paragraphs as newlines.
    pub text: String,
    /// 0 — a comment, 1 — a reply.
    pub depth: i64,
}

/// What the page says.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PageView {
    /// The page was made for a signed-in member.
    pub signed_in: bool,
    pub comments: Vec<Comment>,
    /// Collapsed replies: (index of the thread's comment in `comments`,
    /// address of the JSON request).
    pub reply_requests: Vec<(usize, String)>,
}

/// Why the page is not recognised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// Not a picture page at all (a bot check, an error page).
    NotAPicturePage,
    /// A member's page without the comment section: the markup has changed.
    NoCommentSection,
}

/// An opening tag: name, attributes and where it ends.
struct OpenTag {
    start: usize,
    end: usize,
    name: String,
    attrs: Vec<(String, String)>,
}

impl OpenTag {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    fn has_class(&self, class: &str) -> bool {
        self.attr("class")
            .is_some_and(|c| c.split_ascii_whitespace().any(|t| t == class))
    }
}

/// All opening tags of `html`, in order. Comments, closing tags and
/// declarations are skipped; attribute values in either quote, or bare.
fn open_tags(html: &str) -> Vec<OpenTag> {
    let bytes = html.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(rel) = html[i..].find('<') {
        let start = i + rel;
        if html[start..].starts_with("<!--") {
            i = html[start..]
                .find("-->")
                .map(|e| start + e + 3)
                .unwrap_or(html.len());
            continue;
        }
        let mut p = start + 1;
        let name_from = p;
        while p < bytes.len() && (bytes[p].is_ascii_alphanumeric() || bytes[p] == b'-') {
            p += 1;
        }
        if p == name_from {
            i = start + 1;
            continue;
        }
        let name = html[name_from..p].to_ascii_lowercase();
        let mut attrs = Vec::new();
        loop {
            while p < bytes.len() && bytes[p].is_ascii_whitespace() {
                p += 1;
            }
            if p >= bytes.len() {
                break;
            }
            if bytes[p] == b'>' {
                p += 1;
                break;
            }
            if bytes[p] == b'/' {
                p += 1;
                continue;
            }
            let key_from = p;
            while p < bytes.len()
                && !bytes[p].is_ascii_whitespace()
                && !matches!(bytes[p], b'=' | b'>' | b'/')
            {
                p += 1;
            }
            let key = html[key_from..p].to_ascii_lowercase();
            while p < bytes.len() && bytes[p].is_ascii_whitespace() {
                p += 1;
            }
            let mut value = String::new();
            if p < bytes.len() && bytes[p] == b'=' {
                p += 1;
                while p < bytes.len() && bytes[p].is_ascii_whitespace() {
                    p += 1;
                }
                if p < bytes.len() && (bytes[p] == b'"' || bytes[p] == b'\'') {
                    let q = bytes[p];
                    let v_from = p + 1;
                    let v_end = html[v_from..]
                        .bytes()
                        .position(|b| b == q)
                        .map(|e| v_from + e)
                        .unwrap_or(html.len());
                    value = html[v_from..v_end].to_string();
                    p = (v_end + 1).min(html.len());
                } else {
                    let v_from = p;
                    while p < bytes.len() && !bytes[p].is_ascii_whitespace() && bytes[p] != b'>' {
                        p += 1;
                    }
                    value = html[v_from..p].to_string();
                }
            }
            if key.is_empty() {
                p += 1;
                continue;
            }
            attrs.push((key, crate::translator::html_unescape(&value)));
        }
        out.push(OpenTag {
            start,
            end: p.min(html.len()),
            name,
            attrs,
        });
        i = p.max(start + 1).min(html.len());
    }
    out
}

/// The element's contents right after its opening tag (void tags have none).
fn inner<'a>(html: &'a str, tag: &OpenTag) -> &'a str {
    element_inner(&html[tag.end..], &tag.name)
}

/// Whether the page is a picture page (a bot check or an error page is not).
pub fn is_picture_page(html: &str) -> bool {
    html.contains("id=\"wallpaper\"") || html.contains("id=\"showcase\"")
}

/// Whether the page was made for a guest: it links to the sign-in page.
pub fn is_guest_page(html: &str) -> bool {
    open_tags(html).iter().any(|t| {
        t.name == "a"
            && t.attr("href").is_some_and(|h| {
                let h = h.trim_end_matches('/');
                h == LOGIN_URL || h == "/login" || h == "//wallhaven.cc/login"
            })
    })
}

/// An avatar address only from wallhaven.cc over https; a placeholder
/// (`data:`) or another host — empty.
fn avatar_url(src: &str) -> String {
    let src = src.trim();
    let abs = if let Some(rest) = src.strip_prefix("//") {
        format!("https://{rest}")
    } else if src.starts_with('/') {
        format!("https://wallhaven.cc{src}")
    } else {
        src.to_string()
    };
    let ok = abs.starts_with("https://wallhaven.cc/images/")
        || abs.starts_with("https://w.wallhaven.cc/")
        || abs.starts_with("https://th.wallhaven.cc/");
    if ok && !abs.contains("..") {
        abs
    } else {
        String::new()
    }
}

/// An address of the site from markup (absolute or from the root); other
/// hosts — `None`.
fn site_url(href: &str) -> Option<String> {
    let href = href.trim();
    let abs = if href.starts_with('/') && !href.starts_with("//") {
        format!("https://wallhaven.cc{href}")
    } else if let Some(rest) = href.strip_prefix("//") {
        format!("https://{rest}")
    } else {
        href.to_string()
    };
    cookie_allowed(&abs).then_some(abs)
}

/// One comment from its element: the author from `data-author` (or the
/// `.username` link), the time from `<time>`, the avatar from the first avatar
/// picture, the text from `.comment-body`.
fn comment_from(html: &str, tag: &OpenTag, depth: i64) -> Option<Comment> {
    let body = inner(html, tag);
    let tags = open_tags(body);
    let mut author = tag.attr("data-author").unwrap_or("").trim().to_string();
    if author.is_empty() {
        if let Some(u) = tags.iter().find(|t| t.has_class("username")) {
            author = strip_tags(inner(body, u)).trim().to_string();
        }
    }
    let date = tags
        .iter()
        .find(|t| t.name == "time")
        .map(|t| {
            t.attr("datetime")
                .or(t.attr("title"))
                .map(str::to_string)
                .unwrap_or_else(|| strip_tags(inner(body, t)).trim().to_string())
        })
        .unwrap_or_default();
    let avatar = tags
        .iter()
        .filter(|t| t.name == "img")
        .filter_map(|t| {
            // A lazily loaded picture keeps its address in `data-src`.
            let src = t.attr("data-src").or(t.attr("src")).unwrap_or("");
            let marked = t.has_class("avatar")
                || t.attr("class").is_some_and(|c| c.contains("avatar"))
                || src.contains("/avatar/");
            marked.then(|| avatar_url(src))
        })
        .find(|a| !a.is_empty())
        .unwrap_or_default();
    let text = tags
        .iter()
        .find(|t| t.has_class("comment-body"))
        .map(|t| html_to_text(inner(body, t)))
        .unwrap_or_default();
    if author.is_empty() && text.is_empty() {
        return None;
    }
    Some(Comment {
        author,
        date,
        avatar,
        text,
        depth,
    })
}

/// Comments of a piece of markup in order; a comment is a reply when it is
/// marked so or lies inside a `.comment-replies` block (`reply_default` — for
/// the JSON answer, which holds replies only). Also the collapsed reply
/// requests with the index of their thread.
fn scan(html: &str, reply_default: bool) -> (Vec<Comment>, Vec<(usize, String)>) {
    let tags = open_tags(html);
    let replies: Vec<(usize, usize)> = tags
        .iter()
        .filter(|t| t.has_class("comment-replies"))
        .map(|t| (t.start, t.end + inner(html, t).len()))
        .collect();
    let inside = |at: usize| replies.iter().any(|(a, b)| at > *a && at < *b);
    let mut comments = Vec::new();
    let mut requests = Vec::new();
    let mut thread: Option<usize> = None;
    for t in &tags {
        if t.has_class("comment") {
            let reply = reply_default || t.has_class("comment-is-reply") || inside(t.start);
            if let Some(c) = comment_from(html, t, i64::from(reply)) {
                if !reply {
                    thread = Some(comments.len());
                }
                comments.push(c);
            }
        } else if t.has_class("toggle-comment-replies") {
            if let (Some(n), Some(url)) = (thread, t.attr("href").and_then(site_url)) {
                requests.push((n, url));
            }
        }
    }
    (comments, requests)
}

/// Parse a picture page.
pub fn parse_page(html: &str) -> Result<PageView, ParseError> {
    if !is_picture_page(html) {
        return Err(ParseError::NotAPicturePage);
    }
    if is_guest_page(html) {
        return Ok(PageView::default());
    }
    let tags = open_tags(html);
    let Some(section) = tags.iter().find(|t| t.attr("id") == Some("comments")) else {
        return Err(ParseError::NoCommentSection);
    };
    let (comments, reply_requests) = scan(inner(html, section), false);
    Ok(PageView {
        signed_in: true,
        comments,
        reply_requests,
    })
}

/// The answer of a collapsed replies request: `{"views": "<markup>"}` (the
/// site's script appends `views` as markup; an array of pieces is taken too).
pub fn parse_replies(body: &[u8]) -> Result<Vec<Comment>, String> {
    let v: Value = serde_json::from_slice(body).map_err(|e| e.to_string())?;
    let markup = match v.get("views") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join("\n"),
        _ => return Err("no views in the replies answer".to_string()),
    };
    Ok(scan(&markup, true).0)
}

/// Put the full replies of thread `thread` in place of the shown ones.
pub fn merge_replies(comments: &mut Vec<Comment>, thread: usize, replies: Vec<Comment>) {
    if thread >= comments.len() {
        return;
    }
    let from = thread + 1;
    let mut to = from;
    while to < comments.len() && comments[to].depth > 0 {
        to += 1;
    }
    comments.splice(from..to, replies);
}

// ═══════════════════════════════════════════════════════════════════════
//  The session
// ═══════════════════════════════════════════════════════════════════════

/// The sign-in cookies of the site: only the session and "remember me".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub cookies: Vec<(String, String)>,
}

impl Session {
    /// Whether there is something that signs in.
    pub fn is_usable(&self) -> bool {
        self.cookies
            .iter()
            .any(|(n, v)| !v.is_empty() && (n == SESSION_COOKIE || n.starts_with(REMEMBER_PREFIX)))
    }

    /// The `Cookie` header.
    pub fn header(&self) -> String {
        self.cookies
            .iter()
            .map(|(n, v)| format!("{n}={v}"))
            .collect::<Vec<_>>()
            .join("; ")
    }
}

/// Whether a request to `url` may carry the sign-in cookie.
pub fn cookie_allowed(url: &str) -> bool {
    url.starts_with(COOKIE_PREFIX) && !url.contains("..") && !url.contains('@')
}

/// Whether a cookie belongs to the sign-in: the site's own host and a sign-in
/// name. Analytics and anything of other hosts stay behind.
pub fn is_sign_in_cookie(host: &str, name: &str) -> bool {
    let host_ok = matches!(host, "wallhaven.cc" | ".wallhaven.cc");
    host_ok && (name == SESSION_COOKIE || name.starts_with(REMEMBER_PREFIX))
}

/// Cookie DB files of a QtWebEngine profile directory (newer Chromium keeps
/// it under `Network/`).
fn profile_cookie_dbs(dir: &Path) -> Vec<PathBuf> {
    [dir.join("Cookies"), dir.join("Network").join("Cookies")]
        .into_iter()
        .filter(|p| p.is_file())
        .collect()
}

/// Why no cookies were taken from the login window's profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    /// The window wrote no cookie DB (it was closed before anything loaded).
    NoDatabase,
    /// The DB has no sign-in cookies: the person did not sign in.
    NotSignedIn,
}

/// The sign-in cookies from the login window's browser profile. The value is
/// either plain (`value`) or Chromium "v10" (`encrypted_value`, the shared
/// decryption of `steam_token`).
pub fn read_profile_cookies(dir: &Path) -> Result<Session, ProfileError> {
    let dbs = profile_cookie_dbs(dir);
    if dbs.is_empty() {
        return Err(ProfileError::NoDatabase);
    }
    let mut session = Session::default();
    for db in dbs {
        for (host, name, value, enc) in read_cookie_rows(&db) {
            if !is_sign_in_cookie(&host, &name) {
                continue;
            }
            let value = if !value.is_empty() {
                value
            } else {
                crate::steam_token::decrypt_v10(&enc).unwrap_or_default()
            };
            if value.is_empty() || session.cookies.iter().any(|(n, _)| *n == name) {
                continue;
            }
            session.cookies.push((name, value));
        }
    }
    if session.is_usable() {
        Ok(session)
    } else {
        Err(ProfileError::NotSignedIn)
    }
}

/// `(host_key, name, value, encrypted_value)` of the site's rows of one DB.
/// Failures are an empty list; paths and values go nowhere.
fn read_cookie_rows(db: &Path) -> Vec<(String, String, String, Vec<u8>)> {
    use rusqlite::OpenFlags;
    let Some(path) = db.to_str() else {
        return Vec::new();
    };
    let uri = format!(
        "file:{}?immutable=1&mode=ro",
        crate::steam_token::uri_escape(path)
    );
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI;
    let Ok(conn) = rusqlite::Connection::open_with_flags(uri, flags) else {
        return Vec::new();
    };
    let sql = "SELECT host_key, name, value, encrypted_value FROM cookies \
               WHERE host_key IN ('wallhaven.cc', '.wallhaven.cc')";
    let Ok(mut stmt) = conn.prepare(sql) else {
        return Vec::new();
    };
    let Ok(rows) = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2).unwrap_or_default(),
            r.get::<_, Vec<u8>>(3).unwrap_or_default(),
        ))
    }) else {
        return Vec::new();
    };
    rows.filter_map(Result::ok).collect()
}

/// The login window's profile directory: in the runtime directory (memory,
/// only the user's), never in the home folder.
pub fn login_profile_dir() -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join(format!("rexon-wallhaven-login-{}", std::process::id()))
}

/// Remove the login window's profile (the cookies inside must not stay).
pub fn remove_login_profile(dir: &Path) {
    if dir.exists() {
        if let Err(e) = std::fs::remove_dir_all(dir) {
            crate::log_warn!(LOG, "login profile not removed: {}", e.kind());
        }
    }
}

// ── The sign-in window's words ────────────────────────────────────────────

/// Title of the sign-in window.
pub fn login_window_title() -> String {
    crate::i18n::tr("Sign in to Wallhaven")
}

/// The line above the site's page in the sign-in window.
pub fn login_window_hint() -> String {
    crate::i18n::tr(
        "This is the real wallhaven.cc page. Your password goes only to the site — Rexon \
         never sees it. Once you are signed in, the window closes by itself.",
    )
}

/// Shown for a moment before the window closes.
pub fn login_window_done() -> String {
    crate::i18n::tr("Signed in. Closing…")
}

// ── The card's words ───────────────────────────────────────────────────────

/// Instead of comments when the person is not signed in.
pub fn comments_for_members_text() -> String {
    crate::i18n::tr(
        "Wallhaven shows comments only to signed-in members. Read them on the site, \
         or sign in to Wallhaven here to see them in the card.",
    )
}

/// The button that opens the sign-in window.
pub fn sign_in_btn() -> String {
    crate::i18n::tr("Sign in to Wallhaven")
}

/// The button that forgets the sign-in.
pub fn sign_out_btn() -> String {
    crate::i18n::tr("Sign out of Wallhaven")
}

/// The button that opens the picture page on the site.
pub fn open_on_site_btn() -> String {
    crate::we_util::with_external_mark(&crate::i18n::tr("Comments on wallhaven.cc"))
}

/// Status line: signed in, kept in the keyring.
pub fn signed_in_status() -> String {
    crate::i18n::tr("Signed in to Wallhaven. Rexon keeps the sign-in in the system keyring.")
}

/// Status line: signed in, but there is no keyring.
pub fn signed_in_memory_only_status() -> String {
    crate::i18n::tr(
        "Signed in to Wallhaven until Rexon closes: there is no system keyring to keep \
         the sign-in safely, and Rexon does not write it to disk.",
    )
}

/// Status line: the window closed, but no sign-in came out of it.
pub fn sign_in_failed_status() -> String {
    crate::i18n::tr("Couldn't sign in to Wallhaven. Try again.")
}

/// Status line after signing out.
pub fn signed_out_status() -> String {
    crate::i18n::tr("Signed out of Wallhaven.")
}

// ── Keeping the session ───────────────────────────────────────────────────

fn secret_attrs() -> HashMap<&'static str, &'static str> {
    [
        ("application", "rexon"),
        ("service", "wallhaven.cc"),
        ("kind", "sign-in-cookies"),
    ]
    .into_iter()
    .collect()
}

/// Where the session lives now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// In the desktop keyring: survives a restart.
    Keyring,
    /// Only in memory: no keyring (or it refused); gone when Rexon closes.
    MemoryOnly,
}

#[derive(Default)]
struct Slot {
    loaded: bool,
    session: Option<Session>,
}

fn slot() -> &'static Mutex<Slot> {
    static SLOT: OnceLock<Mutex<Slot>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(Slot::default()))
}

/// The current session: from memory, the first time from the keyring. Talks
/// to the keyring — not from the interface thread.
pub fn live_session() -> Option<Session> {
    let mut s = slot().lock().unwrap_or_else(|e| e.into_inner());
    if !s.loaded {
        s.loaded = true;
        match crate::secret_store::lookup(&secret_attrs()) {
            Ok(Some(raw)) => match serde_json::from_str::<Session>(&raw) {
                Ok(sess) if sess.is_usable() => s.session = Some(sess),
                _ => crate::log_warn!(LOG, "stored sign-in is unreadable, ignored"),
            },
            Ok(None) => {}
            Err(e) => crate::log_warn!(LOG, "keyring not read: {e}"),
        }
    }
    s.session.clone()
}

/// Whether the person is signed in (memory only; no keyring call).
pub fn signed_in_now() -> bool {
    slot().lock().map(|s| s.session.is_some()).unwrap_or(false)
}

/// Keep a fresh session: memory at once, then the keyring.
pub fn live_keep(session: Session) -> Kept {
    let raw = serde_json::to_string(&session).unwrap_or_default();
    {
        let mut s = slot().lock().unwrap_or_else(|e| e.into_inner());
        s.loaded = true;
        s.session = Some(session);
    }
    forget_pages();
    match crate::secret_store::store(&tr_label(), &secret_attrs(), &raw) {
        Ok(()) => Kept::Keyring,
        Err(e) => {
            crate::log_warn!(LOG, "sign-in kept in memory only: {e}");
            Kept::MemoryOnly
        }
    }
}

/// The keyring item label (shown by the keyring's own manager).
fn tr_label() -> String {
    crate::i18n::tr("Rexon: Wallhaven sign-in")
}

/// Forget the session everywhere: memory, keyring, remembered member pages.
pub fn live_forget(reason: &str) {
    {
        let mut s = slot().lock().unwrap_or_else(|e| e.into_inner());
        s.loaded = true;
        s.session = None;
    }
    forget_pages();
    if let Err(e) = crate::secret_store::clear(&secret_attrs()) {
        crate::log_warn!(LOG, "keyring item not removed: {e}");
    }
    crate::log_info!(LOG, "signed out of Wallhaven ({reason})");
}

/// Member pages in the shared reply memory must not outlive the session.
fn forget_pages() {
    wallhaven::live_gate()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .forget_prefix(&format!("{}w/", COOKIE_PREFIX));
}

// ═══════════════════════════════════════════════════════════════════════
//  Fetching
// ═══════════════════════════════════════════════════════════════════════

/// What the card shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// Not signed in (or the session has just expired): offer to sign in.
    SignedOut,
    /// Signed in: the comments (empty — none, or the page was not understood).
    SignedIn(Vec<Comment>),
}

/// Comments of picture `wid` with transport `get` (production: the cookie
/// transport of [`live_comments`]); `save` keeps the raw answers for fixtures.
/// `Err(Expired)` — the site no longer takes the sign-in.
pub fn comments_with(
    wid: &str,
    get: &mut dyn FnMut(&str) -> Result<Vec<u8>, FetchError>,
    save: &mut dyn FnMut(&str, &[u8]),
) -> Result<Answer, Expired> {
    let url = wallhaven::page_url(wid);
    let body = match get(&url) {
        Ok(b) => b,
        // A redirect means the site sends a guest to sign in.
        Err(FetchError::Net(NetError::Status { code, .. })) if (300..400).contains(&code) => {
            return Err(Expired);
        }
        Err(e) => {
            crate::log_warn!(LOG, "comments of {wid} not fetched: {e:?}");
            return Ok(Answer::SignedIn(Vec::new()));
        }
    };
    let html = String::from_utf8_lossy(&body);
    save(&format!("page-{wid}.html"), redact(&html).as_bytes());
    let mut view = match parse_page(&html) {
        Ok(v) => v,
        Err(e) => {
            crate::log_warn!(LOG, "comments of {wid}: page markup not recognised ({e:?})");
            return Ok(Answer::SignedIn(Vec::new()));
        }
    };
    if !view.signed_in {
        return Err(Expired);
    }
    // Later threads first: merging a thread shifts the indices after it.
    let mut requests = view.reply_requests.clone();
    requests.truncate(MAX_REPLY_REQUESTS);
    requests.sort_by(|a, b| b.0.cmp(&a.0));
    for (n, (thread, url)) in requests.into_iter().enumerate() {
        match get(&url).map_err(|e| format!("{e:?}")).and_then(|b| {
            save(
                &format!("replies-{wid}-{n}.json"),
                redact(&String::from_utf8_lossy(&b)).as_bytes(),
            );
            parse_replies(&b)
        }) {
            Ok(replies) if !replies.is_empty() => {
                merge_replies(&mut view.comments, thread, replies)
            }
            Ok(_) => {}
            Err(e) => crate::log_warn!(LOG, "replies of {wid} not read: {e}"),
        }
    }
    Ok(Answer::SignedIn(view.comments))
}

/// The session is no longer valid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Expired;

/// Saved pages are fixtures: the per-session form token goes, the rest stays.
pub fn redact(html: &str) -> String {
    let mut out = html.to_string();
    for (open, close) in [
        ("name=\"csrf-token\" content=\"", "\""),
        ("name=\"_token\" value=\"", "\""),
        ("\"_token\":\"", "\""),
    ] {
        let mut from = 0;
        while let Some(a) = out[from..].find(open) {
            let start = from + a + open.len();
            let Some(len) = out[start..].find(close) else {
                break;
            };
            out.replace_range(start..start + len, "REDACTED");
            from = start + "REDACTED".len();
        }
    }
    out
}

/// The directory for saving signed-in pages, if the developer asked for it.
pub fn save_dir() -> Option<PathBuf> {
    std::env::var_os(SAVE_PAGES_ENV)
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
}

/// Comments of picture `wid` from the live site. Without a session — no
/// request at all.
pub fn live_comments(wid: &str, token: &crate::net::CancelToken) -> Answer {
    if !wallhaven::valid_id(wid) {
        return Answer::SignedOut;
    }
    let Some(session) = live_session() else {
        return Answer::SignedOut;
    };
    let mut net = crate::net::UreqNet::new()
        .with_cancel(token.clone())
        .without_redirects()
        .with_headers(vec![("Cookie".to_string(), session.header())]);
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    };
    let mut get = |url: &str| -> Result<Vec<u8>, FetchError> {
        if !cookie_allowed(url) {
            return Err(FetchError::Parse("not a wallhaven.cc page".to_string()));
        }
        let mut raw = |u: &str| {
            crate::net::NetIo::get(&mut net, u, crate::ocs::USER_AGENT, wallhaven::TIMEOUT_SECS)
        };
        wallhaven::fetch_with(wallhaven::live_gate(), url, false, &now, &mut raw)
    };
    let dir = save_dir();
    let mut save = |name: &str, bytes: &[u8]| {
        if let Some(d) = &dir {
            let _ = std::fs::create_dir_all(d);
            if let Err(e) = std::fs::write(d.join(name), bytes) {
                crate::log_warn!(LOG, "page not saved: {}", e.kind());
            }
        }
    };
    match comments_with(wid, &mut get, &mut save) {
        Ok(a) => a,
        Err(Expired) => {
            live_forget("the site no longer accepts the sign-in");
            Answer::SignedOut
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEMBER: &str = include_str!("../tests/data/wallhaven/page_member_reconstructed.html");
    const GUEST: &str = include_str!("../tests/data/wallhaven/page_guest_reconstructed.html");
    const REPLIES: &[u8] = include_bytes!("../tests/data/wallhaven/replies_reconstructed.json");

    #[test]
    fn member_page_comments_in_order() {
        let v = parse_page(MEMBER).unwrap();
        assert!(v.signed_in);
        let names: Vec<(&str, i64)> = v
            .comments
            .iter()
            .map(|c| (c.author.as_str(), c.depth))
            .collect();
        assert_eq!(
            names,
            vec![
                ("Bishoujo", 0),
                ("lumberjacck", 1),
                ("Kaz", 0),
                ("nyan_cat", 0)
            ]
        );
        let first = &v.comments[0];
        assert_eq!(first.date, "2026-07-25T05:49:02+00:00");
        assert_eq!(
            first.avatar,
            "https://wallhaven.cc/images/user/avatar/32/1657330_eb8d834e6438.jpg"
        );
        assert_eq!(first.text, "Love the colours.\nWhere is this from?");
        // The lazily loaded avatar: `data-src`, not the placeholder.
        assert_eq!(
            v.comments[2].avatar,
            "https://wallhaven.cc/images/user/avatar/32/22_ab.png"
        );
        // A user without an avatar, entities decoded.
        assert_eq!(v.comments[3].avatar, "");
        assert_eq!(v.comments[3].text, "<3 & thanks");
        assert_eq!(
            v.reply_requests,
            vec![(0, "https://wallhaven.cc/comment/replies/1001".to_string())]
        );
    }

    #[test]
    fn guest_page_is_not_signed_in() {
        assert!(is_guest_page(GUEST));
        let v = parse_page(GUEST).unwrap();
        assert!(!v.signed_in);
        assert!(v.comments.is_empty());
        assert!(!is_guest_page(MEMBER));
    }

    #[test]
    fn replies_answer_replaces_the_thread() {
        let mut v = parse_page(MEMBER).unwrap();
        let replies = parse_replies(REPLIES).unwrap();
        assert_eq!(replies.len(), 3);
        assert!(replies.iter().all(|c| c.depth == 1));
        merge_replies(&mut v.comments, 0, replies);
        let names: Vec<&str> = v.comments.iter().map(|c| c.author.as_str()).collect();
        assert_eq!(
            names,
            // The three replies of the first thread, then the next comments.
            vec![
                "Bishoujo",
                "lumberjacck",
                "mod_team",
                "Kaz",
                "Kaz",
                "nyan_cat"
            ]
        );
    }

    #[test]
    fn broken_markup_is_an_error_not_a_panic() {
        // A member page whose comment section was renamed.
        let renamed = MEMBER.replace("id=\"comments\"", "id=\"discussion\"");
        assert_eq!(parse_page(&renamed), Err(ParseError::NoCommentSection));
        // A bot check instead of the page.
        assert_eq!(
            parse_page("<html><title>Just a moment...</title></html>"),
            Err(ParseError::NotAPicturePage)
        );
        // Cut in the middle, unclosed tags and quotes: no panic, what is whole is read.
        for cut in [10, 500, MEMBER.len() / 2, MEMBER.len() - 7] {
            let mut at = cut.min(MEMBER.len());
            while !MEMBER.is_char_boundary(at) {
                at -= 1;
            }
            let _ = parse_page(&MEMBER[..at]);
        }
        let _ = parse_page(
            "<div id=\"showcase\"><div id=\"comments\"><div class=\"comment\" data-author=\"x",
        );
        // The classes renamed: the section is there, the comments are not
        // recognised — an empty list, not a crash.
        let classes = MEMBER
            .replace("class=\"comment\"", "class=\"post\"")
            .replace("class=\"comment ", "class=\"post ");
        assert!(parse_page(&classes).unwrap().comments.is_empty());
        assert!(parse_replies(b"{}").is_err());
        assert!(parse_replies(b"not json").is_err());
    }

    #[test]
    fn foreign_addresses_never_get_the_cookie() {
        assert!(cookie_allowed("https://wallhaven.cc/w/3q6m6y"));
        assert!(!cookie_allowed("https://wallhaven.cc.evil.org/w/1"));
        assert!(!cookie_allowed("http://wallhaven.cc/w/1"));
        assert!(!cookie_allowed("https://w.wallhaven.cc/full/a.jpg"));
        assert!(!cookie_allowed("https://wallhaven.cc@evil.org/"));
        assert_eq!(avatar_url("https://evil.org/images/user/avatar/a.png"), "");
        assert_eq!(avatar_url("data:image/gif;base64,R0lG"), "");
        assert_eq!(site_url("https://evil.org/comment/replies/1"), None);
        assert_eq!(
            site_url("/comment/replies/1"),
            Some("https://wallhaven.cc/comment/replies/1".to_string())
        );
    }

    #[test]
    fn only_sign_in_cookies_are_taken() {
        assert!(is_sign_in_cookie(".wallhaven.cc", "wallhaven_session"));
        assert!(is_sign_in_cookie(
            "wallhaven.cc",
            "remember_web_59ba36addc2b2f94"
        ));
        assert!(!is_sign_in_cookie(".wallhaven.cc", "_pk_id.1.abcd"));
        assert!(!is_sign_in_cookie(".wallhaven.cc", "XSRF-TOKEN"));
        assert!(!is_sign_in_cookie(".evil.org", "wallhaven_session"));
        let s = Session {
            cookies: vec![
                ("wallhaven_session".into(), "a".into()),
                ("remember_web_1".into(), "b".into()),
            ],
        };
        assert!(s.is_usable());
        assert_eq!(s.header(), "wallhaven_session=a; remember_web_1=b");
        assert!(!Session::default().is_usable());
    }

    #[test]
    fn profile_cookies_plain_and_v10() {
        let dir = std::env::temp_dir().join(format!("rexon-wh-cookies-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Network")).unwrap();
        assert_eq!(read_profile_cookies(&dir), Err(ProfileError::NoDatabase));
        let db = dir.join("Network").join("Cookies");
        let conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute_batch(
            "CREATE TABLE cookies (host_key TEXT, name TEXT, value TEXT, encrypted_value BLOB);",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO cookies VALUES ('.wallhaven.cc', '_pk_id.1', 'track', x'')",
            [],
        )
        .unwrap();
        drop(conn);
        assert_eq!(read_profile_cookies(&dir), Err(ProfileError::NotSignedIn));
        let conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute(
            "INSERT INTO cookies VALUES ('wallhaven.cc', 'wallhaven_session', 'sess', x'')",
            [],
        )
        .unwrap();
        // "v10" + AES-128-CBC of "remember-me" with the Chromium Linux key.
        let enc = crate::steam_token::tests_support::encrypt_v10("remember-me");
        conn.execute(
            "INSERT INTO cookies VALUES ('wallhaven.cc', 'remember_web_x', '', ?1)",
            [enc],
        )
        .unwrap();
        drop(conn);
        let s = read_profile_cookies(&dir).unwrap();
        assert_eq!(
            s.cookies,
            vec![
                ("wallhaven_session".to_string(), "sess".to_string()),
                ("remember_web_x".to_string(), "remember-me".to_string()),
            ]
        );
        remove_login_profile(&dir);
        assert!(!dir.exists());
    }

    #[test]
    fn expired_session_and_markup_failures() {
        let mut save = |_: &str, _: &[u8]| {};
        // The site redirects a guest.
        let mut redirect = |_: &str| {
            Err(FetchError::Net(NetError::Status {
                code: 302,
                reason: "Found".into(),
            }))
        };
        assert_eq!(
            comments_with("3q6m6y", &mut redirect, &mut save),
            Err(Expired)
        );
        // The page came for a guest.
        let mut guest = |_: &str| Ok(GUEST.as_bytes().to_vec());
        assert_eq!(comments_with("3q6m6y", &mut guest, &mut save), Err(Expired));
        // Markup not recognised: quietly no comments.
        let mut odd = |_: &str| Ok(b"<html>maintenance</html>".to_vec());
        assert_eq!(
            comments_with("3q6m6y", &mut odd, &mut save),
            Ok(Answer::SignedIn(Vec::new()))
        );
        // No network: quietly no comments, the session stays.
        let mut offline = |_: &str| {
            Err(FetchError::Net(NetError::Transport {
                detail: "offline".into(),
            }))
        };
        assert_eq!(
            comments_with("3q6m6y", &mut offline, &mut save),
            Ok(Answer::SignedIn(Vec::new()))
        );
    }

    #[test]
    fn member_page_with_replies_request() {
        let mut asked = Vec::new();
        let mut saved = Vec::new();
        let mut get = |url: &str| {
            asked.push(url.to_string());
            if url.contains("/comment/replies/") {
                Ok(REPLIES.to_vec())
            } else {
                Ok(MEMBER.as_bytes().to_vec())
            }
        };
        let mut save = |name: &str, _: &[u8]| saved.push(name.to_string());
        let Ok(Answer::SignedIn(list)) = comments_with("3q6m6y", &mut get, &mut save) else {
            panic!("signed-in answer expected");
        };
        assert_eq!(list.len(), 6);
        assert_eq!(
            asked,
            vec![
                "https://wallhaven.cc/w/3q6m6y".to_string(),
                "https://wallhaven.cc/comment/replies/1001".to_string()
            ]
        );
        assert_eq!(saved, vec!["page-3q6m6y.html", "replies-3q6m6y-0.json"]);
    }

    #[test]
    fn saved_pages_lose_the_form_token() {
        let html =
            "<meta name=\"csrf-token\" content=\"abc123\"><input name=\"_token\" value=\"zz\">";
        assert_eq!(
            redact(html),
            "<meta name=\"csrf-token\" content=\"REDACTED\"><input name=\"_token\" value=\"REDACTED\">"
        );
    }
}
