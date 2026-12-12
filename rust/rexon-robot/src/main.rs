//! `rexon-a11y-robot` — Rexon's accessibility robot: the Brighella engine
//! (https://github.com/wehrwolfmann/brighella) with the facts about Rexon it
//! asks for. How to run it and the scenario format: Brighella's reference,
//! <https://github.com/wehrwolfmann/brighella/blob/main/docs/robot.md>;
//! Rexon's side: docs/testing.md, "Accessibility robot".
//!
//! ⛔ Only FACTS about Rexon live here (paths, settings keys, its protocol,
//! its journal vocabulary). A new ability of the robot — a step, a check, a
//! stand — goes into Brighella, so every application that uses it gets it too.

use std::path::{Path, PathBuf};

use brighella::scenario::{StandConfig, StandDirs, StandStoreItem};
use brighella::{App, DaemonRequest, WallpaperEngine, WebPageHost};
use prost::Message;
use rexon_core::proto::control as pb;

struct Rexon;

impl App for Rexon {
    fn name(&self) -> &str {
        "Rexon"
    }

    fn window_exe(&self) -> &str {
        "rexon-main-window"
    }

    fn tool_name(&self) -> &str {
        "rexon-a11y-robot"
    }

    fn id(&self) -> &str {
        "rexon"
    }

    fn own_command_prefix(&self) -> Option<&str> {
        Some("rexon")
    }

    /// `{rexon_version}`: the version of the tree the robot was built from,
    /// so a release scenario checks the About window without an edit.
    fn placeholders(&self) -> Vec<(String, String)> {
        vec![("{rexon_version}".into(), env!("CARGO_PKG_VERSION").into())]
    }

    fn store_section_ok(&self, section: &str) -> bool {
        store_category(section).is_some()
    }

    /// No onboarding on the stand, and `[[stand.store_item]]` as catalog
    /// cache pages (each item also as fresh full details), so the store and
    /// its details panel need no network.
    fn seed_profile(
        &self,
        dirs: &StandDirs,
        config: &StandConfig,
        notes: &mut Vec<String>,
    ) -> Result<(), String> {
        let rexon_cfg = PathBuf::from(&dirs.config).join("rexon");
        std::fs::create_dir_all(&rexon_cfg).map_err(|e| format!("profile: {e}"))?;
        let mut settings = serde_json::Map::new();
        settings.insert(
            rexon_core::onboarding::KEY_ENABLED.to_string(),
            serde_json::Value::Bool(false),
        );
        let settings = serde_json::Value::Object(settings);
        std::fs::write(rexon_cfg.join("settings.json"), settings.to_string())
            .map_err(|e| format!("profile: {e}"))?;
        if !config.store_items.is_empty() {
            let dir =
                rexon_core::appearance_cache::cache_dir_in(Some(dirs.cache.as_str()), &dirs.home);
            let mut cache = rexon_core::appearance_cache::LiveCache::open_dir(&dir);
            for (key, items) in &store_seed_pages(&config.store_items) {
                cache.put_list(key, items, items.len() as i64);
                for it in items {
                    cache.put_item(it);
                }
            }
            seed_store_files(&mut cache, &config.store_items, notes)?;
            for it in &config.store_items {
                notes.push(format!(
                    "store item {} «{}» in the {} section's catalog cache",
                    it.id, it.name, it.section
                ));
            }
        }
        Ok(())
    }

    fn stand_env(&self) -> Vec<(String, String)> {
        vec![(
            rexon_core::installer::FIRST_RUN_ENV.into(),
            rexon_core::installer::FIRST_RUN_NEVER.into(),
        )]
    }

    fn privilege_helpers(&self) -> Vec<PathBuf> {
        rexon_core::privilege::client::helper_candidates()
    }

    fn wallpaper_engine(&self) -> WallpaperEngine {
        WallpaperEngine {
            system_daemon: Some(rexon_core::we_client::SYSTEM_DAEMON.into()),
            engine_dir: Some(rexon_core::we_client::ENGINE_DIR.into()),
            host_binary: Some(rexon_core::wallpaper_engine::WALLPAPER_HOST_BINARY.into()),
            fallback_daemons: flatpak_daemons(|k| std::env::var(k).ok()),
        }
    }

    /// Rexon's wallpaper host in web mode, the one built next to the window.
    fn web_page_host(&self, window: &Path) -> Option<WebPageHost> {
        use rexon_core::wallpaper_engine as we;
        let binary = window.with_file_name(we::WALLPAPER_HOST_BINARY);
        // The command line Rexon itself runs, without its page.
        let argv = we::wallpaper_host_argv(&binary.to_string_lossy(), we::HostMode::Web, "");
        Some(WebPageHost {
            binary,
            args: argv[1..argv.len() - 1].to_vec(),
        })
    }

    /// Rexon starts the daemon itself; its output goes next to rexon.log.
    fn window_daemon_log(&self, dirs: &StandDirs) -> Option<PathBuf> {
        let log_dir = rexon_core::utils::log_dir_xdg(Some(&dirs.state), &dirs.home);
        Some(rexon_core::we_client::daemon_output_log_path(&log_dir).into())
    }

    fn daemon_request(&self, request: &DaemonRequest, id: u64) -> Option<Vec<u8>> {
        Some(match request {
            DaemonRequest::LibraryAutoDetect => library_auto_detect(id),
            DaemonRequest::WallpaperScan => wallpaper_scan(id),
            DaemonRequest::WallpaperApply(external_id) => wallpaper_apply(id, external_id),
        })
    }

    fn daemon_response(&self, frame: &[u8], id: u64) -> Option<Result<String, String>> {
        response_of(frame, id)
    }

    /// A store card's picture: the files its tile takes in turn, as the
    /// preview cache of the window's profile names them.
    /// A wallpaper playlist row's thumbnail (`playlist:<item key>`): the
    /// thumbnail cache file the row shows, then its source.
    fn card_picture_sources(&self, dirs: &StandDirs, card_id: &str) -> Vec<PathBuf> {
        if let Some(key) = card_id.strip_prefix("playlist:") {
            use rexon_core::wallpaper_playlist as wp;
            return wp::thumb_files(
                &wp::RowEnv::in_dirs(&dirs.home, &dirs.config, &dirs.cache),
                key,
            );
        }
        store_picture_files(&dirs.cache, &dirs.home, card_id)
    }

    /// The product's counting messages in the window's language: the core's
    /// catalog switched for the time of building them.
    fn lint_journal(&self, language: &str, text: &str) -> Vec<String> {
        let before = rexon_core::i18n::current_language();
        rexon_core::i18n::set_language(Some(language));
        let vocab = rexon_core::journal_lint::JournalVocab::current(language);
        rexon_core::i18n::set_language(Some(&before));
        rexon_core::journal_lint::lint(text, &vocab)
            .iter()
            .map(|f| f.describe())
            .collect()
    }
}

fn main() {
    use_the_windows_catalogs(&std::env::args().collect::<Vec<_>>());
    brighella::run(Box::new(Rexon))
}

/// The `--window PATH` of the command line (`--window PATH` or
/// `--window=PATH`).
fn window_arg(args: &[String]) -> Option<&str> {
    args.iter().enumerate().find_map(|(i, a)| {
        if a == "--window" {
            args.get(i + 1).map(String::as_str)
        } else {
            a.strip_prefix("--window=")
        }
    })
}

/// A folder of Rexon's translation catalogs: `<language>/LC_MESSAGES/rexon.mo`
/// in it for at least one language.
fn holds_catalogs(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| e.path().join("LC_MESSAGES").join("rexon.mo").is_file())
    })
}

/// The catalogs of the window a run checks: the journal lint must know the
/// messages that window writes, not those of the robot's own build (an older
/// `locale/` next to the robot read a package's new wording as findings).
/// Next to the window (a developer build), else its install layout's
/// (`/usr/lib/rexon/rexon-main-window` → `/usr/share/locale`). None for an
/// AppImage: its catalogs are inside the image.
fn window_locale_dir(window: &Path, holds: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    if window
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("appimage"))
    {
        return None;
    }
    let mut candidates = vec![window.parent()?.join("locale")];
    if rexon_core::cli::repo_root_of(window).is_empty() {
        for layout in
            rexon_core::installer_exec::InstallLayout::candidates_of_exe(&window.to_string_lossy())
        {
            candidates.extend(layout.locale_dirs().into_iter().map(PathBuf::from));
        }
    }
    candidates.into_iter().find(|d| holds(d))
}

/// Points the core's catalogs at the window's own ([`window_locale_dir`])
/// unless `REXON_LOCALEDIR` already says where they are.
fn use_the_windows_catalogs(args: &[String]) {
    if std::env::var_os(rexon_core::i18n::ENV_LOCALEDIR).is_some() {
        return;
    }
    let Some(window) = window_arg(args) else {
        return;
    };
    if let Some(dir) = window_locale_dir(Path::new(window), &holds_catalogs) {
        std::env::set_var(rexon_core::i18n::ENV_LOCALEDIR, dir);
    }
}

// ── The store catalog of the stand (`[[stand.store_item]]`) ──────────────

/// The OCS category number of an Appearance section key.
fn store_category(section: &str) -> Option<i64> {
    rexon_core::categories::DE_SECTIONS
        .iter()
        .chain(rexon_core::categories::KDE_INSTALLED_SECTIONS)
        .find(|(_, key)| *key == section)
        .map(|(id, _)| *id)
        // The store sections of the category table too (HD Wallpapers, 299).
        .or_else(|| {
            rexon_core::categories::categories(Path::new("/"))
                .into_iter()
                .find(|c| c.key == section && c.id > 0)
                .map(|c| c.id)
        })
}

/// The catalog cache pages that show `items` with no network: per section,
/// the first page of every sort order with an empty search (the keys the
/// store page asks for, [`rexon_core::ocs::list_key`]), the items in file order.
pub fn store_seed_pages(
    items: &[StandStoreItem],
) -> Vec<(String, Vec<rexon_core::models::ThemeItem>)> {
    let mut by_category: Vec<(i64, Vec<rexon_core::models::ThemeItem>)> = Vec::new();
    for it in items {
        let Some(category) = store_category(&it.section) else {
            continue;
        };
        let mut item = rexon_core::models::ThemeItem {
            id: it.id.clone(),
            name: it.name.clone(),
            author: it.author.clone(),
            description: it.description.clone(),
            category_id: category,
            ..rexon_core::models::ThemeItem::default()
        };
        if let Some(preview) = &it.preview {
            let url = store_preview_url(&it.id, preview);
            item.preview_url = url.clone();
            item.preview_urls = vec![url];
        }
        if let Some(file) = &it.file {
            let name = base_name(file);
            let size_kib = std::fs::metadata(file)
                .map(|m| (m.len() as i64 + 1023) / 1024)
                .unwrap_or(0);
            let url = format!("https://files.robot.invalid/{}/{name}", it.id);
            item.download_links = vec![serde_json::json!({
                "url": url, "name": name, "size": size_kib
            })];
            item.download_url = url;
            item.download_name = name;
            item.download_size = size_kib;
        }
        match by_category.iter_mut().find(|(c, _)| *c == category) {
            Some((_, list)) => list.push(item),
            None => by_category.push((category, vec![item])),
        }
    }
    let mut out = Vec::new();
    for (category, list) in by_category {
        for sort in rexon_core::ocs::SORT_MODES
            .iter()
            .copied()
            .chain(["updated"])
        {
            out.push((
                rexon_core::ocs::list_key(&category.to_string(), 0, sort, ""),
                list.clone(),
            ));
        }
    }
    out
}

fn base_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

/// The made-up store address of a stand item's picture: a pling one, so the
/// card and the large view treat it as a store preview (the full-size frame
/// strips the scaling segment, `ocs::full_preview_url`).
fn store_preview_url(id: &str, preview: &str) -> String {
    format!(
        "https://images.pling.com{}/img/robot/{id}/{}",
        rexon_core::ocs::PLING_SCALED_SEGMENT,
        base_name(preview)
    )
}

/// The pictures and files of `[[stand.store_item]]` where a download would
/// have put them: the picture in the preview cache under both its scaled and
/// full-size addresses, the item's file as the large view's fetched file
/// (`ocs::original_cache_path`) — the stand has no store server.
fn seed_store_files(
    cache: &mut rexon_core::appearance_cache::LiveCache,
    items: &[StandStoreItem],
    notes: &mut Vec<String>,
) -> Result<(), String> {
    use rexon_core::ocs;
    let previews = cache.preview_dir().to_string();
    std::fs::create_dir_all(&previews).map_err(|e| format!("profile: {e}"))?;
    for it in items {
        if let Some(preview) = &it.preview {
            let url = store_preview_url(&it.id, preview);
            for u in [url.clone(), ocs::full_preview_url(&url)] {
                let dest = format!("{previews}/{}", ocs::preview_cache_name(&u));
                std::fs::copy(preview, &dest).map_err(|e| format!("profile: {preview}: {e}"))?;
                cache.put_preview(&u, &dest);
            }
            notes.push(format!(
                "store item {}: picture {}",
                it.id,
                base_name(preview)
            ));
        }
        if let Some(file) = &it.file {
            let dest = ocs::original_cache_path(&previews, &it.id, &base_name(file));
            if let Some(dir) = std::path::Path::new(&dest).parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("profile: {e}"))?;
            }
            std::fs::copy(file, &dest).map_err(|e| format!("profile: {file}: {e}"))?;
            notes.push(format!(
                "store item {}: file {} as fetched earlier",
                it.id,
                base_name(file)
            ));
        }
    }
    Ok(())
}

/// The files the tile of store item `id` takes its picture from, in the
/// order it tries them (`appearance_page::preview_candidates`): the catalog
/// cache under `cache_root` (the window's `XDG_CACHE_HOME`) knows the item's
/// picture links, the preview cache names their files
/// (`ocs::preview_cache_name`). An item the catalog does not hold (an AUR
/// package, a local theme) — none: the robot cannot check its picture.
/// GitHub cards of AUR packages live elsewhere and are left out.
pub fn store_picture_files(cache_root: &str, home: &str, id: &str) -> Vec<PathBuf> {
    use rexon_core::{appearance_cache as cache, appearance_page as ap, ocs};
    let dir = cache::cache_dir_in(Some(cache_root), home);
    let mut db = cache::LiveCache::open_dir(&dir);
    let Some(item) = db.get_item(id) else {
        return Vec::new();
    };
    let previews = db.preview_dir().to_string();
    ap::preview_candidates(&item.preview_url, &item.preview_urls)
        .iter()
        .filter(|u| ocs::url_netloc(u) != ap::GITHUB_OPENGRAPH_HOST)
        .map(|u| PathBuf::from(format!("{previews}/{}", ocs::preview_cache_name(u))))
        .collect()
}

// ── The waywallen daemon's control plane (protobuf inside the frames) ───

fn encode(request_id: u64, payload: pb::request::Payload) -> Vec<u8> {
    pb::Request {
        request_id,
        payload: Some(payload),
    }
    .encode_to_vec()
}

/// The daemon looks for the libraries of its source plugins (the Steam
/// folder of the stand HOME for Wallpaper Engine).
pub fn library_auto_detect(request_id: u64) -> Vec<u8> {
    encode(
        request_id,
        pb::request::Payload::LibraryAutoDetect(pb::LibraryAutoDetectRequest {}),
    )
}

/// The daemon rescans its libraries (asynchronously: the answer only acks).
pub fn wallpaper_scan(request_id: u64) -> Vec<u8> {
    encode(
        request_id,
        pb::request::Payload::WallpaperScan(pb::WallpaperScanRequest {}),
    )
}

/// The wallpaper with this source id (a Workshop number) on every display.
pub fn wallpaper_apply(request_id: u64, external_id: &str) -> Vec<u8> {
    encode(
        request_id,
        pb::request::Payload::WallpaperApply(pb::WallpaperApplyRequest {
            wallpaper: Some(pb::wallpaper_apply_request::Wallpaper::ExternalId(
                external_id.to_string(),
            )),
            ..Default::default()
        }),
    )
}

/// What a server frame says about request `request_id`: `None` — another
/// frame (an event, another response); `Some(Ok(..))` — success (for an
/// apply: on how many displays); `Some(Err(..))` — the daemon's message.
pub fn response_of(frame: &[u8], request_id: u64) -> Option<Result<String, String>> {
    let f = pb::ServerFrame::decode(frame).ok()?;
    let pb::server_frame::Kind::Response(r) = f.kind? else {
        return None;
    };
    if r.request_id != request_id {
        return None;
    }
    if r.status != pb::Status::Ok as i32 {
        return Some(Err(if r.message.is_empty() {
            format!("status {}", r.status)
        } else {
            r.message
        }));
    }
    Some(Ok(match r.payload {
        Some(pb::response::Payload::WallpaperApply(a)) => {
            if a.display_ids.is_empty() && !a.deferred {
                return Some(Err("applied to no display yet".into()));
            }
            format!(
                "\"{}\" ({}) on {} display(s){}",
                a.name,
                a.wp_type,
                a.display_ids.len(),
                if a.deferred { ", deferred" } else { "" }
            )
        }
        _ => "ok".into(),
    }))
}

/// The Flathub app of waywallen: its exported launcher runs the daemon.
const FLATPAK_APP_ID: &str = "org.waywallen.waywallen";

/// The launchers of the Flathub waywallen app in the order Rexon looks for
/// them: the per-user installation (`$FLATPAK_USER_DIR`, else
/// `$XDG_DATA_HOME/flatpak`), then the system-wide one.
fn flatpak_daemons(env: impl Fn(&str) -> Option<String>) -> Vec<PathBuf> {
    let home = env("HOME").unwrap_or_default();
    let user = match env("FLATPAK_USER_DIR").filter(|d| !d.is_empty()) {
        Some(d) => d.trim_end_matches('/').to_string(),
        None => format!(
            "{}/flatpak",
            rexon_core::utils::data_home(env("XDG_DATA_HOME").as_deref(), &home)
                .trim_end_matches('/')
        ),
    };
    [user.as_str(), "/var/lib/flatpak"]
        .iter()
        .map(|i| PathBuf::from(format!("{i}/exports/bin/{FLATPAK_APP_ID}")))
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_window_is_read_from_the_command_line() {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            super::window_arg(&args(&[
                "robot",
                "--all",
                "--window",
                "/usr/lib/rexon/rexon-main-window"
            ])),
            Some("/usr/lib/rexon/rexon-main-window")
        );
        assert_eq!(
            super::window_arg(&args(&["robot", "--window=/x/w"])),
            Some("/x/w")
        );
        assert_eq!(super::window_arg(&args(&["robot", "--all"])), None);
    }

    #[test]
    fn the_lint_reads_the_catalogs_of_the_window_it_checks() {
        use std::path::{Path, PathBuf};
        // A package: no locale/ next to the window, the prefix's share/locale.
        let package = |d: &Path| d == Path::new("/usr/share/locale");
        assert_eq!(
            super::window_locale_dir(Path::new("/usr/lib/rexon/rexon-main-window"), &package),
            Some(PathBuf::from("/usr/share/locale"))
        );
        // A build with its catalogs next to the window comes first.
        let beside = |d: &Path| d == Path::new("/opt/build/release/locale");
        assert_eq!(
            super::window_locale_dir(Path::new("/opt/build/release/rexon-main-window"), &beside),
            Some(PathBuf::from("/opt/build/release/locale"))
        );
        // An AppImage keeps them inside: nothing to point at.
        assert_eq!(
            super::window_locale_dir(Path::new("/home/u/Rexon-0.1.4-x86_64.AppImage"), &|_| true),
            None
        );
        // No catalogs anywhere: the core keeps its own search.
        assert_eq!(
            super::window_locale_dir(Path::new("/usr/lib/rexon/rexon-main-window"), &|_| false),
            None
        );
    }

    use super::*;
    use brighella::scenario::{parse, with_placeholders, EnglishAllow, ENGLISH_ALLOW_FILE};

    /// The robot of these tests is Rexon's, as in the binary.
    fn rexon() {
        brighella::app::install(Box::new(Rexon));
    }

    #[test]
    fn the_repository_scenarios_parse() {
        rexon();
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/robot-scenarios");
        let mut n = 0;
        // `--all` runs the folders one level down too (`brighella/`).
        let mut files: Vec<std::path::PathBuf> = Vec::new();
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                files.extend(std::fs::read_dir(&p).unwrap().flatten().map(|f| f.path()));
            } else {
                files.push(p);
            }
        }
        // Scenarios written for a Brighella newer than `rev` (stand files taken
        // from the guest's /usr/share, Brighella's steps/autostart-session): they
        // parse once `rev` moves past it, and then leave this list.
        const WAIT_FOR_BRIGHELLA: &[&str] =
            &["autostart-login-hyprland", "autostart-login-hyprland-uwsm"];
        for p in files {
            if p.extension().and_then(|x| x.to_str()) != Some("toml") {
                continue;
            }
            let stem = p.file_stem().and_then(|x| x.to_str()).unwrap_or_default();
            if WAIT_FOR_BRIGHELLA.contains(&stem) {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap();
            let s = parse(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            assert_eq!(
                Some(s.name.as_str()),
                p.file_stem().and_then(|x| x.to_str()),
                "the name is the file name"
            );
            n += 1;
        }
        assert!(n >= 3, "scenarios not found in {}", dir.display());
    }

    #[test]
    fn shared_english_allow_file_parses() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tools/robot-scenarios")
            .join(ENGLISH_ALLOW_FILE);
        let a = EnglishAllow::parse_file(&std::fs::read_to_string(&p).unwrap());
        assert!(a.allows("Wallpaper Engine"));
        // The file lets brands through, never the labels the check exists for.
        assert!(!a.allows("Enable audio"));
    }

    #[test]
    fn store_seed_covers_every_sort_of_the_first_page() {
        let item = |section: &str, id: &str| StandStoreItem {
            section: section.into(),
            id: id.into(),
            name: format!("n{id}"),
            ..StandStoreItem::default()
        };
        let pages = store_seed_pages(&[item("conky", "1"), item("conky", "2"), item("icons", "3")]);
        let conky = rexon_core::categories::CONKY_SECTION_ID.to_string();
        for sort in ["new", "down", "high", "alpha", "updated", ""] {
            let key = rexon_core::ocs::list_key(&conky, 0, sort, "");
            let (_, list) = pages
                .iter()
                .find(|(k, _)| *k == key)
                .unwrap_or_else(|| panic!("{key}"));
            let ids: Vec<&str> = list.iter().map(|i| i.id.as_str()).collect();
            assert_eq!(ids, ["1", "2"], "{key}");
            assert!(list
                .iter()
                .all(|i| i.category_id == rexon_core::categories::CONKY_SECTION_ID));
        }
        assert!(pages
            .iter()
            .any(|(k, l)| k.starts_with("cat132:") && l[0].id == "3"));
    }

    #[test]
    fn flatpak_daemons_per_user_first() {
        let env = |k: &str| match k {
            "HOME" => Some("/h".to_string()),
            _ => None,
        };
        assert_eq!(
            flatpak_daemons(env),
            vec![
                PathBuf::from("/h/.local/share/flatpak/exports/bin/org.waywallen.waywallen"),
                PathBuf::from("/var/lib/flatpak/exports/bin/org.waywallen.waywallen"),
            ]
        );
        let env = |k: &str| (k == "FLATPAK_USER_DIR").then(|| "/f/".to_string());
        assert_eq!(
            flatpak_daemons(env)[0],
            PathBuf::from("/f/exports/bin/org.waywallen.waywallen")
        );
    }

    #[test]
    fn the_web_page_host_is_rexon_s_next_to_the_window() {
        let h = Rexon
            .web_page_host(Path::new("/b/rexon-main-window"))
            .unwrap();
        assert_eq!(h.binary, PathBuf::from("/b/rexon-wallpaper-host"));
        assert_eq!(
            h.argv("/p/index.html"),
            ["/b/rexon-wallpaper-host", "--mode", "web", "/p/index.html"]
        );
    }

    #[test]
    fn version_placeholder_is_the_crate_version() {
        rexon();
        let v = with_placeholders(vec!["Rexon {rexon_version}".into()]);
        assert_eq!(v, vec![format!("Rexon {}", env!("CARGO_PKG_VERSION"))]);
    }

    #[test]
    fn store_items_need_a_store_section() {
        rexon();
        let with = |item: &str| {
            parse(&format!(
                "name = \"x\"\n[stand]\n{item}\n[[step]]\ndo = \"shot\"\n"
            ))
        };
        let s = with("[[stand.store_item]]\nsection = \"conky\"\nid = \"9000001\"\nname = \"W\"\n")
            .unwrap();
        assert_eq!(s.stand.store_items[0].id, "9000001");
        // HD Wallpapers is a store section too.
        let w = with(
            "[[stand.store_item]]\nsection = \"wallpapers\"\nid = \"9000002\"\nname = \"W\"\n",
        )
        .unwrap();
        assert_eq!(
            store_seed_pages(&w.stand.store_items)[0].1[0].category_id,
            299
        );
        let e = with("[[stand.store_item]]\nsection = \"nope\"\nid = \"1\"\nname = \"n\"\n")
            .unwrap_err();
        assert!(e.contains("section"), "{e}");
    }

    #[test]
    fn a_store_card_s_picture_files_are_its_preview_candidates() {
        let root = std::env::temp_dir().join(format!("rexon-robot-pics-{}", std::process::id()));
        let cache_root = root.join("cache").to_string_lossy().into_owned();
        let home = root.join("home").to_string_lossy().into_owned();
        let dir = rexon_core::appearance_cache::cache_dir_in(Some(&cache_root), &home);
        let mut db = rexon_core::appearance_cache::LiveCache::open_dir(&dir);
        let small = "https://images.pling.com/cache/770x540-4/img/00/00/74/44/54/2153877/01.jpg";
        let item = rexon_core::models::ThemeItem {
            id: "2153877".into(),
            name: "Beach wallpaper".into(),
            preview_url: small.into(),
            preview_urls: vec![small.into()],
            ..rexon_core::models::ThemeItem::default()
        };
        db.put_item(&item);
        let files = store_picture_files(&cache_root, &home, "2153877");
        let name = |u: &str| {
            format!(
                "{dir}/ocs_previews/{}",
                rexon_core::ocs::preview_cache_name(u)
            )
        };
        assert_eq!(
            files,
            vec![
                PathBuf::from(name(small)),
                // The full-size original is the last spare.
                PathBuf::from(name(&rexon_core::ocs::full_preview_url(small))),
            ]
        );
        assert!(store_picture_files(&cache_root, &home, "no-such-item").is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn requests_and_their_answers() {
        let req = pb::Request::decode(wallpaper_apply(7, "3999999001").as_slice()).unwrap();
        assert_eq!(req.request_id, 7);
        let Some(pb::request::Payload::WallpaperApply(a)) = req.payload else {
            panic!("not an apply")
        };
        assert_eq!(
            a.wallpaper,
            Some(pb::wallpaper_apply_request::Wallpaper::ExternalId(
                "3999999001".into()
            ))
        );
        assert!(matches!(
            pb::Request::decode(library_auto_detect(1).as_slice())
                .unwrap()
                .payload,
            Some(pb::request::Payload::LibraryAutoDetect(_))
        ));
        assert!(matches!(
            pb::Request::decode(wallpaper_scan(2).as_slice())
                .unwrap()
                .payload,
            Some(pb::request::Payload::WallpaperScan(_))
        ));

        let frame = |id: u64, status: pb::Status, msg: &str, payload| {
            pb::ServerFrame {
                kind: Some(pb::server_frame::Kind::Response(pb::Response {
                    request_id: id,
                    status: status as i32,
                    message: msg.into(),
                    payload,
                    ..Default::default()
                })),
            }
            .encode_to_vec()
        };
        let applied = |ids: Vec<u64>| {
            Some(pb::response::Payload::WallpaperApply(
                pb::WallpaperApplyResponse {
                    name: "click test".into(),
                    wp_type: "web".into(),
                    display_ids: ids,
                    ..Default::default()
                },
            ))
        };
        let ok = frame(7, pb::Status::Ok, "", applied(vec![1]));
        assert_eq!(response_of(&ok, 8), None, "another request's answer");
        assert!(response_of(&ok, 7).unwrap().unwrap().contains("1 display"));
        let none = frame(7, pb::Status::Ok, "", applied(vec![]));
        assert!(response_of(&none, 7).unwrap().is_err());
        let err = frame(7, pb::Status::NotFound, "wallpaper not found", None);
        assert_eq!(
            response_of(&err, 7),
            Some(Err("wallpaper not found".to_string()))
        );
    }
}
