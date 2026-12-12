//! Pictures of an AUR wallpaper set that has no repository to list: the
//! source archive of the package.
//!
//! `ubuntu-wallpapers` takes its pictures from `archive.ubuntu.com`
//! (`…orig.tar.gz`, 890 MB on 07.12.2026), other sets from a project site.
//! There is no file list to ask for, so the only way to see the pictures is
//! the archive itself. It is heavy, so:
//!
//! * NOTHING is downloaded by itself: the card offers a button with the size
//!   learnt beforehand (a `HEAD` request, [`NetIo::content_length`]);
//! * the archive goes to the cache folder, the pictures are taken out of it
//!   (at most [`crate::repo_pictures::MAX_GALLERY`], chosen by the same rules
//!   as a repository's — [`crate::repo_pictures::pick_wallpapers`]), and the
//!   archive is deleted at once; nothing is installed;
//! * the taken pictures stay in `~/.cache/rexon/aur-archive-pictures/`, at
//!   most [`CACHE_MAX_BYTES`] in all and [`CACHE_MAX_AGE_SECS`] since last
//!   use: the card opened again shows them without the network.
//!
//! Formats: `tar.gz`/`tgz`, `tar.xz`/`txz`, plain `tar` (read as a stream —
//! the decompressed tar is never written to disk) and `zip` (deflate).
//! `tar.bz2`/`tar.zst` are not read (no decoder in the core) — the card says
//! so instead of offering a button.
//!
//! The tar reader is our own (a few dozen lines: ustar, GNU long names, pax
//! `path`): the decompressor writes into it ([`TarSink`]), so the same code
//! serves gzip and xz, and the archive is read twice — the list, then the
//! chosen files — without a temporary copy of the unpacked contents.

use crate::net::{NetError, NetIo};
use crate::repo_pictures::{pick_wallpapers, RepoFile, MAX_GALLERY};
use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// A larger archive is not downloaded.
pub const MAX_ARCHIVE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Unpacked contents larger than this are not read through (a zip bomb).
pub const MAX_UNPACKED_BYTES: u64 = 16 * 1024 * 1024 * 1024;
/// The cache folder under `~/.cache/rexon`.
pub const CACHE_DIR_NAME: &str = "aur-archive-pictures";
/// All taken pictures together stay under this.
pub const CACHE_MAX_BYTES: u64 = 200 * 1024 * 1024;
/// A set's pictures not looked at for this long are removed.
pub const CACHE_MAX_AGE_SECS: i64 = 30 * 24 * 3600;
/// Free space kept besides the archive itself.
pub const SPARE_BYTES: u64 = 512 * 1024 * 1024;
/// The index of a set's folder.
const INDEX_FILE: &str = "index.json";
/// The downloaded archive while it is used.
const ARCHIVE_FILE: &str = "archive.part";
const READ_CHUNK: usize = 256 * 1024;
const TIMEOUT_SECS: u64 = 30;

/// The archive formats that can be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    TarGz,
    TarXz,
    Tar,
    Zip,
}

/// The format by the address (`?…`/`#…` cut off); `None` — not an archive
/// or one that cannot be read.
pub fn archive_kind(url: &str) -> Option<ArchiveKind> {
    let path = url
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if path.ends_with(".tar.gz") || path.ends_with(".tgz") {
        Some(ArchiveKind::TarGz)
    } else if path.ends_with(".tar.xz") || path.ends_with(".txz") {
        Some(ArchiveKind::TarXz)
    } else if path.ends_with(".tar") {
        Some(ArchiveKind::Tar)
    } else if path.ends_with(".zip") {
        Some(ArchiveKind::Zip)
    } else {
        None
    }
}

/// Whether the address is an archive at all (readable or not).
pub fn is_archive_url(url: &str) -> bool {
    let path = url
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    archive_kind(url).is_some()
        || [".tar.bz2", ".tbz2", ".tar.zst", ".tzst", ".tar.lz", ".7z"]
            .iter()
            .any(|e| path.ends_with(e))
}

/// The source archive of a `.SRCINFO`: the first plain-file source (not a
/// version control checkout) that is an archive on http(s).
pub fn archive_of_srcinfo(src: &crate::aur_trust::SrcInfo) -> Option<String> {
    src.sources
        .iter()
        .filter(|s| s.vcs.is_empty())
        .map(|s| s.url.as_str())
        .find(|u| (u.starts_with("https://") || u.starts_with("http://")) && is_archive_url(u))
        .map(str::to_string)
}

// ── The cache of taken pictures ───────────────────────────────────────────

/// The cache root for the home directory.
pub fn cache_root(home: &str) -> String {
    format!(
        "{}/{CACHE_DIR_NAME}",
        crate::appearance_cache::cache_dir(home)
    )
}

/// The folder of one set: the package base and a short mark of the address
/// (a new version is a new archive and a new folder).
pub fn set_dir(root: &str, pkgbase: &str, url: &str) -> String {
    use sha2::Digest;
    let safe: String = pkgbase
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let digest = sha2::Sha256::digest(url.as_bytes());
    let mark: String = digest.iter().take(4).map(|b| format!("{b:02x}")).collect();
    format!("{root}/{safe}-{mark}")
}

/// The index of a set's folder.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetIndex {
    pub url: String,
    /// The archive size it was taken from.
    pub archive_bytes: u64,
    /// File names in the folder, the tile's first.
    pub pictures: Vec<String>,
    /// The archive paths they came from (for the gallery's order and checks).
    pub sources: Vec<String>,
    pub made_at: i64,
    pub used_at: i64,
}

fn read_index(dir: &Path) -> Option<SetIndex> {
    let text = std::fs::read_to_string(dir.join(INDEX_FILE)).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_index(dir: &Path, idx: &SetIndex) -> io::Result<()> {
    let text = serde_json::to_string(idx).map_err(io::Error::other)?;
    crate::utils::atomic_write(&dir.join(INDEX_FILE).to_string_lossy(), &text)
}

/// The pictures already taken from this archive (full paths, the tile's
/// first), and the folder marked as used now. `None` — not taken yet, or a
/// file is missing.
pub fn cached_pictures(dir: &str, now: i64) -> Option<Vec<String>> {
    let dir = Path::new(dir);
    let mut idx = read_index(dir)?;
    if idx.pictures.is_empty() {
        return None;
    }
    let paths: Vec<String> = idx
        .pictures
        .iter()
        .map(|p| dir.join(p).to_string_lossy().into_owned())
        .collect();
    if !paths.iter().all(|p| Path::new(p).is_file()) {
        return None;
    }
    idx.used_at = now;
    let _ = write_index(dir, &idx);
    Some(paths)
}

fn dir_bytes(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

/// Keep the cache within its limits: folders unused for
/// [`CACHE_MAX_AGE_SECS`] go, then the least recently used ones until the
/// whole is under [`CACHE_MAX_BYTES`]. `keep` — the folder just made (never
/// removed). A folder without an index (an interrupted download) goes too.
pub fn prune_cache(root: &str, now: i64, keep: &str) {
    let keep = Path::new(keep);
    let mut sets: Vec<CacheEntry> = Vec::new();
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let path = entry.path();
        if !path.is_dir() || path == keep {
            continue;
        }
        match read_index(&path) {
            Some(idx) => sets.push(CacheEntry {
                used_at: idx.used_at.max(idx.made_at),
                bytes: dir_bytes(&path),
                path,
            }),
            None => {
                let _ = std::fs::remove_dir_all(&path);
            }
        }
    }
    let limits = CacheLimits {
        max_bytes: CACHE_MAX_BYTES,
        max_age_secs: CACHE_MAX_AGE_SECS,
    };
    for path in lru_victims(sets, dir_bytes(keep), now, limits) {
        let _ = std::fs::remove_dir_all(&path);
    }
}

/// One thing kept in a picture cache: a set's folder, a collage file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheEntry {
    pub path: PathBuf,
    /// When it was last made or shown (seconds since the epoch).
    pub used_at: i64,
    pub bytes: u64,
}

/// The limits of a picture cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheLimits {
    pub max_bytes: u64,
    pub max_age_secs: i64,
}

/// What goes out of a picture cache, one rule for every such cache (the
/// archive pictures, the collages of the card gallery): everything unused
/// for `max_age_secs`, then the least recently used until the whole, with
/// `kept_bytes` that are never removed, is under `max_bytes`.
pub fn lru_victims(
    mut entries: Vec<CacheEntry>,
    kept_bytes: u64,
    now: i64,
    limits: CacheLimits,
) -> Vec<PathBuf> {
    let mut out = Vec::new();
    entries.retain(|e| {
        let old = now - e.used_at >= limits.max_age_secs;
        if old {
            out.push(e.path.clone());
        }
        !old
    });
    let mut total: u64 = entries.iter().map(|e| e.bytes).sum::<u64>() + kept_bytes;
    entries.sort_by_key(|e| e.used_at);
    for e in entries {
        if total <= limits.max_bytes {
            break;
        }
        total = total.saturating_sub(e.bytes);
        out.push(e.path);
    }
    out
}

// ── Reading a tar stream ──────────────────────────────────────────────────

/// What to do with an entry of the archive.
pub trait EntryHandler {
    /// A regular file `path` of `size` bytes: `Some(writer)` — its contents go
    /// there; `None` — skip it.
    fn open(&mut self, path: &str, size: u64) -> Option<Box<dyn Write>>;
    /// Everything wanted is taken: the rest of the archive need not be read.
    fn done(&self) -> bool {
        false
    }
}

enum TarState {
    Header,
    /// A regular file's body (`out` — where it goes, `None` — skipped).
    Body {
        left: u64,
        pad: u64,
        out: Option<Box<dyn Write>>,
    },
    /// A GNU long name (`L`) or a pax header (`x`): read whole.
    Meta {
        kind: u8,
        left: u64,
        pad: u64,
        data: Vec<u8>,
    },
    Pad(u64),
    End,
}

/// A tar reader fed by `write`: the decompressor writes into it, the
/// entries go to the [`EntryHandler`].
pub struct TarSink<H: EntryHandler> {
    pub handler: H,
    header: Vec<u8>,
    state: TarState,
    long_name: Option<String>,
    pax_path: Option<String>,
    /// All bytes written so far (the unpacked size).
    pub total: u64,
}

/// The error that ends reading once everything wanted is taken.
const STOP_EARLY: &str = "rexon: all wanted entries taken";

fn is_stop(e: &io::Error) -> bool {
    e.to_string().contains(STOP_EARLY)
}

fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).into_owned()
}

/// A tar number field: octal text or (GNU) base-256 with the high bit set.
fn tar_number(b: &[u8]) -> Option<u64> {
    if b.first().is_some_and(|c| c & 0x80 != 0) {
        let mut v: u64 = u64::from(b[0] & 0x7f);
        for &c in &b[1..] {
            v = v.checked_mul(256)?.checked_add(u64::from(c))?;
        }
        return Some(v);
    }
    let s = cstr(b);
    let s = s.trim_matches(|c: char| c == ' ' || c == '\0');
    if s.is_empty() {
        return Some(0);
    }
    u64::from_str_radix(s, 8).ok()
}

/// The `path` record of a pax header (`"<len> path=<value>\n"` records).
fn pax_path(data: &[u8]) -> Option<String> {
    let mut rest = data;
    while !rest.is_empty() {
        let space = rest.iter().position(|&c| c == b' ')?;
        let len: usize = std::str::from_utf8(&rest[..space]).ok()?.parse().ok()?;
        if len == 0 || len > rest.len() {
            return None;
        }
        let record = &rest[space + 1..len];
        let record = record.strip_suffix(b"\n").unwrap_or(record);
        if let Some(v) = record.strip_prefix(b"path=") {
            return Some(String::from_utf8_lossy(v).into_owned());
        }
        rest = &rest[len..];
    }
    None
}

fn padding(size: u64) -> u64 {
    (512 - size % 512) % 512
}

impl<H: EntryHandler> TarSink<H> {
    pub fn new(handler: H) -> Self {
        TarSink {
            handler,
            header: Vec::with_capacity(512),
            state: TarState::Header,
            long_name: None,
            pax_path: None,
            total: 0,
        }
    }

    /// Whether the end-of-archive mark was seen.
    pub fn finished(&self) -> bool {
        matches!(self.state, TarState::End)
    }

    fn on_header(&mut self) -> io::Result<()> {
        let h = std::mem::take(&mut self.header);
        if h.iter().all(|&b| b == 0) {
            self.state = TarState::End;
            return Ok(());
        }
        let size = tar_number(&h[124..136])
            .ok_or_else(|| io::Error::other("a broken tar header (size)"))?;
        let kind = h[156];
        let mut name = cstr(&h[0..100]);
        if &h[257..262] == b"ustar" {
            let prefix = cstr(&h[345..500]);
            if !prefix.is_empty() {
                name = format!("{prefix}/{name}");
            }
        }
        let pad = padding(size);
        self.state = match kind {
            b'L' | b'x' => TarState::Meta {
                kind,
                left: size,
                pad,
                data: Vec::new(),
            },
            b'0' | 0 | b'7' => {
                let name = self
                    .pax_path
                    .take()
                    .or_else(|| self.long_name.take())
                    .unwrap_or(name);
                let out = self.handler.open(&name, size);
                TarState::Body {
                    left: size,
                    pad,
                    out,
                }
            }
            _ => {
                self.long_name = None;
                self.pax_path = None;
                TarState::Pad(size + pad)
            }
        };
        if let TarState::Body { left: 0, pad, .. } = self.state {
            self.state = TarState::Pad(pad);
        }
        Ok(())
    }
}

impl<H: EntryHandler> Write for TarSink<H> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.total += buf.len() as u64;
        if self.total > MAX_UNPACKED_BYTES {
            return Err(io::Error::other("the unpacked archive is too large"));
        }
        let mut data = buf;
        while !data.is_empty() {
            match &mut self.state {
                TarState::End => return Ok(buf.len()),
                TarState::Header => {
                    let take = (512 - self.header.len()).min(data.len());
                    self.header.extend_from_slice(&data[..take]);
                    data = &data[take..];
                    if self.header.len() == 512 {
                        self.on_header()?;
                    }
                }
                TarState::Pad(left) => {
                    let take = (*left).min(data.len() as u64) as usize;
                    *left -= take as u64;
                    data = &data[take..];
                    if *left == 0 {
                        self.state = TarState::Header;
                        if self.handler.done() {
                            return Err(io::Error::other(STOP_EARLY));
                        }
                    }
                }
                TarState::Body { left, pad, out } => {
                    let take = (*left).min(data.len() as u64) as usize;
                    if let Some(w) = out.as_mut() {
                        w.write_all(&data[..take])?;
                    }
                    *left -= take as u64;
                    data = &data[take..];
                    if *left == 0 {
                        if let Some(mut w) = out.take() {
                            w.flush()?;
                        }
                        let pad = *pad;
                        self.state = TarState::Pad(pad);
                        if pad == 0 {
                            self.state = TarState::Header;
                            if self.handler.done() {
                                return Err(io::Error::other(STOP_EARLY));
                            }
                        }
                    }
                }
                TarState::Meta {
                    kind,
                    left,
                    pad,
                    data: meta,
                } => {
                    let take = (*left).min(data.len() as u64) as usize;
                    if meta.len() < 64 * 1024 {
                        meta.extend_from_slice(&data[..take]);
                    }
                    *left -= take as u64;
                    data = &data[take..];
                    if *left == 0 {
                        let (kind, pad, meta) = (*kind, *pad, std::mem::take(meta));
                        if kind == b'L' {
                            self.long_name = Some(cstr(&meta));
                        } else if let Some(p) = pax_path(&meta) {
                            self.pax_path = Some(p);
                        }
                        self.state = if pad == 0 {
                            TarState::Header
                        } else {
                            TarState::Pad(pad)
                        };
                    }
                }
            }
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Feed an archive file through a [`TarSink`] (gzip and xz decompressed on
/// the way). Stopping early because everything wanted is taken is success.
fn feed_tar<H: EntryHandler>(
    path: &Path,
    kind: ArchiveKind,
    sink: &mut TarSink<H>,
) -> io::Result<()> {
    let file = std::fs::File::open(path)?;
    let result = match kind {
        ArchiveKind::TarGz => {
            let mut dec = flate2::read::MultiGzDecoder::new(io::BufReader::new(file));
            io::copy(&mut dec, sink).map(|_| ())
        }
        ArchiveKind::TarXz => {
            let mut input = io::BufReader::new(file);
            lzma_rs::xz_decompress(&mut input, sink).map_err(|e| match e {
                lzma_rs::error::Error::IoError(io) => io,
                other => io::Error::other(format!("{other:?}")),
            })
        }
        ArchiveKind::Tar => {
            let mut input = io::BufReader::new(file);
            io::copy(&mut input, sink).map(|_| ())
        }
        ArchiveKind::Zip => return Err(io::Error::other("not a tar archive")),
    };
    match result {
        Err(e) if is_stop(&e) => Ok(()),
        other => other,
    }
}

/// Collects the regular files of an archive (path and size).
#[derive(Default)]
struct Lister {
    files: Vec<RepoFile>,
}

impl EntryHandler for Lister {
    fn open(&mut self, path: &str, size: u64) -> Option<Box<dyn Write>> {
        self.files.push(RepoFile {
            path: path.to_string(),
            size: Some(size),
        });
        None
    }
}

/// Writes the chosen files under their new names.
struct Extractor {
    dir: PathBuf,
    /// archive path → file name in `dir`.
    wanted: Vec<(String, String)>,
    taken: usize,
}

impl EntryHandler for Extractor {
    fn open(&mut self, path: &str, _: u64) -> Option<Box<dyn Write>> {
        let (_, name) = self.wanted.iter().find(|(p, _)| p == path)?;
        let file = std::fs::File::create(self.dir.join(name)).ok()?;
        self.taken += 1;
        Some(Box::new(io::BufWriter::new(file)))
    }
    fn done(&self) -> bool {
        self.taken >= self.wanted.len()
    }
}

/// The files of an archive on disk (regular files, with their sizes).
pub fn list_archive(path: &Path, kind: ArchiveKind) -> io::Result<Vec<RepoFile>> {
    if kind == ArchiveKind::Zip {
        let mut zip = zip::ZipArchive::new(std::fs::File::open(path)?).map_err(io::Error::other)?;
        let mut files = Vec::new();
        for i in 0..zip.len() {
            let f = zip.by_index_raw(i).map_err(io::Error::other)?;
            if f.is_file() {
                files.push(RepoFile {
                    path: f.name().to_string(),
                    size: Some(f.size()),
                });
            }
        }
        return Ok(files);
    }
    let mut sink = TarSink::new(Lister::default());
    feed_tar(path, kind, &mut sink)?;
    Ok(sink.handler.files)
}

/// The name a picture gets in the set's folder: its place and extension.
fn picture_name(i: usize, archive_path: &str) -> String {
    let ext = archive_path
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .filter(|e| e.len() <= 4 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_else(|| "img".to_string());
    format!("{:02}.{ext}", i + 1)
}

/// Take the wallpapers out of an archive on disk into `dir`: at most `max`,
/// chosen by the repository rules, the tile's picture first. Returns the
/// archive paths and the file names, in order.
pub fn extract_pictures(
    archive: &Path,
    kind: ArchiveKind,
    dir: &Path,
    max: usize,
) -> io::Result<Vec<(String, String)>> {
    let files = list_archive(archive, kind)?;
    let chosen = pick_wallpapers(&files, max);
    let wanted: Vec<(String, String)> = chosen
        .iter()
        .enumerate()
        .map(|(i, f)| (f.path.clone(), picture_name(i, &f.path)))
        .collect();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    if kind == ArchiveKind::Zip {
        let mut zip =
            zip::ZipArchive::new(std::fs::File::open(archive)?).map_err(io::Error::other)?;
        for (path, name) in &wanted {
            let mut entry = zip.by_name(path).map_err(io::Error::other)?;
            let mut out = io::BufWriter::new(std::fs::File::create(dir.join(name))?);
            io::copy(&mut (&mut entry).take(MAX_UNPACKED_BYTES), &mut out)?;
            out.flush()?;
        }
    } else {
        let mut sink = TarSink::new(Extractor {
            dir: dir.to_path_buf(),
            wanted: wanted.clone(),
            taken: 0,
        });
        feed_tar(archive, kind, &mut sink)?;
    }
    // A picture that did not come out whole (a cut archive) is dropped.
    Ok(wanted
        .into_iter()
        .filter(|(_, name)| {
            std::fs::read(dir.join(name))
                .ok()
                .and_then(|b| crate::aur::picture_dimensions(&b[..b.len().min(64 * 1024)]))
                .is_some()
        })
        .collect())
}

// ── Download and the whole step ───────────────────────────────────────────

/// Why the pictures could not be shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchiveError {
    /// The address is not a readable archive.
    Unsupported,
    /// Larger than [`MAX_ARCHIVE_BYTES`].
    TooLarge { bytes: u64 },
    /// Not enough free space for the archive.
    NoSpace { need: u64, free: u64 },
    /// The download failed.
    Network(String),
    /// The person closed the card or pressed "Cancel".
    Cancelled,
    /// The archive could not be read.
    Broken(String),
    /// The archive has no wallpapers.
    NoPictures,
}

impl ArchiveError {
    /// The words for a person.
    pub fn human(&self) -> String {
        use crate::i18n::{tr, trf};
        use crate::steam_showcase::human_size;
        match self {
            ArchiveError::Unsupported => {
                tr("Rexon can't open this kind of archive, so it can't show the pictures.")
            }
            ArchiveError::TooLarge { bytes } => trf(
                "The archive is too large to download for a preview (%1).",
                &[&human_size(*bytes)],
            ),
            ArchiveError::NoSpace { need, free } => trf(
                // TRANSLATORS: %1 and %2 are sizes ("890 MB", "300 MB").
                "Not enough free disk space: the archive needs %1, %2 is free.",
                &[&human_size(*need), &human_size(*free)],
            ),
            ArchiveError::Network(_) => {
                tr("Couldn't download the archive — check your internet connection and try again.")
            }
            ArchiveError::Cancelled => tr("Download cancelled."),
            ArchiveError::Broken(_) => {
                tr("The archive is damaged or incomplete — the pictures can't be taken out of it.")
            }
            ArchiveError::NoPictures => tr("There are no wallpapers in this archive."),
        }
    }
}

/// Free bytes on the file system of `path` (its nearest existing parent).
pub fn free_bytes(path: &str) -> Option<u64> {
    let mut p = Path::new(path);
    while !p.exists() {
        p = p.parent()?;
    }
    let c = std::ffi::CString::new(p.as_os_str().as_encoded_bytes()).ok()?;
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `statvfs` writes only into the passed structure.
    if unsafe { libc::statvfs(c.as_ptr(), &mut st) } != 0 {
        return None;
    }
    Some(st.f_bavail as u64 * st.f_frsize as u64)
}

/// What the work is doing now (for the progress line).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Downloading: bytes done and total (0 — unknown).
    Download { done: u64, total: u64 },
    /// Taking the pictures out.
    Extract,
}

/// The progress line for a person.
pub fn stage_text(stage: Stage) -> String {
    use crate::i18n::{tr, trf};
    use crate::steam_showcase::human_size;
    match stage {
        Stage::Download { done, total } if total > 0 => trf(
            // TRANSLATORS: %1 and %2 are sizes, %3 a percentage.
            "Downloading the archive: %1 of %2 (%3%)",
            &[
                &human_size(done),
                &human_size(total),
                &(done.saturating_mul(100) / total.max(1)),
            ],
        ),
        Stage::Download { done, .. } => trf("Downloading the archive: %1", &[&human_size(done)]),
        Stage::Extract => tr("Taking the pictures out of the archive…"),
    }
}

/// Download the archive into the set's folder, take the pictures out,
/// delete the archive, write the index. `progress` gets every stage;
/// `cancelled` is asked between chunks. Returns the full picture paths, the
/// tile's first.
pub fn fetch_pictures(
    net: &mut dyn NetIo,
    url: &str,
    dir: &str,
    known_size: Option<u64>,
    now: i64,
    progress: &mut dyn FnMut(Stage),
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<String>, ArchiveError> {
    let kind = archive_kind(url).ok_or(ArchiveError::Unsupported)?;
    if let Some(bytes) = known_size.filter(|b| *b > MAX_ARCHIVE_BYTES) {
        return Err(ArchiveError::TooLarge { bytes });
    }
    let dir_path = Path::new(dir);
    std::fs::create_dir_all(dir_path).map_err(|e| ArchiveError::Broken(e.to_string()))?;
    if let (Some(need), Some(free)) = (known_size, free_bytes(dir)) {
        if need + SPARE_BYTES > free {
            return Err(ArchiveError::NoSpace { need, free });
        }
    }
    let archive = dir_path.join(ARCHIVE_FILE);
    let result = download_and_extract(net, url, kind, &archive, dir_path, progress, cancelled);
    let _ = std::fs::remove_file(&archive);
    let taken = match result {
        Ok(t) => t,
        Err(e) => {
            let _ = std::fs::remove_dir_all(dir_path);
            return Err(e);
        }
    };
    if taken.is_empty() {
        let _ = std::fs::remove_dir_all(dir_path);
        return Err(ArchiveError::NoPictures);
    }
    let idx = SetIndex {
        url: url.to_string(),
        archive_bytes: known_size.unwrap_or(0),
        pictures: taken.iter().map(|(_, n)| n.clone()).collect(),
        sources: taken.iter().map(|(p, _)| p.clone()).collect(),
        made_at: now,
        used_at: now,
    };
    write_index(dir_path, &idx).map_err(|e| ArchiveError::Broken(e.to_string()))?;
    if let Some(root) = dir_path.parent() {
        prune_cache(&root.to_string_lossy(), now, dir);
    }
    Ok(idx
        .pictures
        .iter()
        .map(|n| dir_path.join(n).to_string_lossy().into_owned())
        .collect())
}

fn download_and_extract(
    net: &mut dyn NetIo,
    url: &str,
    kind: ArchiveKind,
    archive: &Path,
    dir: &Path,
    progress: &mut dyn FnMut(Stage),
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<(String, String)>, ArchiveError> {
    let total = net
        .open(url, crate::aur::USER_AGENT, TIMEOUT_SECS)
        .map_err(|e: NetError| ArchiveError::Network(e.to_string()))?;
    let total = u64::try_from(total).unwrap_or(0);
    if total > MAX_ARCHIVE_BYTES {
        net.close();
        return Err(ArchiveError::TooLarge { bytes: total });
    }
    let mut out = match std::fs::File::create(archive) {
        Ok(f) => io::BufWriter::new(f),
        Err(e) => {
            net.close();
            return Err(ArchiveError::Broken(e.to_string()));
        }
    };
    let mut done: u64 = 0;
    progress(Stage::Download { done, total });
    let outcome = loop {
        if cancelled() {
            break Err(ArchiveError::Cancelled);
        }
        let chunk = match net.read(READ_CHUNK) {
            Ok(c) => c,
            Err(e) => break Err(ArchiveError::Network(e.to_string())),
        };
        if chunk.is_empty() {
            break Ok(());
        }
        done += chunk.len() as u64;
        if done > MAX_ARCHIVE_BYTES {
            break Err(ArchiveError::TooLarge { bytes: done });
        }
        if let Err(e) = out.write_all(&chunk) {
            break Err(ArchiveError::Broken(e.to_string()));
        }
        progress(Stage::Download { done, total });
    };
    net.close();
    outcome?;
    if total > 0 && done < total {
        return Err(ArchiveError::Network(format!(
            "the archive was cut off: {done} of {total} bytes"
        )));
    }
    out.flush()
        .map_err(|e| ArchiveError::Broken(e.to_string()))?;
    drop(out);
    progress(Stage::Extract);
    extract_pictures(archive, kind, dir, MAX_GALLERY)
        .map_err(|e| ArchiveError::Broken(e.to_string()))
}

// ── Texts of the card ─────────────────────────────────────────────────────

/// The line above the button: why the pictures are not there by themselves.
pub fn offer_note() -> String {
    crate::i18n::tr(
        "This set's pictures are only inside its source archive. Nothing is downloaded until you ask.",
    )
}

/// The button, with the download size when it is known.
pub fn offer_button(size: Option<u64>) -> String {
    match size.filter(|s| *s > 0) {
        Some(bytes) => crate::i18n::trf(
            // TRANSLATORS: %1 is a download size ("890 MB").
            "🖼 Show pictures (download %1)",
            &[&crate::steam_showcase::human_size(bytes)],
        ),
        None => crate::i18n::tr("🖼 Show pictures"),
    }
}

/// Its tooltip: what exactly will happen.
pub fn offer_tooltip() -> String {
    crate::i18n::trf(
        "Rexon will download the package's source archive, take up to %1 wallpapers out of it into a temporary folder and delete the archive. Nothing is installed.",
        &[&MAX_GALLERY],
    )
}

/// The button that stops the download.
pub fn cancel_button() -> String {
    crate::i18n::tr("Cancel")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_by_address() {
        assert_eq!(
            archive_kind("http://archive.ubuntu.com/x/ubuntu-wallpapers_26.04.2.orig.tar.gz"),
            Some(ArchiveKind::TarGz)
        );
        assert_eq!(
            archive_kind("https://h/a.tar.xz?x=1"),
            Some(ArchiveKind::TarXz)
        );
        assert_eq!(archive_kind("https://h/a.ZIP"), Some(ArchiveKind::Zip));
        assert_eq!(archive_kind("https://h/a.tar.zst"), None);
        assert!(is_archive_url("https://h/a.tar.zst"));
        assert!(!is_archive_url("https://h/a.png"));
    }

    #[test]
    fn tar_numbers() {
        assert_eq!(tar_number(b"00000001750\0"), Some(0o1750));
        assert_eq!(tar_number(b"     12 \0"), Some(0o12));
        let mut big = [0u8; 12];
        big[0] = 0x80;
        big[11] = 5;
        assert_eq!(tar_number(&big), Some(5));
    }

    #[test]
    fn pax_path_record() {
        let data = b"30 mtime=1764400000.123456789\n28 path=a/very/long/name.jpg\n";
        assert_eq!(pax_path(data).as_deref(), Some("a/very/long/name.jpg"));
    }
}
