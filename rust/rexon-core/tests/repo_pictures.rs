//! Real pictures of AUR wallpaper sets from their source repositories
//! (`repo_pictures`): where the repository is, which files are wallpapers,
//! the cache and the GitHub budget.
//!
//! The answers in `tests/data/repo_pictures/` are real: the `.SRCINFO` of
//! the packages from aur.archlinux.org and the tree answers of the GitHub,
//! GitLab and Codeberg APIs, taken 29.11.2026 (the long trees of
//! elementary and nordic-wallpapers trimmed to a part).

use rexon_core::aur::{detail_picture_sources, AurPackage, README_PREVIEW_SCHEME};
use rexon_core::aur_trust::{parse_srcinfo, srcinfo_url};
use rexon_core::net::{LogLevel, NetError, NetIo};
use rexon_core::repo_pictures::*;
use serde_json::Value;
use std::collections::HashMap;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/repo_pictures");

fn data(name: &str) -> String {
    std::fs::read_to_string(format!("{DATA}/{name}")).unwrap()
}

fn json(name: &str) -> Value {
    serde_json::from_str(&data(name)).unwrap()
}

fn srcinfo_repo(base: &str) -> Option<String> {
    let src = parse_srcinfo(&data(&format!("{base}.SRCINFO"))).unwrap();
    repo_of_srcinfo(&src).map(|r| r.spec())
}

// ── Where the repository is ───────────────────────────────────────────────

#[test]
fn repository_from_the_project_address() {
    let spec = |u: &str| repo_of_url(u).map(|r| r.spec());
    assert_eq!(
        spec("https://github.com/pop-os/system76-wallpapers").as_deref(),
        Some("github.com/pop-os/system76-wallpapers")
    );
    assert_eq!(
        spec("https://github.com/elementary/wallpapers.git").as_deref(),
        Some("github.com/elementary/wallpapers")
    );
    assert_eq!(
        spec("https://www.github.com/a/b/tree/develop").as_deref(),
        Some("github.com/a/b@develop")
    );
    assert_eq!(
        spec("https://gitlab.com/cscs/matchama-kde").as_deref(),
        Some("gitlab.com/cscs/matchama-kde")
    );
    assert_eq!(
        spec("https://invent.kde.org/plasma/breeze/-/archive/v6.2.0/breeze-v6.2.0.tar.gz")
            .as_deref(),
        Some("invent.kde.org/plasma/breeze@v6.2.0")
    );
    assert_eq!(
        spec("https://codeberg.org/Codeberg/Design").as_deref(),
        Some("codeberg.org/Codeberg/Design")
    );
    assert_eq!(
        spec("https://codeberg.org/o/r/archive/v2.tar.gz").as_deref(),
        Some("codeberg.org/o/r@v2")
    );
    assert_eq!(
        spec("https://raw.githubusercontent.com/o/r/main/a.png").as_deref(),
        Some("github.com/o/r@main")
    );
    assert_eq!(
        spec("https://codeload.github.com/o/r/tar.gz/v1").as_deref(),
        Some("github.com/o/r@v1")
    );
    // Not a repository: an organisation page, a project site, an unsupported hosting.
    assert_eq!(spec("https://github.com/pop-os"), None);
    assert_eq!(spec("https://launchpad.net/ubuntu-wallpapers"), None);
    assert_eq!(
        spec("https://git.sr.ht/~u/walls"),
        None,
        "sourcehut needs a token"
    );
    assert_eq!(spec("https://gitee.com/a/b"), None);
    assert_eq!(spec("http://www.antergos.com"), None);
}

/// The packages of the owner's list (29.11.2026): the repository from the
/// real `.SRCINFO` — tags, branches and commits as the package is built.
#[test]
fn repository_from_the_srcinfo_sources() {
    let cases: &[(&str, Option<&str>)] = &[
        // archive of a tag on GitHub
        (
            "antergos-wallpapers",
            Some("github.com/Antergos/wallpapers@0.7"),
        ),
        (
            "arch-linux-2d-wallpapers",
            Some("github.com/MMcQueenGNU/arch-linux-2d-wallpapers@v1.0.1"),
        ),
        // a release file: the release tag
        (
            "liri-wallpapers",
            Some("github.com/lirios/wallpapers@v0.9.0"),
        ),
        // git sources: the branch of the fragment
        (
            "liri-wallpapers-git",
            Some("github.com/lirios/wallpapers@develop"),
        ),
        (
            "elementary-wallpapers-git",
            Some("github.com/elementary/wallpapers"),
        ),
        (
            "shimmer-wallpapers",
            Some("github.com/shimmerproject/Wallpapers"),
        ),
        (
            "nordic-wallpapers",
            Some("github.com/linuxdotexe/nordic-wallpapers"),
        ),
        // GitLab at a commit (a split package: plasma6-themes-matchama-wallpapers)
        (
            "matchama-kde",
            Some("gitlab.com/cscs/matchama-kde@8525e052971c807d3f6797d7baf38f51c81d4b81"),
        ),
        // a Launchpad archive, but the project address is the GitHub repository
        (
            "system76-wallpapers",
            Some("github.com/pop-os/system76-wallpapers"),
        ),
        // an archive from archive.ubuntu.com, the project on Launchpad: no repository
        ("ubuntu-wallpapers", None),
        // a meta package over other packages: nothing of its own
        ("fedora-wallpapers", None),
        // a Pling download link: no repository (the store product is in URL)
        ("wallpaper-lightning", None),
    ];
    for (base, want) in cases {
        assert_eq!(srcinfo_repo(base).as_deref(), *want, "{base}");
    }
}

#[test]
fn store_products_and_markers() {
    assert_eq!(
        ocs_product_id("https://www.pling.com/s/Wallpapers/p/1054951/").as_deref(),
        Some("1054951")
    );
    assert_eq!(
        ocs_product_id("https://store.kde.org/p/1294174").as_deref(),
        Some("1294174")
    );
    assert_eq!(
        ocs_product_id("https://www.kde-look.org/content/show.php?content=12345").as_deref(),
        Some("12345")
    );
    assert_eq!(ocs_product_id("https://github.com/p/1"), None);

    let walls = |name: &str, url: &str| AurPackage {
        name: name.into(),
        upstream_url: url.into(),
        category: "wallpapers".into(),
        ..Default::default()
    };
    // The project address is a repository: no request to the AUR site.
    let s76 = walls(
        "system76-wallpapers",
        "https://github.com/pop-os/system76-wallpapers",
    );
    assert_eq!(
        s76.preview_url(),
        "repo-pictures:github.com/pop-os/system76-wallpapers"
    );
    assert_eq!(
        detail_picture_sources(&s76, &s76.upstream_url),
        vec![s76.preview_url()],
        "the tile and the card take the same set"
    );
    // The project address is a site: the sources of `.SRCINFO` (of the package base).
    let mut matchama = walls(
        "plasma6-themes-matchama-wallpapers",
        "https://gitlab.com/cscs/matchama-kde",
    );
    assert_eq!(
        matchama.preview_url(),
        "repo-pictures:gitlab.com/cscs/matchama-kde"
    );
    matchama.upstream_url = "https://liri.io".into();
    matchama.package_base = "matchama-kde".into();
    assert_eq!(matchama.preview_url(), "aur-source:pictures:matchama-kde");
    // A store product: its screenshots.
    let lightning = walls(
        "wallpaper-lightning",
        "https://www.pling.com/s/Wallpapers/p/1054951/",
    );
    assert_eq!(lightning.preview_url(), "ocs-item:1054951");

    // Another section keeps the README of a GitHub project, but a store product
    // shows its screenshots everywhere (rule #12) …
    let theme = AurPackage {
        name: "x-gtk-theme".into(),
        upstream_url: "https://github.com/a/b".into(),
        category: "gtk".into(),
        ..Default::default()
    };
    assert_eq!(theme.preview_url(), format!("{README_PREVIEW_SCHEME}a/b"));
    let store_theme = AurPackage {
        upstream_url: "https://store.kde.org/p/1294174".into(),
        ..theme.clone()
    };
    assert_eq!(store_theme.preview_url(), "ocs-item:1294174");
    // … and its card looks for the README of the repository named in `.SRCINFO`
    // when the project address is a site.
    let site_theme = AurPackage {
        upstream_url: "https://example.org".into(),
        ..theme
    };
    assert_eq!(
        detail_picture_sources(&site_theme, &site_theme.upstream_url),
        vec!["aur-source:readme:x-gtk-theme".to_string()]
    );
    assert_eq!(
        parse_aur_source_marker("aur-source:readme:x-gtk-theme"),
        Some((SourceWant::Readme, "x-gtk-theme"))
    );
}

// ── Which files are wallpapers ────────────────────────────────────────────

fn picked(name: &str) -> Vec<RepoFile> {
    pick_wallpapers(&parse_github_tree(&json(name)), MAX_GALLERY)
}

#[test]
fn system76_wallpapers_without_the_svg_source_art() {
    let got = picked("github_system76-wallpapers.json");
    assert_eq!(got.len(), MAX_GALLERY);
    assert!(got.iter().all(|f| f.path.starts_with("backgrounds/")));
    assert!(got.iter().all(|f| !f.path.ends_with(".svg")));
    let tile = got[0].size.unwrap();
    assert!(
        (TILE_MIN_BYTES..=TILE_LIGHT_BYTES).contains(&tile),
        "a light tile: {tile}"
    );
    // "System76 Logo Blue" in backgrounds/ is a wallpaper, not a logo.
    let all = pick_wallpapers(
        &parse_github_tree(&json("github_system76-wallpapers.json")),
        99,
    );
    assert!(all.iter().any(|f| f.path.contains("Logo_Blue")));
    assert_eq!(
        all.len(),
        14,
        "15 pictures in backgrounds/, one of them SVG"
    );
}

/// nordic-wallpapers: the README shows a "before/after" comparison; the
/// repository has the wallpapers themselves in `wallpapers/`, and the
/// `dynamic-wallpapers/` frames of day/night sets give way to them.
#[test]
fn nordic_shows_its_wallpapers_not_the_readme_comparison() {
    let got = picked("github_nordic-wallpapers.json");
    assert_eq!(got.len(), MAX_GALLERY);
    assert!(
        got.iter().all(|f| f.path.starts_with("wallpapers/")),
        "{got:?}"
    );
}

#[test]
fn elementary_backgrounds_only() {
    let got = picked("github_elementary-wallpapers.json");
    assert!(!got.is_empty());
    assert!(got
        .iter()
        .all(|f| f.path.starts_with("backgrounds/") && f.path.ends_with(".jpg")));
    // Over the 12 MB loader margin: "A Trail of Footprints In The Sand" (13 MB).
    assert!(got.iter().all(|f| !f.path.contains("Footprints")));
}

/// Wallpapers in the repository root (Antergos), in one folder per family
/// (Shimmer: the folders take turns), in a plain folder (arch-linux-2d).
#[test]
fn roots_and_family_folders() {
    let antergos = picked("github_antergos-wallpapers_0.7.json");
    assert_eq!(antergos.len(), MAX_GALLERY);
    assert!(antergos.iter().all(|f| !f.path.contains('/')));

    let shimmer = picked("github_shimmer-wallpapers.json");
    let dirs: Vec<&str> = shimmer
        .iter()
        .map(|f| f.path.split('/').next().unwrap())
        .collect();
    assert_eq!(shimmer.len(), 5, "{shimmer:?}");
    for d in ["Albatross", "Bluebird", "Greybird"] {
        assert!(dirs.contains(&d), "{d} missing: {shimmer:?}");
    }
    assert!(shimmer.iter().all(|f| f.path.ends_with(".png")));

    let arch = picked("github_arch-linux-2d-wallpapers.json");
    assert_eq!(arch.len(), MAX_GALLERY);
    let liri = picked("github_lirios-wallpapers.json");
    assert_eq!(liri.len(), 4);
}

/// A KDE wallpaper package: one size per wallpaper, never its screenshot.
#[test]
fn gitlab_kde_wallpaper_packages() {
    let (files, dirs) = parse_gitlab_tree(&json("gitlab_matchama-kde_wallpapers.json"));
    assert!(dirs.iter().any(|d| d == "wallpapers/Matchama"));
    let got = pick_wallpapers(&files, MAX_GALLERY);
    let paths: Vec<&str> = got.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(
        paths,
        vec![
            "wallpapers/Matchama-Dark/contents/images/1920x1080.jpg",
            "wallpapers/Matchama/contents/images/3840x2160.png",
        ]
    );
}

/// Codeberg (Gitea API): a design repository has only logos and icons —
/// nothing is passed off as a wallpaper.
#[test]
fn logos_are_not_wallpapers() {
    let files = parse_github_tree(&json("codeberg_design.json"));
    assert!(files.len() > 10);
    assert!(pick_wallpapers(&files, MAX_GALLERY).is_empty());
}

#[test]
fn raw_addresses_of_each_hosting() {
    let gh = Repo::from_spec("github.com/elementary/wallpapers").unwrap();
    assert_eq!(
        gh.raw_url("backgrounds/Martin Adams.jpg"),
        "https://raw.githubusercontent.com/elementary/wallpapers/HEAD/backgrounds/Martin%20Adams.jpg"
    );
    let gl = Repo::from_spec("gitlab.com/cscs/matchama-kde@8525e05").unwrap();
    assert_eq!(
        gl.raw_url("wallpapers/Matchama/contents/images/3840x2160.png"),
        "https://gitlab.com/cscs/matchama-kde/-/raw/8525e05/wallpapers/Matchama/contents/images/3840x2160.png"
    );
    assert_eq!(
        gitlab_tree_url(&gl, "wallpapers", true, 1),
        "https://gitlab.com/api/v4/projects/cscs%2Fmatchama-kde/repository/tree?per_page=100&page=1&recursive=true&path=wallpapers&ref=8525e05"
    );
    let cb = Repo::from_spec("codeberg.org/Codeberg/Design").unwrap();
    assert_eq!(
        cb.raw_url("a b.png"),
        "https://codeberg.org/Codeberg/Design/raw/HEAD/a%20b.png"
    );
    assert_eq!(
        tree_url(&cb),
        "https://codeberg.org/api/v1/repos/Codeberg/Design/git/trees/HEAD?recursive=true&per_page=1000"
    );
    assert_eq!(
        tree_url(&gh),
        "https://api.github.com/repos/elementary/wallpapers/git/trees/HEAD?recursive=1"
    );
}

// ── Resolving, cache, budget ──────────────────────────────────────────────

#[derive(Default)]
struct FakeNet {
    replies: HashMap<String, Result<String, NetError>>,
    asked: Vec<String>,
}

impl FakeNet {
    fn ok(mut self, url: &str, body: &str) -> Self {
        self.replies.insert(url.to_string(), Ok(body.to_string()));
        self
    }
    fn fail(mut self, url: &str, code: u16) -> Self {
        self.replies.insert(
            url.to_string(),
            Err(NetError::Status {
                code,
                reason: String::new(),
            }),
        );
        self
    }
}

fn offline() -> NetError {
    NetError::Transport {
        detail: "<urlopen error offline>".into(),
    }
}

impl NetIo for FakeNet {
    fn get(&mut self, url: &str, _: &str, _: u64) -> Result<Vec<u8>, NetError> {
        self.asked.push(url.to_string());
        match self.replies.get(url) {
            Some(Ok(b)) => Ok(b.as_bytes().to_vec()),
            Some(Err(e)) => Err(e.clone()),
            None => Err(offline()),
        }
    }
    fn open(&mut self, _: &str, _: &str, _: u64) -> Result<i64, NetError> {
        Err(offline())
    }
    fn read(&mut self, _: usize) -> Result<Vec<u8>, NetError> {
        Ok(Vec::new())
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

fn temp_cache(tag: &str) -> String {
    let dir =
        std::env::temp_dir().join(format!("rexon-repo-pictures-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(CACHE_FILE).to_string_lossy().into_owned()
}

const NOW: i64 = 1_764_400_000;

#[test]
fn github_tree_once_a_day_then_from_the_cache() {
    let cache = temp_cache("gh");
    let repo = Repo::from_spec("github.com/pop-os/system76-wallpapers").unwrap();
    let mut aur = FakeNet::default();
    let mut gh = FakeNet::default().ok(&tree_url(&repo), &data("github_system76-wallpapers.json"));
    let mut forge = FakeNet::default();
    let mut pauses = 0;
    let mut pause = || pauses += 1;
    let mut f = Fetchers {
        aur: &mut aur,
        github: &mut gh,
        forge: &mut forge,
        pause: &mut pause,
    };
    let first = resolve(&mut f, &cache, &repo.marker(), NOW, Purpose::Tile);
    assert_eq!(first.len(), MAX_GALLERY);
    assert!(first[0].starts_with(
        "https://raw.githubusercontent.com/pop-os/system76-wallpapers/HEAD/backgrounds/"
    ));
    // The same day, the card: from the cache, no request.
    let again = resolve(&mut f, &cache, &repo.marker(), NOW + 3600, Purpose::Details);
    assert_eq!(again, first);
    // The next day: one request again.
    let next_day = resolve(
        &mut f,
        &cache,
        &repo.marker(),
        NOW + CACHE_TTL_SECS + 1,
        Purpose::Tile,
    );
    assert_eq!(next_day, first);
    drop(f);
    assert_eq!(gh.asked.len(), 2, "{:?}", gh.asked);
    assert!(aur.asked.is_empty() && forge.asked.is_empty());
    assert_eq!(pauses, 0, "no AUR page for a repository address");
    // The answer is on disk: a new process does not ask again.
    let on_disk: PictureCache =
        serde_json::from_str(&std::fs::read_to_string(&cache).unwrap()).unwrap();
    assert!(on_disk.pictures.contains_key(&repo.marker()));
}

/// GitHub refuses (the hourly limit is spent): the tile takes the README
/// picture (a raw file, not an API call), GitHub is left alone for an hour.
#[test]
fn github_limit_falls_back_to_the_readme_and_waits() {
    let cache = temp_cache("limit");
    let repo = Repo::from_spec("github.com/linuxdotexe/nordic-wallpapers").unwrap();
    let readme = "https://raw.githubusercontent.com/linuxdotexe/nordic-wallpapers/HEAD/README.md";
    let mut aur = FakeNet::default();
    let mut gh = FakeNet::default().fail(&tree_url(&repo), 403);
    let mut forge = FakeNet::default().ok(readme, "![x](https://example.org/before-after.png)");
    let mut pause = || {};
    let mut f = Fetchers {
        aur: &mut aur,
        github: &mut gh,
        forge: &mut forge,
        pause: &mut pause,
    };
    let got = resolve(&mut f, &cache, &repo.marker(), NOW, Purpose::Tile);
    assert_eq!(
        got,
        vec!["https://example.org/before-after.png".to_string()]
    );
    let again = resolve(&mut f, &cache, &repo.marker(), NOW + 60, Purpose::Details);
    assert_eq!(again, got);
    drop(f);
    assert_eq!(gh.asked.len(), 1, "blocked for an hour after a 403");
    let on_disk: PictureCache =
        serde_json::from_str(&std::fs::read_to_string(&cache).unwrap()).unwrap();
    assert!(on_disk
        .blocked_until
        .get("github.com")
        .is_some_and(|u| *u > NOW));
    assert!(
        !on_disk.pictures.contains_key(&repo.marker()),
        "a refusal is not an answer: the wallpapers are asked for again later"
    );
}

/// A list of wallpapers is trusted for a week, and past
/// that it still serves while GitHub cannot be asked (the limit is used up):
/// the tile keeps its wallpaper instead of falling back to the README.
#[test]
fn a_week_old_list_serves_while_github_refuses() {
    let cache = temp_cache("stale");
    let repo = Repo::from_spec("github.com/pop-os/system76-wallpapers").unwrap();
    let mut aur = FakeNet::default();
    let mut gh = FakeNet::default().ok(&tree_url(&repo), &data("github_system76-wallpapers.json"));
    let mut forge = FakeNet::default();
    let mut pause = || {};
    let first = {
        let mut f = Fetchers {
            aur: &mut aur,
            github: &mut gh,
            forge: &mut forge,
            pause: &mut pause,
        };
        resolve(&mut f, &cache, &repo.marker(), NOW, Purpose::Tile)
    };
    assert_eq!(first.len(), MAX_GALLERY);
    // Six days later: still from the cache, no request.
    let mut gh2 = FakeNet::default().fail(&tree_url(&repo), 403);
    let later = {
        let mut f = Fetchers {
            aur: &mut aur,
            github: &mut gh2,
            forge: &mut forge,
            pause: &mut pause,
        };
        let six_days = resolve(
            &mut f,
            &cache,
            &repo.marker(),
            NOW + 6 * 86_400,
            Purpose::Tile,
        );
        assert_eq!(six_days, first);
        // Past the week GitHub refuses: the old list, not the README.
        resolve(
            &mut f,
            &cache,
            &repo.marker(),
            NOW + CACHE_TTL_SECS + 60,
            Purpose::Tile,
        )
    };
    assert_eq!(later, first);
    assert_eq!(gh2.asked.len(), 1);
    assert!(
        forge.asked.is_empty(),
        "no README fallback: {:?}",
        forge.asked
    );
}

/// A tag or a commit never changes: its list is trusted for a month.
#[test]
fn a_tag_is_trusted_for_a_month() {
    assert!(is_pinned_ref("v0.9.0"));
    assert!(is_pinned_ref("0.7"));
    assert!(is_pinned_ref("3f2a9c1"));
    assert!(!is_pinned_ref("master"));
    assert!(!is_pinned_ref(""));
    let cache = temp_cache("pinned");
    let repo = Repo::from_spec("github.com/Antergos/wallpapers-extra@0.7").unwrap();
    let mut aur = FakeNet::default();
    let mut gh = FakeNet::default().ok(
        &tree_url(&repo),
        &data("github_antergos-wallpapers_0.7.json"),
    );
    let mut forge = FakeNet::default();
    let mut pause = || {};
    {
        let mut f = Fetchers {
            aur: &mut aur,
            github: &mut gh,
            forge: &mut forge,
            pause: &mut pause,
        };
        let first = resolve(&mut f, &cache, &repo.marker(), NOW, Purpose::Tile);
        assert!(!first.is_empty());
        let later = resolve(
            &mut f,
            &cache,
            &repo.marker(),
            NOW + CACHE_TTL_SECS + 60,
            Purpose::Tile,
        );
        assert_eq!(later, first);
    }
    assert_eq!(gh.asked.len(), 1);
}

/// The tile budget: no more than GITHUB_TILE_BUDGET trees an hour for tiles,
/// the rest of the hourly limit stays for the cards the person opens and for
/// the source check.
#[test]
fn tiles_keep_within_their_budget() {
    let cache = temp_cache("budget");
    let mut aur = FakeNet::default();
    let mut gh = FakeNet::default();
    let mut forge = FakeNet::default();
    let mut pause = || {};
    let mut f = Fetchers {
        aur: &mut aur,
        github: &mut gh,
        forge: &mut forge,
        pause: &mut pause,
    };
    for i in 0..(GITHUB_TILE_BUDGET + 5) {
        let m = format!("repo-pictures:github.com/o/r{i}");
        resolve(&mut f, &cache, &m, NOW, Purpose::Tile);
    }
    let details = resolve(
        &mut f,
        &cache,
        "repo-pictures:github.com/o/opened",
        NOW,
        Purpose::Details,
    );
    assert!(details.is_empty());
    drop(f);
    let tree_calls = gh
        .asked
        .iter()
        .filter(|u| u.contains("/git/trees/"))
        .count();
    assert_eq!(
        tree_calls,
        GITHUB_TILE_BUDGET + 1,
        "25 tiles + the opened card"
    );
}

/// A split package whose project address is a site: `.SRCINFO` (once, after
/// the AUR site's pause), then GitLab — the root and the wallpaper folder.
#[test]
fn srcinfo_then_gitlab() {
    let cache = temp_cache("gitlab");
    let repo =
        Repo::from_spec("gitlab.com/cscs/matchama-kde@8525e052971c807d3f6797d7baf38f51c81d4b81")
            .unwrap();
    let mut aur =
        FakeNet::default().ok(&srcinfo_url("matchama-kde"), &data("matchama-kde.SRCINFO"));
    let mut gh = FakeNet::default();
    let mut forge = FakeNet::default()
        .ok(
            &gitlab_tree_url(&repo, "", false, 1),
            &data("gitlab_matchama-kde_root.json"),
        )
        .ok(
            &gitlab_tree_url(&repo, "wallpapers", true, 1),
            &data("gitlab_matchama-kde_wallpapers.json"),
        );
    let mut pauses = 0;
    let mut pause = || pauses += 1;
    let mut f = Fetchers {
        aur: &mut aur,
        github: &mut gh,
        forge: &mut forge,
        pause: &mut pause,
    };
    let marker = aur_source_marker(SourceWant::Pictures, "matchama-kde");
    let got = resolve(&mut f, &cache, &marker, NOW, Purpose::Tile);
    assert_eq!(
        got,
        vec![
            repo.raw_url("wallpapers/Matchama-Dark/contents/images/1920x1080.jpg"),
            repo.raw_url("wallpapers/Matchama/contents/images/3840x2160.png"),
        ]
    );
    // The card the same day: no AUR page, no API.
    let card = resolve(&mut f, &cache, &marker, NOW + 10, Purpose::Details);
    assert_eq!(card, got);
    drop(f);
    assert_eq!(pauses, 1);
    assert_eq!(aur.asked.len(), 1);
    assert_eq!(forge.asked.len(), 2, "{:?}", forge.asked);
    assert!(gh.asked.is_empty());
}

/// An archive from a site (ubuntu-wallpapers): there is no repository to
/// list — nothing, and the tile keeps its honest label. The answer is kept
/// for a day: the AUR site is not asked for every tile showing.
#[test]
fn archive_only_package_gives_nothing_and_asks_once() {
    let cache = temp_cache("archive");
    let mut aur = FakeNet::default().ok(
        &srcinfo_url("ubuntu-wallpapers"),
        &data("ubuntu-wallpapers.SRCINFO"),
    );
    let mut gh = FakeNet::default();
    let mut forge = FakeNet::default();
    let mut pause = || {};
    let mut f = Fetchers {
        aur: &mut aur,
        github: &mut gh,
        forge: &mut forge,
        pause: &mut pause,
    };
    let marker = aur_source_marker(SourceWant::Pictures, "ubuntu-wallpapers");
    assert!(resolve(&mut f, &cache, &marker, NOW, Purpose::Tile).is_empty());
    assert!(resolve(&mut f, &cache, &marker, NOW + 600, Purpose::Tile).is_empty());
    drop(f);
    assert_eq!(aur.asked.len(), 1);
}

/// After "Show pictures" the tile of an archive-only set shows the first
/// picture taken out of the archive, the same day without asking the AUR site
/// again (the `.SRCINFO` is kept); before it — nothing.
#[test]
fn archive_set_tile_takes_the_kept_pictures() {
    use rexon_core::archive_pictures::{set_dir, SetIndex};
    let cache = temp_cache("archive-tile");
    let root = format!(
        "{}/archive",
        std::path::Path::new(&cache).parent().unwrap().display()
    );
    let mut aur = FakeNet::default().ok(
        &srcinfo_url("ubuntu-wallpapers"),
        &data("ubuntu-wallpapers.SRCINFO"),
    );
    let mut gh = FakeNet::default();
    let mut forge = FakeNet::default();
    let mut pause = || {};
    let mut f = Fetchers {
        aur: &mut aur,
        github: &mut gh,
        forge: &mut forge,
        pause: &mut pause,
    };
    let marker = aur_source_marker(SourceWant::Pictures, "ubuntu-wallpapers");
    assert!(kept_archive_pictures(&mut f, &cache, &root, &marker, NOW).is_none());
    // What `archive_pictures::fetch_pictures` leaves behind.
    let url = archive_source(&mut f, &cache, "ubuntu-wallpapers", NOW).unwrap();
    let dir = set_dir(&root, "ubuntu-wallpapers", &url);
    std::fs::create_dir_all(&dir).unwrap();
    for n in ["01.jpg", "02.jpg"] {
        std::fs::write(format!("{dir}/{n}"), b"x").unwrap();
    }
    let idx = SetIndex {
        url: url.clone(),
        pictures: vec!["01.jpg".into(), "02.jpg".into()],
        made_at: NOW,
        used_at: NOW,
        ..SetIndex::default()
    };
    std::fs::write(
        format!("{dir}/index.json"),
        serde_json::to_string(&idx).unwrap(),
    )
    .unwrap();
    let got = kept_archive_pictures(&mut f, &cache, &root, &marker, NOW + 60).unwrap();
    assert_eq!(got.first(), Some(&format!("{dir}/01.jpg")));
    // Only a set's pictures marker: the README one and a repository are not.
    let readme = aur_source_marker(SourceWant::Readme, "ubuntu-wallpapers");
    assert!(kept_archive_pictures(&mut f, &cache, &root, &readme, NOW).is_none());
    drop(f);
    assert_eq!(aur.asked.len(), 1, "the .SRCINFO is asked once");
}

/// The site's bot protection answers HTML instead of `.SRCINFO`: a failure,
/// asked again after FAIL_TTL_SECS, not after a day.
#[test]
fn bot_protection_is_a_short_failure() {
    let cache = temp_cache("bot");
    let mut aur = FakeNet::default().ok(&srcinfo_url("x"), "<!doctype html><title>Anubis</title>");
    let mut gh = FakeNet::default();
    let mut forge = FakeNet::default();
    let mut pause = || {};
    let mut f = Fetchers {
        aur: &mut aur,
        github: &mut gh,
        forge: &mut forge,
        pause: &mut pause,
    };
    let marker = aur_source_marker(SourceWant::Pictures, "x");
    resolve(&mut f, &cache, &marker, NOW, Purpose::Tile);
    resolve(&mut f, &cache, &marker, NOW + 60, Purpose::Tile);
    resolve(
        &mut f,
        &cache,
        &marker,
        NOW + FAIL_TTL_SECS + 1,
        Purpose::Tile,
    );
    drop(f);
    assert_eq!(aur.asked.len(), 2);
}

/// Live: the owner's list of 29.11.2026 against the real AUR and hostings.
/// `cargo test-core --test repo_pictures -- --ignored --nocapture`; spends
/// up to 8 GitHub API requests (of 60 an hour).
#[test]
#[ignore]
fn live_owner_list() {
    use rexon_core::net::UreqNet;
    let names = [
        "ubuntu-wallpapers",
        "antergos-wallpapers",
        "liri-wallpapers",
        "elementary-wallpapers-git",
        "liri-wallpapers-git",
        "wallpaper-lightning",
        "system76-wallpapers",
        "arch-linux-2d-wallpapers",
        "fedora-wallpapers",
        "plasma6-themes-matchama-wallpapers",
        "shimmer-wallpapers",
        "nordic-wallpapers",
    ];
    let mut rpc = UreqNet::new();
    let info = rexon_core::aur::http_json(&mut rpc, &rexon_core::aur::info_url(&names)).unwrap();
    let cache = temp_cache("live");
    for name in names {
        let rec = rexon_core::aur::parse_info(&info, name).expect(name);
        let mut pkg = rec.as_package();
        pkg.category = "wallpapers".into();
        let marker = pkg.preview_url();
        let mut aur = UreqNet::new();
        let mut gh = UreqNet::new().with_headers(rexon_core::aur_trust::github_api_headers());
        let mut forge = UreqNet::new();
        let mut pause = || std::thread::sleep(std::time::Duration::from_secs(2));
        let mut f = Fetchers {
            aur: &mut aur,
            github: &mut gh,
            forge: &mut forge,
            pause: &mut pause,
        };
        let got = if marker.starts_with(OCS_ITEM_SCHEME) {
            vec!["(store screenshots through the OCS client)".to_string()]
        } else {
            resolve(&mut f, &cache, &marker, now_secs(), Purpose::Details)
        };
        println!("{name}: {marker} -> {} pictures", got.len());
        for u in got.iter().take(2) {
            println!("    {u}");
        }
    }
}

// ── The card gallery: the first frame a picture, the second a collage ─────

#[test]
fn the_collage_takes_the_pictures_after_the_first() {
    let pics: Vec<String> = (0..6).map(|i| format!("p{i}")).collect();
    assert_eq!(collage_members(&pics), &pics[1..5]);
    assert_eq!(collage_members(&pics[..3]), &pics[1..3]);
    assert!(collage_members(&pics[..1]).is_empty());
}

#[test]
fn the_collage_is_a_2x2_frame_of_the_other_wallpapers() {
    let dir = std::env::temp_dir().join(format!("rexon-collage-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let colours = [
        [200u8, 30, 30],
        [30, 200, 30],
        [30, 30, 200],
        [220, 220, 40],
    ];
    let members: Vec<String> = colours
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let p = dir.join(format!("{i}.png"));
            // Different proportions: each is cut to its cell from the middle.
            let (w, h) = if i % 2 == 0 { (1600, 900) } else { (800, 1200) };
            image::RgbImage::from_pixel(w, h, image::Rgb(*c))
                .save(&p)
                .unwrap();
            p.to_string_lossy().into_owned()
        })
        .collect();
    let name = collage_name(&members);
    assert!(is_collage(&format!("/x/{name}")));
    assert_eq!(
        name,
        collage_name(&members),
        "the same pictures, the same file"
    );
    assert_ne!(name, collage_name(&members[..3]));
    let out = dir.join(&name).to_string_lossy().into_owned();
    make_collage(&members, &out).unwrap();
    let img = image::open(&out).unwrap().to_rgb8();
    assert_eq!(img.dimensions(), (COLLAGE_WIDTH, COLLAGE_HEIGHT));
    for (i, c) in colours.iter().enumerate() {
        let (x, y, w, h) = collage_cell(i);
        let px = img.get_pixel(x + w / 2, y + h / 2).0;
        for k in 0..3 {
            assert!(
                (i32::from(px[k]) - i32::from(c[k])).abs() < 24,
                "cell {i}: {px:?} vs {c:?}"
            );
        }
    }
    // The gap between the cells is the background, not a picture.
    let gap = img.get_pixel(COLLAGE_WIDTH / 2, 100).0;
    assert!(gap.iter().all(|&v| v < 60), "{gap:?}");
    // Three pictures: the fourth cell stays dark; none readable — an error.
    let out3 = dir.join("three.jpg").to_string_lossy().into_owned();
    make_collage(&members[..3], &out3).unwrap();
    let img3 = image::open(&out3).unwrap().to_rgb8();
    let (x, y, w, h) = collage_cell(3);
    assert!(img3
        .get_pixel(x + w / 2, y + h / 2)
        .0
        .iter()
        .all(|&v| v < 60));
    assert!(make_collage(&["/no/such.png".to_string()], &out3).is_err());
}

/// A collage is made once and reused (its file time is "last shown"); the
/// collages of the preview folder are kept within their size and age by the
/// archive cache's rule, and nothing else in the folder is touched.
#[test]
fn collages_are_reused_and_kept_within_limits() {
    let dir = std::env::temp_dir().join(format!("rexon-collage-prune-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let d = dir.to_string_lossy().into_owned();
    let pic = format!("{d}/wall.png");
    image::RgbImage::from_pixel(64, 36, image::Rgb([200, 40, 40]))
        .save(&pic)
        .unwrap();
    let members = vec![pic.clone(), pic.clone()];
    let mtime = |p: &str| {
        std::fs::metadata(p)
            .unwrap()
            .modified()
            .unwrap()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
    };
    let out = collage_for(&members, &d, NOW).unwrap();
    assert!(is_collage(&out));
    assert_eq!(mtime(&out), NOW);
    assert_eq!(collage_for(&members, &d, NOW + 50).unwrap(), out);
    assert_eq!(mtime(&out), NOW + 50, "shown again");

    // A forgotten collage, two big ones over the limit, a store preview.
    let put = |name: &str, bytes: u64, at: i64| {
        let p = format!("{d}/{name}");
        let f = std::fs::File::create(&p).unwrap();
        f.set_len(bytes).unwrap();
        f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(at as u64))
            .unwrap();
        p
    };
    let half = COLLAGE_CACHE_MAX_BYTES / 2 + 1;
    let old = put(
        "collage-0000000000000001.jpg",
        10,
        NOW - COLLAGE_CACHE_MAX_AGE_SECS - 1,
    );
    let older = put("collage-0000000000000002.jpg", half, NOW - 200);
    let newer = put("collage-0000000000000003.jpg", half, NOW - 100);
    let store = put("0123abcd.jpg", 10, NOW - COLLAGE_CACHE_MAX_AGE_SECS - 1);
    prune_collages(&d, NOW, &out);
    let exists = |p: &str| std::path::Path::new(p).exists();
    assert!(!exists(&old), "forgotten");
    assert!(!exists(&older), "least recently shown");
    assert!(exists(&newer) && exists(&out));
    assert!(exists(&store), "a store preview is not a collage");
    let _ = std::fs::remove_dir_all(&dir);
}
