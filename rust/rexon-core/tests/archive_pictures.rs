//! Pictures of an AUR wallpaper set from its source archive
//! (`archive_pictures`): the archive is built in the test
//! (tar.gz, tar.xz, zip — with GNU and pax long names), the network is a
//! recorded answer, nothing leaves the machine.

use rexon_core::archive_pictures::*;
use rexon_core::aur_trust::parse_srcinfo;
use rexon_core::net::{LogLevel, NetError, NetIo};
use std::io::Write;
use std::path::Path;

const NOW: i64 = 1_765_000_000;

/// A test folder under the temporary directory, removed when the test ends
/// (also when it fails): /tmp is often in RAM, and the cache test alone
/// writes about 200 MB.
struct TempDir(String);

impl std::ops::Deref for TempDir {
    type Target = String;
    fn deref(&self) -> &String {
        &self.0
    }
}

impl std::fmt::Display for TempDir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn temp_dir(tag: &str) -> TempDir {
    let dir = std::env::temp_dir().join(format!("rexon-archive-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    TempDir(dir.to_string_lossy().into_owned())
}

/// A PNG of noise (it does not compress: a real wallpaper's size).
fn noise_png(w: u32, h: u32, seed: u32) -> Vec<u8> {
    let mut x = seed.wrapping_mul(2_654_435_761).max(1);
    let img = image::RgbImage::from_fn(w, h, |_, _| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        image::Rgb([x as u8, (x >> 8) as u8, (x >> 16) as u8])
    });
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

fn octal(v: u64, width: usize) -> Vec<u8> {
    let s = format!("{:0w$o}\0", v, w = width - 1);
    s.into_bytes()
}

fn header(name: &str, size: u64, kind: u8) -> [u8; 512] {
    let mut h = [0u8; 512];
    let n = name.as_bytes();
    h[..n.len().min(100)].copy_from_slice(&n[..n.len().min(100)]);
    h[100..108].copy_from_slice(&octal(0o644, 8));
    h[108..116].copy_from_slice(&octal(0, 8));
    h[116..124].copy_from_slice(&octal(0, 8));
    h[124..136].copy_from_slice(&octal(size, 12));
    h[136..148].copy_from_slice(&octal(0, 12));
    h[156] = kind;
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    h[148..156].copy_from_slice(b"        ");
    let sum: u32 = h.iter().map(|&b| u32::from(b)).sum();
    h[148..156].copy_from_slice(&octal(u64::from(sum), 8));
    h
}

fn put(out: &mut Vec<u8>, name: &str, kind: u8, data: &[u8]) {
    out.extend_from_slice(&header(name, data.len() as u64, kind));
    out.extend_from_slice(data);
    out.resize(out.len().div_ceil(512) * 512, 0);
}

/// A tar of a wallpaper set like ubuntu-wallpapers: pictures at the top,
/// README material, an icon, a GNU long name and a pax long name.
fn set_tar() -> Vec<u8> {
    let mut t = Vec::new();
    put(&mut t, "set-1.0/", b'5', b"");
    put(&mut t, "set-1.0/README", b'0', b"wallpapers");
    for i in 0..5 {
        put(
            &mut t,
            &format!("set-1.0/Wall_{i}.png"),
            b'0',
            &noise_png(200, 120, i + 1),
        );
    }
    put(
        &mut t,
        "set-1.0/icons/logo.png",
        b'0',
        &noise_png(200, 120, 99),
    );
    put(
        &mut t,
        "set-1.0/screenshot.png",
        b'0',
        &noise_png(200, 120, 98),
    );
    let long = format!("set-1.0/{}/Long_gnu.png", "deep".repeat(30));
    put(
        &mut t,
        "././@LongLink",
        b'L',
        format!("{long}\0").as_bytes(),
    );
    put(&mut t, &long[..100], b'0', &noise_png(200, 120, 7));
    let pax_name = format!("set-1.0/{}/Long_pax.png", "far".repeat(40));
    let rec = format!("path={pax_name}\n");
    let mut len = rec.len() + 2;
    loop {
        let l = format!("{len} {rec}").len();
        if l == len {
            break;
        }
        len = l;
    }
    put(&mut t, "PaxHeader", b'x', format!("{len} {rec}").as_bytes());
    put(
        &mut t,
        "set-1.0/truncated-name",
        b'0',
        &noise_png(200, 120, 8),
    );
    t.extend_from_slice(&[0u8; 1024]);
    t
}

fn gz(data: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    e.write_all(data).unwrap();
    e.finish().unwrap()
}

fn xz(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    lzma_rs::xz_compress(&mut std::io::Cursor::new(data), &mut out).unwrap();
    out
}

fn zip_of(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in files {
        w.start_file(*name, opts).unwrap();
        w.write_all(data).unwrap();
    }
    w.finish().unwrap().into_inner()
}

/// The archive server: `open`/`read` give the body, `read` counts the chunks.
struct Server {
    body: Vec<u8>,
    pos: usize,
    length: i64,
    opened: usize,
}

impl Server {
    fn new(body: Vec<u8>) -> Self {
        let length = body.len() as i64;
        Server {
            body,
            pos: 0,
            length,
            opened: 0,
        }
    }
}

impl NetIo for Server {
    fn get(&mut self, _: &str, _: &str, _: u64) -> Result<Vec<u8>, NetError> {
        Ok(self.body.clone())
    }
    fn open(&mut self, _: &str, _: &str, _: u64) -> Result<i64, NetError> {
        self.opened += 1;
        self.pos = 0;
        Ok(self.length)
    }
    fn read(&mut self, n: usize) -> Result<Vec<u8>, NetError> {
        let end = (self.pos + n.min(64 * 1024)).min(self.body.len());
        let chunk = self.body[self.pos..end].to_vec();
        self.pos = end;
        Ok(chunk)
    }
    fn close(&mut self) {}
    fn makedirs(&mut self, _: &str) {}
    fn create(&mut self, _: &str) -> Result<(), NetError> {
        Ok(())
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
    fn log(&mut self, _: LogLevel, _: &str) {}
    fn sleep(&mut self, _: u64) {}
    fn content_type(&mut self) -> String {
        String::new()
    }
}

fn fetch(server: &mut Server, url: &str, dir: &str) -> Result<Vec<String>, ArchiveError> {
    let mut stages = Vec::new();
    let size = server.body.len() as u64;
    let got = fetch_pictures(
        server,
        url,
        dir,
        Some(size),
        NOW,
        &mut |s| stages.push(s),
        &|| false,
    );
    if got.is_ok() {
        assert!(matches!(
            stages.first(),
            Some(Stage::Download { done: 0, .. })
        ));
        assert_eq!(stages.last(), Some(&Stage::Extract));
    }
    got
}

fn names(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .map(|p| p.rsplit('/').next().unwrap().to_string())
        .collect()
}

#[test]
fn ubuntu_wallpapers_srcinfo_names_its_archive() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/repo_pictures/ubuntu-wallpapers.SRCINFO"
    ))
    .unwrap();
    let src = parse_srcinfo(&text).unwrap();
    let url = archive_of_srcinfo(&src).unwrap();
    assert!(
        url.ends_with("ubuntu-wallpapers_26.04.2.orig.tar.gz"),
        "{url}"
    );
    assert_eq!(archive_kind(&url), Some(ArchiveKind::TarGz));
}

#[test]
fn tar_gz_set_gives_its_wallpapers_and_leaves_no_archive() {
    let root = temp_dir("gz");
    let dir = set_dir(
        &root,
        "set-wallpapers",
        "https://example.org/set-1.0.tar.gz",
    );
    let mut server = Server::new(gz(&set_tar()));
    let got = fetch(&mut server, "https://example.org/set-1.0.tar.gz", &dir).unwrap();
    // Six at most; no README, icon or screenshot.
    assert_eq!(got.len(), rexon_core::repo_pictures::MAX_GALLERY);
    assert!(got.iter().all(|p| Path::new(p).is_file()));
    assert_eq!(names(&got)[0], "01.png");
    let idx: SetIndex =
        serde_json::from_str(&std::fs::read_to_string(format!("{dir}/index.json")).unwrap())
            .unwrap();
    assert!(idx
        .sources
        .iter()
        .all(|s| !s.contains("icons/") && !s.contains("screenshot")));
    assert!(
        idx.sources.iter().any(|s| s.ends_with("Long_gnu.png")),
        "GNU long name: {:?}",
        idx.sources
    );
    assert!(
        idx.sources.iter().any(|s| s.ends_with("Long_pax.png")) || idx.sources.len() == 6,
        "{:?}",
        idx.sources
    );
    // The archive itself is gone; the next opening needs no network.
    assert!(!Path::new(&format!("{dir}/archive.part")).exists());
    assert_eq!(cached_pictures(&dir, NOW + 60), Some(got));
    assert_eq!(server.opened, 1);
}

#[test]
fn pax_long_name_is_read() {
    let root = temp_dir("pax");
    let dir = format!("{root}/x");
    let mut t = Vec::new();
    let pax_name = format!("set/{}/wallpaper.png", "far".repeat(40));
    let rec = format!("path={pax_name}\n");
    let len = format!("{} {rec}", rec.len() + 4).len();
    put(&mut t, "PaxHeader", b'x', format!("{len} {rec}").as_bytes());
    put(&mut t, "set/cut-off-name", b'0', &noise_png(200, 120, 3));
    t.extend_from_slice(&[0u8; 1024]);
    let mut server = Server::new(t);
    fetch(&mut server, "https://example.org/set.tar", &dir).unwrap();
    let idx: SetIndex =
        serde_json::from_str(&std::fs::read_to_string(format!("{dir}/index.json")).unwrap())
            .unwrap();
    assert_eq!(idx.sources, vec![pax_name]);
}

#[test]
fn tar_xz_and_zip_sets() {
    let root = temp_dir("xz");
    let dir = format!("{root}/xz");
    let mut server = Server::new(xz(&set_tar()));
    let got = fetch(&mut server, "https://example.org/set-1.0.tar.xz", &dir).unwrap();
    assert_eq!(got.len(), rexon_core::repo_pictures::MAX_GALLERY);

    let dir = format!("{root}/zip");
    let zip = zip_of(&[
        ("set/backgrounds/a.png", noise_png(200, 120, 1)),
        ("set/backgrounds/b.png", noise_png(200, 120, 2)),
        ("set/preview.png", noise_png(200, 120, 3)),
    ]);
    let mut server = Server::new(zip);
    let got = fetch(&mut server, "https://example.org/set.zip", &dir).unwrap();
    assert_eq!(names(&got).len(), 2);
}

#[test]
fn refusals_in_plain_words() {
    let root = temp_dir("refusals");
    // No wallpapers inside: the folder is not left behind.
    let mut t = Vec::new();
    put(&mut t, "set/README", b'0', b"nothing");
    t.extend_from_slice(&[0u8; 1024]);
    let dir = format!("{root}/empty");
    let mut server = Server::new(gz(&t));
    assert_eq!(
        fetch(&mut server, "https://e.org/a.tar.gz", &dir),
        Err(ArchiveError::NoPictures)
    );
    assert!(!Path::new(&dir).exists());
    // A broken archive.
    let mut server = Server::new(b"this is not gzip".to_vec());
    assert!(matches!(
        fetch(&mut server, "https://e.org/b.tar.gz", &format!("{root}/b")),
        Err(ArchiveError::Broken(_))
    ));
    // A format the core cannot read, a known size over the ceiling.
    let mut server = Server::new(Vec::new());
    assert_eq!(
        fetch(&mut server, "https://e.org/c.tar.zst", &format!("{root}/c")),
        Err(ArchiveError::Unsupported)
    );
    let too = fetch_pictures(
        &mut server,
        "https://e.org/d.tar.gz",
        &format!("{root}/d"),
        Some(MAX_ARCHIVE_BYTES + 1),
        NOW,
        &mut |_| {},
        &|| false,
    );
    assert!(matches!(too, Err(ArchiveError::TooLarge { .. })));
    assert_eq!(server.opened, 0, "nothing downloaded");
    // Cancelled at once: nothing is left on disk.
    let mut server = Server::new(gz(&set_tar()));
    let dir = format!("{root}/cancel");
    let got = fetch_pictures(
        &mut server,
        "https://e.org/e.tar.gz",
        &dir,
        None,
        NOW,
        &mut |_| {},
        &|| true,
    );
    assert_eq!(got, Err(ArchiveError::Cancelled));
    assert!(!Path::new(&dir).exists());
    for e in [
        ArchiveError::Unsupported,
        ArchiveError::NoPictures,
        ArchiveError::Cancelled,
        ArchiveError::Network("x".into()),
        ArchiveError::TooLarge { bytes: 5 },
    ] {
        assert!(!e.human().is_empty());
    }
}

/// The cache stays within its size and age: the least recently used set
/// goes first, a forgotten one after CACHE_MAX_AGE_SECS, a broken folder at
/// once; the folder just made is kept.
#[test]
fn the_cache_is_limited_and_cleaned() {
    let root = temp_dir("prune");
    let make = |name: &str, used: i64, bytes: usize| {
        let dir = format!("{root}/{name}");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(format!("{dir}/01.png"), vec![0u8; bytes]).unwrap();
        let idx = SetIndex {
            pictures: vec!["01.png".into()],
            made_at: used,
            used_at: used,
            ..SetIndex::default()
        };
        std::fs::write(
            format!("{dir}/index.json"),
            serde_json::to_string(&idx).unwrap(),
        )
        .unwrap();
        dir
    };
    // Four sets of a third each overflow the limit; three (with their small
    // index files) fit only when a little under a third.
    let third = (CACHE_MAX_BYTES / 3) as usize - 4096;
    let old = make("old", NOW - CACHE_MAX_AGE_SECS - 1, 10);
    let a = make("a", NOW - 300, third);
    let b = make("b", NOW - 200, third);
    let c = make("c", NOW - 100, third);
    let broken = format!("{root}/broken");
    std::fs::create_dir_all(&broken).unwrap();
    let fresh = make("fresh", NOW, third);
    prune_cache(&root, NOW, &fresh);
    assert!(!Path::new(&old).exists(), "forgotten");
    assert!(!Path::new(&broken).exists(), "no index");
    assert!(!Path::new(&a).exists(), "least recently used");
    assert!(Path::new(&b).exists() && Path::new(&c).exists());
    assert!(Path::new(&fresh).exists());
}

/// The one rule of the picture caches: forgotten first, then the least
/// recently used until the whole (with what is always kept) fits.
#[test]
fn lru_rule_forgotten_then_least_recently_used() {
    use std::path::PathBuf;
    let e = |name: &str, used_at: i64, bytes: u64| CacheEntry {
        path: PathBuf::from(name),
        used_at,
        bytes,
    };
    let limits = CacheLimits {
        max_bytes: 100,
        max_age_secs: 1000,
    };
    let out = lru_victims(
        vec![
            e("new", NOW - 10, 40),
            e("forgotten", NOW - 1000, 1),
            e("oldest", NOW - 30, 40),
            e("middle", NOW - 20, 40),
        ],
        30,
        NOW,
        limits,
    );
    // 120 + 30 kept: "oldest" goes (110), then "middle" (70).
    assert_eq!(
        out,
        vec![
            PathBuf::from("forgotten"),
            PathBuf::from("oldest"),
            PathBuf::from("middle")
        ]
    );
    assert!(lru_victims(vec![e("a", NOW, 50)], 0, NOW, limits).is_empty());
}

#[test]
fn the_button_names_the_size() {
    let with = offer_button(Some(890_373_103));
    assert!(with.contains("890"), "{with}");
    assert!(!offer_button(None).is_empty());
    assert!(offer_tooltip().contains('6'));
}
