//! «Как в дистрибутиве» images (`data/distro-looks/<id>/`) — `.rxn`
//! v5 sets as data: each passes the `rxn_manifest` model, gives the native
//! variants on Plasma, on XFCE and GNOME — what those desktops understand, and
//! the lessons of 25.10 (the `jupiter-hw-support` ban, AUR names only with `aur/`)
//! are written into the manifests themselves.
//!
//! The second half is applying and «Вернуть как было» (`distro_looks`) on a
//! temporary profile: desktop commands are fake programs from their own
//! directory (launched only from there, the process PATH takes no part), the network and
//! packages are fakes. The restore is compared byte for byte with the profile before applying.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rexon_core::rxn_manifest::{
    self, check_publishable, choose_all, license_class, unmet_preconditions, verify_dependency,
    verify_package_change, Accuracy, Choice, DepSource, LicenseClass, Package, PackagePlan,
    PropValues, Session, SOURCES_DIR,
};
use rexon_core::system::PkgFamily;
use serde_json::Value;

const LOOKS: &[&str] = &["garuda-dr460nized", "steamos", "windows-xp", "windows-7"];

fn look_dir(id: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/distro-looks")
        .join(id)
}

fn read_json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn load(id: &str) -> Package {
    let meta = read_json(&look_dir(id).join("manifest.json"));
    rxn_manifest::parse(&meta)
        .unwrap_or_else(|e| panic!("{id}:\n{}", rxn_manifest::errors_text(&e)))
}

fn settings(id: &str) -> Value {
    read_json(&look_dir(id).join("native/plasma-settings.json"))
}

/// An image's own description file, if it has one (`native/plasma-settings.json`,
/// `native/desktop-model.json`).
fn own_json(id: &str, rel: &str) -> Option<Value> {
    let path = look_dir(id).join(rel);
    path.is_file().then(|| read_json(&path))
}

/// Images with a Plasma part (the others are made for GTK desktops).
const PLASMA_LOOKS: &[&str] = &["garuda-dr460nized", "steamos"];

fn session(consumers: &[&str], versions: &[(&str, &str)]) -> Session {
    Session {
        consumers: consumers.iter().map(|s| s.to_string()).collect(),
        versions: versions
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// Session consumers as the matrix will give them (`de_customization` has no
/// `consumer` column yet — here the list is given explicitly).
fn plasma6() -> Session {
    session(
        &[
            "kde-lnf",
            "kde-colors",
            "plasma",
            "aurorae",
            "kvantum",
            "kde-layout",
            "kconfig",
            "kwin",
            "gtk",
        ],
        &[
            ("kde-lnf", "6.8.1"),
            ("kde-layout", "6.8.1"),
            ("plasma", "6.8.1"),
        ],
    )
}

fn plasma5() -> Session {
    session(
        &[
            "kde-lnf",
            "kde-colors",
            "plasma",
            "aurorae",
            "kvantum",
            "kde-layout",
            "kconfig",
            "kwin",
            "gtk",
        ],
        &[
            ("kde-lnf", "5.27.11"),
            ("kde-layout", "5.27.11"),
            ("plasma", "5.27.11"),
        ],
    )
}

fn xfce() -> Session {
    session(&["xfwm4", "gtk", "xfce4-panel"], &[])
}

fn gnome() -> Session {
    session(&["gtk-ssd", "gnome-shell", "gtk"], &[])
}

fn no_gen(_: &str, _: &str) -> Option<Accuracy> {
    None
}

/// Choice by kind: kind → the consumer of the native variant or `None` (refusal).
fn by_kind(pkg: &Package, plan: &PackagePlan) -> BTreeMap<String, Option<String>> {
    pkg.items
        .iter()
        .zip(&plan.choices)
        .map(|(item, c)| {
            let consumer = match c {
                Choice::Native { consumer, .. } => Some(consumer.clone()),
                Choice::Refuse { .. } => None,
                other => panic!("{}: неожиданный выбор {other:?}", item.kind),
            };
            (item.kind.clone(), consumer)
        })
        .collect()
}

fn expect(plan: &BTreeMap<String, Option<String>>, want: &[(&str, Option<&str>)]) {
    for (kind, consumer) in want {
        assert_eq!(
            plan.get(*kind).map(Option::as_deref),
            Some(*consumer),
            "вид {kind}: {plan:?}"
        );
    }
}

/// All paths of the form `sources/<id>/…` in a JSON value.
fn source_paths(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) if s.starts_with("sources/") => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|x| source_paths(x, out)),
        Value::Object(o) => o.values().for_each(|x| source_paths(x, out)),
        _ => {}
    }
}

fn source_id(path: &str) -> &str {
    path.strip_prefix(SOURCES_DIR)
        .and_then(|r| r.strip_prefix('/'))
        .and_then(|r| r.split('/').next())
        .unwrap()
}

// ── common to all images ────────────────────────────────────────────────

#[test]
fn every_look_parses_and_is_v5() {
    for id in LOOKS {
        let pkg = load(id);
        assert_eq!(pkg.id, *id);
        assert_eq!(pkg.source_format, rxn_manifest::V5_FORMAT_VERSION);
        assert!(rxn_manifest::validate(&pkg).is_empty());
    }
}

/// The image's caption dictionaries (`{"en": …, "ru": …}`) know every Rexon language
/// from `po/LINGUAS`: a language added to the window — the image must speak it too,
/// otherwise the «Как в дистрибутиве» card will silently show it in English.
/// The languages are taken from LINGUAS, not from a list in the check, so that a new language is not
/// forgotten here (French was once added by hand).
#[test]
fn text_dictionaries_cover_every_rexon_language() {
    fn walk(v: &Value, at: &str, langs: &[String], missing: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                if m.get("en").is_some_and(Value::is_string)
                    && m.get("ru").is_some_and(Value::is_string)
                {
                    for lang in langs {
                        if !m
                            .get(lang)
                            .and_then(Value::as_str)
                            .is_some_and(|s| !s.trim().is_empty())
                        {
                            missing.push(format!("{at}: нет {lang}"));
                        }
                    }
                }
                for (k, x) in m {
                    walk(x, &format!("{at}/{k}"), langs, missing);
                }
            }
            Value::Array(a) => {
                for (i, x) in a.iter().enumerate() {
                    walk(x, &format!("{at}[{i}]"), langs, missing);
                }
            }
            _ => {}
        }
    }
    let langs = rexon_core::i18n::parse_linguas(rexon_core::i18n::LINGUAS);
    assert!(
        langs.iter().any(|l| l == "ru"),
        "LINGUAS без русского: {langs:?}"
    );
    let mut missing = Vec::new();
    let mut seen = 0;
    for id in LOOKS {
        for rel in ["manifest.json", "native/plasma-settings.json"] {
            let path = look_dir(id).join(rel);
            if !path.is_file() {
                continue;
            }
            seen += 1;
            walk(
                &read_json(&path),
                &format!("{id}/{rel}"),
                &langs,
                &mut missing,
            );
        }
    }
    assert!(seen >= LOOKS.len(), "манифесты образов не найдены");
    assert!(
        missing.is_empty(),
        "словари образов без языков из po/LINGUAS:\n  {}",
        missing.join("\n  ")
    );
}

#[test]
fn texts_in_en_ru_de() {
    for id in LOOKS {
        let pkg = load(id);
        let desc = pkg.description.as_ref().expect("описание");
        for text in [&pkg.name, desc] {
            for lang in ["en", "ru", "de"] {
                assert!(!text.get(lang).trim().is_empty(), "{id}: нет текста {lang}");
            }
            assert_ne!(text.get("ru"), text.get("en"), "{id}: русский не переведён");
            assert_ne!(
                text.get("de"),
                text.get("en"),
                "{id}: немецкий не переведён"
            );
        }
        for item in &pkg.items {
            if let Some(note) = &item.note {
                for lang in ["en", "ru", "de"] {
                    assert!(
                        !note.get(lang).trim().is_empty(),
                        "{id}/{}: пометка без {lang}",
                        item.kind
                    );
                }
            }
        }
    }
}

#[test]
fn own_files_exist_and_sources_are_declared_and_used() {
    for id in LOOKS {
        let pkg = load(id);
        let dir = look_dir(id);
        let mut refs = Vec::new();
        for item in &pkg.items {
            for path in item.native.values().chain(item.substitute.values()) {
                if path.starts_with("sources/") {
                    refs.push(path.clone());
                } else {
                    assert!(dir.join(path).is_file(), "{id}: нет своего файла {path}");
                }
            }
        }
        for rel in ["native/plasma-settings.json", "native/desktop-model.json"] {
            if let Some(v) = own_json(id, rel) {
                source_paths(&v, &mut refs);
            }
        }
        for path in &refs {
            assert!(
                pkg.source(source_id(path)).is_some(),
                "{id}: {path} — источник не объявлен"
            );
        }
        for src in pkg.sources.iter().filter(|s| s.id.is_some()) {
            let sid = src.id.as_deref().unwrap();
            assert!(
                refs.iter().any(|p| source_id(p) == sid),
                "{id}: источник {sid} нигде не используется"
            );
        }
    }
}

#[test]
fn licenses_are_free_and_downloads_are_not_published() {
    for id in LOOKS {
        let pkg = load(id);
        assert_eq!(
            license_class(pkg.license.as_deref()),
            LicenseClass::Free,
            "{id}"
        );
        for src in &pkg.sources {
            assert_eq!(
                license_class(src.license.as_deref()),
                LicenseClass::Free,
                "{id}: {}",
                src.what
            );
        }
        // The image is not published to the Workshop: it downloads others' files from
        // the original source. There must be no other reasons (licenses).
        let errs = check_publishable(&pkg);
        let fetched: Vec<String> = pkg
            .sources
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_fetched())
            .map(|(i, _)| format!("sources[{i}]"))
            .collect();
        assert!(!fetched.is_empty(), "{id}");
        assert_eq!(
            errs.iter().map(|e| e.field.clone()).collect::<Vec<_>>(),
            fetched,
            "{id}"
        );
    }
}

#[test]
fn aur_names_are_bare_and_installed_with_prefix() {
    for id in LOOKS {
        let pkg = load(id);
        for dep in &pkg.requires.packages {
            for (key, names) in &dep.names {
                for n in names.as_array().into_iter().flatten() {
                    let n = n.as_str().unwrap();
                    assert!(
                        !n.contains('/'),
                        "{id}/{}: имя {key}={n} — префикс ставит Rexon сам",
                        dep.role
                    );
                }
            }
            if dep.source == DepSource::Aur {
                assert!(
                    !dep.required,
                    "{id}/{}: AUR не может быть обязательным",
                    dep.role
                );
                assert!(!dep.source.installs_automatically());
                let names = dep.install_names(PkgFamily::Arch).expect("имена AUR");
                assert!(
                    !names.is_empty() && names.iter().all(|n| n.starts_with("aur/")),
                    "{names:?}"
                );
                assert_eq!(dep.install_names(PkgFamily::Fedora), None);
            }
            if dep.fallback.contains(&DepSource::Aur) {
                // The AUR fallback: the element is optional too, and it is not installed by itself.
                assert!(
                    !dep.required,
                    "{id}/{}: запасной AUR не может быть обязательным",
                    dep.role
                );
                let r = dep
                    .resolve(PkgFamily::Arch, &|_| false)
                    .expect("на чистом Arch — AUR");
                assert_eq!(r.source, DepSource::Aur);
                assert!(!r.installs_automatically());
                assert!(
                    r.install_names().iter().all(|n| n.starts_with("aur/")),
                    "{r:?}"
                );
            }
        }
    }
}

#[test]
fn garuda_beautyline_repo_first_then_aur() {
    let pkg = load("garuda-dr460nized");
    let dep = pkg
        .requires
        .packages
        .iter()
        .find(|d| d.role == "icons-beautyline")
        .unwrap();
    // CachyOS: it is in the repository — installed from there, by itself.
    let cachy = dep
        .resolve(PkgFamily::Arch, &|n| n == "beautyline")
        .unwrap();
    assert_eq!(
        (cachy.source, cachy.install_names()),
        (DepSource::Repo, vec!["beautyline".to_string()])
    );
    assert!(cachy.installs_automatically());
    // Plain Arch: AUR only — with the prefix, without auto-install.
    let arch = dep.resolve(PkgFamily::Arch, &|_| false).unwrap();
    assert_eq!(arch.install_names(), ["aur/beautyline"]);
    assert!(!arch.installs_automatically());
    // Outside Arch there is no package.
    assert_eq!(dep.resolve(PkgFamily::Fedora, &|_| true), None);
}

#[test]
fn nothing_of_the_distro_system_is_taken() {
    let banned = [
        "garuda-common-settings",
        "garuda-fish-config",
        "garuda-dr460nized",
        "plasma-login-manager",
        "jupiter-hw-support",
        "gamescope-session-cachyos",
        "steamdeck-kde-presets",
    ];
    for id in LOOKS {
        let pkg = load(id);
        for dep in &pkg.requires.packages {
            for names in dep.names.values() {
                for n in names.as_array().into_iter().flatten() {
                    assert!(
                        !banned.contains(&n.as_str().unwrap()),
                        "{id}: {n} ставить нельзя"
                    );
                }
            }
        }
        let Some(s) = own_json(id, "native/plasma-settings.json") else {
            continue;
        };
        let text = s["kconfig"].to_string();
        for bad in [
            "RepeatDelay",
            "Autolock",
            "SingleClick",
            "environment.d",
            "Round-Corners",
            "Xwayland",
            "fish",
        ] {
            assert!(!text.contains(bad), "{id}: в ключах есть {bad}");
        }
        for k in s["kconfig"].as_array().unwrap() {
            let file = k["file"].as_str().unwrap();
            let group = k["group"][0].as_str().unwrap();
            assert!(
                !(file == "kcminputrc" && group == "Keyboard"),
                "{id}: клавиатура — поведение"
            );
            assert!(
                !(file == "kscreenlockerrc" && group == "Daemon"),
                "{id}: автоблокировка — поведение"
            );
            assert!(
                !file.contains('/'),
                "{id}: ключи пишутся только в файлы настроек KDE"
            );
        }
    }
}

// ── «Windows XP/7 style» ────────────────────────────────────────────────

/// Rexon ships no Microsoft logos (the owner's condition of 24.11.2026): the
/// «Windows XP/7 style» looks only download community sets on the person's
/// machine. Nowhere in our tree (data, code, packaging, translations) is there a
/// menu-button icon, a distributor logo, a Start orb or Windows wallpapers and
/// fonts; the images themselves are JSON only.
#[test]
fn no_windows_logos_in_rexon_tree() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let banned = |name: &str| {
        let n = name.to_ascii_lowercase();
        n.starts_with("start-here")
            || n.starts_with("distributor-logo")
            || n.contains("orb.png")
            || n == "orbs"
            || n.contains("windows-logo")
            || n.contains("windows_logo")
            || n.contains("winflag")
            || n.starts_with("bliss.")
            || n.starts_with("tahoma")
            || n.starts_with("segoe")
    };
    let mut found = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            // Build output, VCS and tool state are not our tree.
            if name.starts_with('.') || name.starts_with("target") {
                continue;
            }
            if banned(&name) {
                found.push(e.path().display().to_string());
            }
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                stack.push(e.path());
            }
        }
    }
    assert!(
        found.is_empty(),
        "логотипы/шрифты/обои Microsoft в дереве Rexon: {found:?}"
    );
    for id in ["windows-xp", "windows-7"] {
        let mut files = Vec::new();
        let mut stack = vec![look_dir(id)];
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(&dir).unwrap().flatten() {
                if e.path().is_dir() {
                    stack.push(e.path());
                } else {
                    files.push(e.path());
                }
            }
        }
        assert!(!files.is_empty());
        for f in files {
            assert_eq!(
                f.extension().and_then(|x| x.to_str()),
                Some("json"),
                "{id}: в образе не только описания: {}",
                f.display()
            );
        }
    }
}

/// What is taken from the community themes is declared in the image itself:
/// only the GTK, Metacity and xfwm4 parts (never the Cinnamon/GNOME Shell/Unity
/// parts with the menu logo and orbs); the icon archive's install script and
/// prebuilt cache are dropped; no wallpaper, fonts or shell theme.
#[test]
fn windows_looks_declare_only_theme_parts() {
    for id in ["windows-xp", "windows-7"] {
        let pkg = load(id);
        let kinds: Vec<&str> = pkg.items.iter().map(|i| i.kind.as_str()).collect();
        for bad in ["wallpaper", "fonts", "shell-theme", "global-look"] {
            assert!(!kinds.contains(&bad), "{id}: {bad}");
        }
        let model = own_json(id, "native/desktop-model.json").expect("модель");
        let copy: Vec<&str> = model["copy_only"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert!(!copy.is_empty(), "{id}");
        for c in &copy {
            let part = c.rsplit('/').next().unwrap();
            assert!(
                part == "index.theme"
                    || part.starts_with("gtk-")
                    || part == "metacity-1"
                    || part == "xfwm4",
                "{id}: {c}"
            );
        }
        // Every theme path is covered by copy_only (otherwise it is copied whole).
        for item in pkg
            .items
            .iter()
            .filter(|i| matches!(i.kind.as_str(), "gtk-theme" | "window-decoration"))
        {
            for path in item.native.values() {
                assert!(
                    copy.iter().any(|c| c.starts_with(&format!("{path}/"))),
                    "{id}: {path} копируется целиком"
                );
            }
        }
    }
    let model = own_json("windows-7", "native/desktop-model.json").unwrap();
    let exclude = model["exclude"].to_string();
    for junk in ["icon-theme.cache", "install.sh", "PKGBUILD"] {
        assert!(exclude.contains(junk), "{junk}");
    }
}

// ── Garuda ──────────────────────────────────────────────────────────────

#[test]
fn garuda_plasma_is_all_native() {
    let pkg = load("garuda-dr460nized");
    let plan = choose_all(&pkg, &plasma6(), &no_gen);
    assert!(plan.installable());
    assert!(plan.skipped().is_empty(), "{:?}", plan.skipped());
    expect(
        &by_kind(&pkg, &plan),
        &[
            ("global-look", Some("kde-lnf")),
            ("palette", Some("kde-colors")),
            ("window-decoration", Some("aurorae")),
            ("shell-theme", Some("plasma")),
            ("qt-style", Some("kvantum")),
            ("gtk-theme", Some("gtk")),
            ("icons", Some("freedesktop")),
            ("cursors", Some("freedesktop")),
            ("fonts", Some("freedesktop")),
            ("wallpaper", Some("any")),
            ("panel-layout", Some("kde-layout")),
            ("behaviour", Some("kconfig")),
        ],
    );
    // The GNOME Shell theme is not for Plasma: user-theme is not needed here.
    assert!(!pkg
        .deps_for_choice("shell-theme", "plasma")
        .iter()
        .any(|d| d.role == "user-theme"));
}

#[test]
fn garuda_plasma5_skips_plasma6_parts() {
    let pkg = load("garuda-dr460nized");
    let plan = choose_all(&pkg, &plasma5(), &no_gen);
    assert!(plan.installable());
    expect(
        &by_kind(&pkg, &plan),
        &[
            ("global-look", None),
            ("panel-layout", None),
            ("shell-theme", None),
            ("palette", Some("kde-colors")),
        ],
    );
}

#[test]
fn garuda_on_xfce_and_gnome() {
    let pkg = load("garuda-dr460nized");
    let plan = choose_all(&pkg, &xfce(), &no_gen);
    assert!(plan.installable(), "обязательные части есть и на XFCE");
    expect(
        &by_kind(&pkg, &plan),
        &[
            ("window-decoration", Some("xfwm4")),
            ("gtk-theme", Some("gtk")),
            ("icons", Some("freedesktop")),
            ("cursors", Some("freedesktop")),
            ("wallpaper", Some("any")),
            ("global-look", None),
            ("palette", None),
            ("shell-theme", None),
            ("qt-style", None),
            ("panel-layout", None),
            ("behaviour", None),
        ],
    );

    let plan = choose_all(&pkg, &gnome(), &no_gen);
    assert!(plan.installable());
    expect(
        &by_kind(&pkg, &plan),
        &[
            ("window-decoration", Some("gtk-ssd")),
            ("shell-theme", Some("gnome-shell")),
            ("gtk-theme", Some("gtk")),
            ("global-look", None),
            ("panel-layout", None),
        ],
    );
    let deps = pkg.deps_for_choice("shell-theme", "gnome-shell");
    let ut = deps
        .iter()
        .find(|d| d.role == "user-theme")
        .expect("user-theme для темы оболочки");
    assert_eq!(ut.source, DepSource::GnomeExtensions);
}

#[test]
fn garuda_forbids_appearing_system_parts_but_keeps_what_was_there() {
    let pkg = load("garuda-dr460nized");
    for bad in [
        "garuda-common-settings",
        "garuda-fish-config",
        "garuda-dr460nized",
        "plasma-login-manager",
    ] {
        assert!(
            pkg.requires.forbid.iter().any(|f| f == bad),
            "{bad} — запрет на весь пакет"
        );
    }
    let none = |_: &str| None;
    let plm = |n: &str| (n == "plasma-login-manager").then(|| n.to_string());
    // The person's login screen is already on Plasma Login Manager — the image is installed.
    assert!(verify_package_change(&pkg, &plm, &plm).is_ok());
    // The installation pulled it in — refusal and rollback.
    assert!(verify_package_change(&pkg, &none, &plm).is_err());
}

#[test]
fn plasma_looks_refuse_forked_libplasma() {
    for id in PLASMA_LOOKS {
        let pkg = load(id);
        let stock = |n: &str| (n == "libplasma").then(|| n.to_string());
        assert!(unmet_preconditions(&pkg, &stock).is_empty(), "{id}");
        let none = |_: &str| None;
        assert!(
            unmet_preconditions(&pkg, &none).is_empty(),
            "{id}: без Plasma условие не мешает"
        );
        let fork = |n: &str| (n == "libplasma").then(|| "aeroshell-libplasma-git".to_string());
        let unmet = unmet_preconditions(&pkg, &fork);
        assert_eq!(unmet.len(), 1, "{id}");
        assert!(unmet[0].text("en").contains("AeroShell"));
        assert!(unmet[0].text("ru").contains("форком"));
        assert!(unmet[0].text("de").contains("Fork"));
    }
}

#[test]
fn garuda_plasma_settings_edits_layout_scripts() {
    let s = settings("garuda-dr460nized");
    assert_eq!(s["schema"], "kde-settings/1");
    let edits = s["edits"].to_string();
    assert!(
        edits.contains("RepeatDelay"),
        "повтор клавиш вычёркивается из скриптов раскладки"
    );
    assert!(edits.contains("${CONFIG}/panel-colorizer/presets/"));
    for app in [
        "garuda-toolbox.desktop",
        "snapper-tools.desktop",
        "octopi.desktop",
    ] {
        assert!(edits.contains(app), "ярлык {app} убирается из дока");
    }
    // Panel Colorizer presets go into the user's directory, not into a foreign package.
    for f in s["files"].as_array().unwrap() {
        let to = f["to"].as_str().unwrap();
        assert!(
            to.starts_with("${CONFIG}/") || to.starts_with("${DATA}/"),
            "{to}: только домашняя папка"
        );
    }
}

// ── SteamOS ─────────────────────────────────────────────────────────────

#[test]
fn steamos_plasma_is_all_native() {
    let pkg = load("steamos");
    let plan = choose_all(&pkg, &plasma6(), &no_gen);
    assert!(plan.installable());
    assert!(plan.skipped().is_empty(), "{:?}", plan.skipped());
    expect(
        &by_kind(&pkg, &plan),
        &[
            ("global-look", Some("kde-lnf")),
            ("palette", Some("kde-colors")),
            ("shell-theme", Some("plasma")),
            ("gtk-theme", Some("gtk")),
            ("icons", Some("freedesktop")),
            ("cursors", Some("freedesktop")),
            ("behaviour", Some("kconfig")),
            ("game-session", Some("freedesktop")),
        ],
    );
}

#[test]
fn steamos_on_xfce_and_gnome_keeps_gtk_icons_and_game_mode() {
    let pkg = load("steamos");
    for s in [xfce(), gnome()] {
        let plan = choose_all(&pkg, &s, &no_gen);
        assert!(plan.installable());
        expect(
            &by_kind(&pkg, &plan),
            &[
                ("gtk-theme", Some("gtk")),
                ("icons", Some("freedesktop")),
                ("game-session", Some("freedesktop")),
                ("global-look", None),
                ("palette", None),
                ("shell-theme", None),
                ("behaviour", None),
            ],
        );
    }
}

#[test]
fn steamos_game_mode_forbids_jupiter_hw_support() {
    let pkg = load("steamos");
    let gs = pkg
        .items
        .iter()
        .find(|i| i.kind == "game-session")
        .expect("игровой режим");
    assert!(!gs.required, "игровой режим — по желанию");
    assert!(gs
        .note
        .as_ref()
        .is_some_and(|n| n.get("en").contains("two graphics cards")));
    assert!(gs
        .note
        .as_ref()
        .unwrap()
        .get("ru")
        .contains("двумя видеокартами"));

    let deps = pkg.deps_for("game-session");
    let aur = deps
        .iter()
        .find(|d| d.source == DepSource::Aur)
        .expect("сеанс из AUR");
    assert!(aur.forbid.iter().any(|f| f == "jupiter-hw-support"));
    assert_eq!(
        aur.install_names(PkgFamily::Arch).unwrap(),
        [
            "aur/gamescope-session-git",
            "aur/gamescope-session-steam-git"
        ]
    );

    let r = aur
        .resolve(PkgFamily::Arch, &|_| true)
        .expect("источник AUR");
    assert_eq!(r.source, DepSource::Aur);
    // Exactly what was asked for got installed — fine.
    let asked = ["gamescope-session-git", "gamescope-session-steam-git"];
    let before = |_: &str| None;
    let clean = |n: &str| asked.contains(&n).then(|| n.to_string());
    assert!(verify_dependency(aur, &r, &before, &clean).is_ok());
    // jupiter-hw-support was pulled in — refusal.
    let pulled = |n: &str| (asked.contains(&n) || n == "jupiter-hw-support").then(|| n.to_string());
    assert!(verify_dependency(aur, &r, &before, &pulled).is_err());
    // Replacement by a provider from the CachyOS repository — refusal.
    let swapped = |n: &str| match n {
        "gamescope-session-steam-git" => Some("gamescope-session-cachyos".to_string()),
        n if asked.contains(&n) => Some(n.to_string()),
        _ => None,
    };
    assert!(verify_dependency(aur, &r, &before, &swapped).is_err());

    let s = settings("steamos");
    assert_eq!(s["game_session"]["autologin"], false);
    assert_eq!(s["game_session"]["autostart_steam"], false);
}

#[test]
fn steamos_variants_match_property_and_skip_logos() {
    let pkg = load("steamos");
    let prop = pkg.property("variant").expect("свойство variant");
    let s = settings("steamos");
    let variants = s["variants"].as_object().unwrap();
    assert_eq!(
        variants.keys().map(String::as_str).collect::<Vec<_>>(),
        prop.option_values()
    );
    assert!(variants.contains_key(prop.default.as_str().unwrap()));
    // Variant captions — in three languages.
    for o in &prop.options {
        for lang in ["en", "ru", "de"] {
            assert_ne!(
                o.label(lang),
                o.value(),
                "вариант {} без подписи {lang}",
                o.value()
            );
        }
    }
    assert_ne!(prop.options[1].label("ru"), prop.options[1].label("en"));
    // VGUI: the KDE_Classic cursor needs its own dependency — and only it.
    let role = variants["vgui"]["needs_role"].as_str().unwrap();
    let dep = pkg
        .requires
        .packages
        .iter()
        .find(|d| d.role == role)
        .expect("зависимость курсора");
    assert_eq!(dep.when.get("variant"), Some(&serde_json::json!("vgui")));
    let roles = |values: &PropValues| {
        pkg.deps_for_choice_with("behaviour", "kconfig", values)
            .iter()
            .map(|d| d.role.clone())
            .collect::<Vec<_>>()
    };
    let vgui = PropValues::from([("variant".to_string(), serde_json::json!("vgui"))]);
    let vapor = PropValues::from([("variant".to_string(), serde_json::json!("vapor"))]);
    assert!(roles(&vgui).contains(&role.to_string()));
    assert!(!roles(&vapor).contains(&role.to_string()));
    assert!(
        !roles(&PropValues::new()).contains(&role.to_string()),
        "по умолчанию — Vapor"
    );
    assert!(!pkg
        .deps_for_choice("behaviour", "kconfig")
        .iter()
        .any(|d| d.role == role));
    // Steam Deck logos and wallpapers are not taken (a Valve trademark).
    let exclude = s["exclude"].to_string();
    for p in [
        "wallpapers",
        "com.valve.vapor.deck.desktop",
        "contents/splash",
        "usr/share/icons",
    ] {
        assert!(exclude.contains(p), "{p} должен быть исключён");
    }
    assert!(!pkg
        .items
        .iter()
        .any(|i| i.kind == "wallpaper" || i.kind == "session-splash"));
}

// ── applying and «Вернуть как было» ─────────────────────────────────────

mod apply {
    use super::*;
    use rexon_core::distro_looks::{
        self as dl, FetchJob, Machine, Prepared, Probes, Request, Target,
    };
    use rexon_core::gnome_ext_section as gext;
    use rexon_core::gnome_shell_ext as gse;
    use rexon_core::install_plan::{no_sync_env, Ctx};
    use rexon_core::utils::RunReport;
    use std::cell::RefCell;
    use std::collections::BTreeSet;

    /// Fake desktop programs: they write the call to a log and imitate
    /// writing settings into profile files (the restore is checked against them).
    const FAKES: &[(&str, &str)] = &[
        (
            "kwriteconfig6",
            r#"f=""; g=""; k=""; while [ $# -gt 1 ]; do case "$1" in --file) f="$2"; shift 2;; --group) g="$g[$2]"; shift 2;; --key) k="$2"; shift 2;; *) shift;; esac; done
case "$f" in /*) ;; *) f="$HOME/.config/$f";; esac
mkdir -p "$(dirname "$f")"; printf '%s\n%s=%s\n' "$g" "$k" "$1" >> "$f""#,
        ),
        // Like the real one: a bare file name is under `~/.config`.
        ("dbus-send", "exit 0"),
        (
            "plasma-apply-lookandfeel",
            r#"mkdir -p "$HOME/.config"; printf '[KDE]\nLookAndFeelPackage=%s\n' "$2" >> "$HOME/.config/kdeglobals"; [ "$3" = "--resetLayout" ] && echo layout >> "$HOME/.config/plasma-org.kde.plasma.desktop-appletsrc"; exit 0"#,
        ),
        (
            "plasma-apply-colorscheme",
            r#"printf '[General]\nColorScheme=%s\n' "$1" >> "$HOME/.config/kdeglobals""#,
        ),
        (
            "plasma-apply-desktoptheme",
            r#"printf '[Theme]\nname=%s\n' "$1" >> "$HOME/.config/plasmarc""#,
        ),
        (
            "plasma-apply-cursortheme",
            r#"printf '[Mouse]\ncursorTheme=%s\n' "$1" >> "$HOME/.config/kcminputrc""#,
        ),
        ("qdbus", "exit 0"),
        ("fc-cache", "exit 0"),
        (
            "xfconf-query",
            r#"c=""; p=""; v=""; set_=0; reset=0; while [ $# -gt 0 ]; do case "$1" in -c) c="$2"; shift 2;; -p) p="$2"; shift 2;; -s) v="$2"; set_=1; shift 2;; -t) shift 2;; -r) reset=1; shift;; *) shift;; esac; done
d="$HOME/.xfstore/$c$p"; if [ $reset = 1 ]; then rm -f "$d"; x="$(dirname "$d")"; while [ "$x" != "$HOME" ] && rmdir "$x" 2>/dev/null; do x="$(dirname "$x")"; done; elif [ $set_ = 1 ]; then mkdir -p "$(dirname "$d")"; printf '%s' "$v" > "$d"; else [ -f "$d" ] && cat "$d" && echo; fi"#,
        ),
        // Like the real one: schema default values (`GSETTINGS_BACKEND=memory`)
        // and reset; a quoted string is stored by GVariant without the quotes.
        (
            "gsettings",
            r#"d="$HOME/.gsstore/$2/$3"; case "$1" in set) v="$4"; case "$v" in \'*\') v="${v#\'}"; v="${v%\'}";; esac; mkdir -p "$(dirname "$d")"; printf '%s' "$v" > "$d";; get) if [ "$GSETTINGS_BACKEND" != memory ] && [ -f "$d" ]; then printf "'%s'\n" "$(cat "$d")"; else echo "'(default)'"; fi;; reset) rm -f "$d"; rmdir "$(dirname "$d")" "$HOME/.gsstore" 2>/dev/null; true;; esac"#,
        ),
        (
            "env",
            r#"while [ $# -gt 0 ]; do case "$1" in *=*) export "$1"; shift;; *) break;; esac; done; exec "$@""#,
        ),
        ("sh", r#"exec /bin/sh "$@""#),
        // MATE panel: the dconf branch is one file; the layout writes its name into it.
        (
            "dconf",
            r#"f="$HOME/.dconfstore/mate-panel.txt"; case "$1" in dump) [ -f "$f" ] && cat "$f"; true;; load) mkdir -p "$(dirname "$f")"; cat > "$f";; *) true;; esac"#,
        ),
        (
            "mate-panel",
            r#"[ "$1" = "--layout" ] && { mkdir -p "$HOME/.dconfstore"; printf 'layout=%s\n' "$2" > "$HOME/.dconfstore/mate-panel.txt"; }; true"#,
        ),
        // Compiz: 3D is there, the processes are "alive", a detached launch is only
        // recorded — the stand does not touch the live desktop under any outcome.
        (
            "glxinfo",
            r#"printf 'direct rendering: Yes
OpenGL renderer string: AMD Radeon 780M
'"#,
        ),
        ("setsid", "true"),
        ("pgrep", "true"),
        ("sleep", "true"),
        // The Compiz autostart on XFCE is placed as a copy of the shortcut.
        ("cp", r#"exec /bin/cp "$@""#),
        (
            "kvantummanager",
            r#"[ "$1" = "--set" ] && { mkdir -p "$HOME/.config/Kvantum"; printf '[General]\ntheme=%s\n' "$2" > "$HOME/.config/Kvantum/kvantum.kvconfig"; }; true"#,
        ),
    ];

    /// The stand's "system" shortcuts: by path, as in `/usr/share/applications`.
    const DESKTOPS: &[&str] = &[
        "mate-terminal.desktop",
        "firefox.desktop",
        "caja-browser.desktop",
        "matecc.desktop",
        "thunar.desktop",
        "xfce4-terminal.desktop",
        "nemo.desktop",
    ];

    struct Bench {
        root: PathBuf,
        home: PathBuf,
        bin: PathBuf,
        log: PathBuf,
        /// The machine has no AUR helper (yay, paru).
        no_aur_helper: std::cell::Cell<bool>,
    }

    impl Bench {
        fn new(tag: &str) -> Bench {
            let root =
                std::env::temp_dir().join(format!("rexon-looks-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let home = root.join("home");
            let bin = root.join("bin");
            std::fs::create_dir_all(&home).unwrap();
            std::fs::create_dir_all(&bin).unwrap();
            for (name, body) in FAKES {
                let p = bin.join(name);
                std::fs::write(
                    &p,
                    format!("#!/bin/sh\necho \"{name} $*\" >> \"$LOG\"\n{body}\n"),
                )
                .unwrap();
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            let log = root.join("calls.log");
            Bench {
                root,
                home,
                bin,
                log,
                no_aur_helper: std::cell::Cell::new(false),
            }
        }

        fn target(&self, de: &str) -> Target {
            let h = self.home.to_string_lossy().into_owned();
            Target {
                de: de.into(),
                session: dl::session_for(de, BTreeMap::new()),
                family: PkgFamily::Arch,
                config: format!("{h}/.config"),
                data: format!("{h}/.local/share"),
                cache: format!("{h}/.cache"),
                home: h,
                lang: "en".into(),
                wayland: false,
                cursor_size: None,
                aur_helper: (!self.no_aur_helper.get()).then(|| "yay".into()),
            }
        }

        /// Launch ONLY from our own fake programs directory.
        fn run(&self, argv: &[String], missing: &RefCell<Vec<String>>) -> RunReport {
            let exe = self.bin.join(&argv[0]);
            if argv[0].contains('/') || !exe.is_file() {
                missing.borrow_mut().push(argv.join(" "));
                return RunReport {
                    returncode: Some(127),
                    ..Default::default()
                };
            }
            let out = std::process::Command::new(&exe)
                .args(&argv[1..])
                .env_clear()
                .env("PATH", format!("{}:/usr/bin:/bin", self.bin.display()))
                .env("HOME", &self.home)
                .env("LOG", &self.log)
                .output()
                .unwrap();
            RunReport {
                returncode: out.status.code(),
                stdout: out.stdout,
                stderr: out.stderr,
                ..Default::default()
            }
        }

        fn calls(&self) -> String {
            std::fs::read_to_string(&self.log).unwrap_or_default()
        }

        /// The profile byte for byte, without the Rexon directories (log, cache).
        fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
            fn walk(dir: &Path, root: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
                let Ok(rd) = std::fs::read_dir(dir) else {
                    return;
                };
                for e in rd.flatten() {
                    let p = e.path();
                    let rel = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
                    if rel == ".config/rexon" || rel == ".cache" {
                        continue;
                    }
                    let md = std::fs::symlink_metadata(&p).unwrap();
                    if md.is_dir() {
                        out.insert(format!("{rel}/"), Vec::new());
                        walk(&p, root, out);
                    } else if md.file_type().is_symlink() {
                        out.insert(
                            rel,
                            std::fs::read_link(&p)
                                .unwrap()
                                .to_string_lossy()
                                .as_bytes()
                                .to_vec(),
                        );
                    } else {
                        out.insert(rel, std::fs::read(&p).unwrap());
                    }
                }
            }
            let mut out = BTreeMap::new();
            walk(&self.home, &self.home, &mut out);
            out
        }

        /// Replace one of the stand's fake programs.
        fn fake(&self, name: &str, body: &str) {
            let p = self.bin.join(name);
            std::fs::write(
                &p,
                format!("#!/bin/sh\necho \"{name} $*\" >> \"$LOG\"\n{body}\n"),
            )
            .unwrap();
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        fn put(&self, rel: &str, text: &str) {
            let p = self.home.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// A file with mode 755, as theme repositories keep their pictures.
    fn write_exec(path: &Path, text: &str) {
        use std::os::unix::fs::PermissionsExt;
        write(path, text);
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Fake download: the files the images need, and the pin marker.
    fn fake_fetch(job: &FetchJob) -> Result<(), String> {
        let d = &job.dir;
        match job.id.as_str() {
            "valve" => {
                for lnf in [
                    "com.valve.vapor.desktop",
                    "com.valve.vgui.desktop",
                    "com.valve.vapor.deck.desktop",
                ] {
                    let base = d.join("usr/share/plasma/look-and-feel").join(lnf);
                    write(&base.join("metadata.json"), "{}");
                    write(
                        &base.join("contents/defaults"),
                        "[kdeglobals][General]\nColorScheme=Vapor\n",
                    );
                    write(&base.join("contents/splash/Splash.qml"), "import QtQuick\n");
                }
                write(
                    &d.join("usr/share/color-schemes/Vapor.colors"),
                    "[General]\nName=Vapor\n",
                );
                write(
                    &d.join("usr/share/color-schemes/VGUI.colors"),
                    "[General]\nName=VGUI\n",
                );
                write(
                    &d.join("usr/share/plasma/desktoptheme/Vapor/metadata.json"),
                    "{}",
                );
                write(&d.join("usr/share/themes/Vapor/gtk-3.0/gtk.css"), "* {}\n");
                write(&d.join("usr/share/wallpapers/deck.png"), "png");
            }
            "sweet-gtk" => {
                write(
                    &d.join("Sweet-Dark/index.theme"),
                    "[Desktop Entry]\nName=Sweet-Dark\n",
                );
                write(&d.join("Sweet-Dark/gtk-3.0/gtk.css"), "* {}\n");
                write(&d.join("Sweet-Dark/xfwm4/themerc"), "x=1\n");
            }
            "sweet" => {
                write(
                    &d.join("kde/cursors/Sweet-cursors/index.theme"),
                    "[Icon Theme]\nName=Sweet-cursors\n",
                );
                write(&d.join("kde/cursors/Sweet-cursors/cursors/left_ptr"), "cur");
                std::os::unix::fs::symlink(
                    "left_ptr",
                    d.join("kde/cursors/Sweet-cursors/cursors/default"),
                )
                .unwrap();
                write(&d.join("kde/colorschemes/Sweet.colors"), "[General]\n");
                write(
                    &d.join("kde/aurorae/Sweet-Dark/Sweet-Darkrc"),
                    "[General]\n",
                );
            }
            "garuda" => {
                write(
                    &d.join("usr/share/wallpapers/Maldrakor/contents/images/3840x1920.jpg"),
                    "jpg",
                );
                write(
                    &d.join("usr/share/wallpapers/Maldrakor/metadata.json"),
                    "{}",
                );
                // Panel Colorizer presets: copied when the applet is on the
                // system or built from AUR (the role `panel-colorizer`).
                for preset in [
                    "Dr460nized Dock",
                    "Dr460nized Top Panel",
                    "Dr460nized Top Panel Interaction",
                ] {
                    write(
                        &d.join("usr/share/plasma/plasmoids/luisbocanegra.panel.colorizer/contents/ui/presets")
                            .join(preset)
                            .join("settings.json"),
                        "{}",
                    );
                }
                let lnf = d.join("usr/share/plasma/look-and-feel/Dr460nized");
                write(&lnf.join("metadata.json"), "{}");
                write(
                    &lnf.join("contents/defaults"),
                    "[kdeglobals][General]\nColorScheme=Sweet\n",
                );
                write(
                    &lnf.join("contents/layouts/org.kde.plasma.desktop-layout.js"),
                    "loadTemplate(\"org.garuda.desktop.defaultPanel\")\nkbd.writeEntry('RepeatDelay', 250);\n",
                );
                write(
                    &d.join("usr/share/plasma/desktoptheme/Dr460nized/metadata.json"),
                    "{}",
                );
                write(
                    &d.join("usr/share/Kvantum/Dr460nized/Dr460nized.kvconfig"),
                    "[%General]\n",
                );
                let lt = d.join("usr/share/plasma/layout-templates");
                write(
                    &lt.join("org.garuda.desktop.defaultPanel/contents/layout.js"),
                    "var w = panel.addWidget(\"org.kde.windowtitle\");\nw.writeConfig(\"a\", 1);\npanel.addWidget(\"org.kde.plasma.kickoff\");\n",
                );
                write(
                    &lt.join("org.garuda.desktop.defaultDock/contents/layout.js"),
                    "tasks.writeConfig(\"launchers\", \"applications:garuda-toolbox.desktop,preferred://browser\")\n",
                );
                write(
                    &lt.join("org.garuda.desktop.defaultPanel/metadata.json"),
                    "{}",
                );
                write(
                    &lt.join("org.garuda.desktop.defaultDock/metadata.json"),
                    "{}",
                );
                write(
                    &d.join("usr/share/aurorae/themes/Sweet-Dark/Sweet-Darkrc-dr460nized"),
                    "[General]\nGaruda=1\n",
                );
            }
            // The community themes as their repositories keep them: every file with
            // the executable bit, Cinnamon/GNOME Shell parts with the menu logo
            // (`menu.png`, `orbs/`), the authors' own `start-here` in the icons.
            "xp-theme" => {
                for variant in ["Windows XP Luna", "Windows XP Royale"] {
                    let t = d.join(variant);
                    write(
                        &t.join("index.theme"),
                        &format!("[Desktop Entry]\nName={variant}\n"),
                    );
                    write_exec(
                        &t.join("gtk-2.0/gtkrc"),
                        "gtk-color-scheme = \"bg:#ece9d8\"\n",
                    );
                    write_exec(&t.join("gtk-3.0/gtk.css"), "* {}\n");
                    write(&t.join("gtk-3.20/gtk.css"), "* {}\n");
                    write(&t.join("gtk-4.0/gtk.css"), "* {}\n");
                    write_exec(
                        &t.join("metacity-1/metacity-theme-3.xml"),
                        "<metacity_theme/>\n",
                    );
                    write_exec(&t.join("xfwm4/themerc"), "x=1\n");
                    write_exec(&t.join("xfwm4/close-active.png"), "png");
                    write(&t.join("cinnamon/cinnamon.css"), "* {}\n");
                    write(&t.join("cinnamon/menu.png"), "logo");
                    write(&t.join("gnome-shell/gnome-shell.css"), "* {}\n");
                    write(&t.join("unity/close.png"), "png");
                }
                write(&d.join("README.md"), "themes\n");
            }
            "Windows-XP" => {
                write_exec(&d.join("index.theme"), "[Icon Theme]\nName=Windows XP\nDirectories=48x48/apps\n\n[48x48/apps]\nSize=48\n");
                write_exec(&d.join("48x48/apps/start-here.png"), "author-logo");
                write_exec(&d.join("48x48/apps/firefox.png"), "png");
                write(&d.join("LICENSE"), "GPL-2\n");
            }
            "modernxp" => {
                write(
                    &d.join("ModernXP/index.theme"),
                    "[Icon Theme]\nName=ModernXP\n",
                );
                write(&d.join("ModernXP/cursors/left_ptr"), "cur");
                std::os::unix::fs::symlink("left_ptr", d.join("ModernXP/cursors/default")).unwrap();
            }
            "Windows-7" => {
                write_exec(&d.join("index.theme"), "[Desktop Entry]\nName=Windows-7\n");
                write_exec(&d.join("gtk-2.0/gtkrc"), "x\n");
                write_exec(&d.join("gtk-3.0/gtk.css"), "* {}\n");
                write(&d.join("gtk-4.0/gtk.css"), "* {}\n");
                write_exec(
                    &d.join("metacity-1/metacity-theme-3.xml"),
                    "<metacity_theme/>\n",
                );
                write_exec(&d.join("xfwm4/themerc"), "x=1\n");
                write(&d.join("cinnamon/orbs/orb.png"), "logo");
                write(&d.join("cinnamon/cinnamon.css"), "* {}\n");
                write(&d.join("gnome-shell/gnome-shell.css"), "* {}\n");
                write(&d.join("LICENSE"), "GPL-3\n");
            }
            "w7-icons" => {
                let t = d.join("Windows-7");
                write_exec(
                    &t.join("index.theme"),
                    "[Icon Theme]\nName=Windows-7\nInherits=elementary,Adwaita,gnome,hicolor\nDirectories=places\n\n[places]\nSize=48\n",
                );
                write_exec(&t.join("places/start-here.png"), "author-logo");
                write(&t.join("icon-theme.cache"), "stale");
                write_exec(&t.join("install.sh"), "#!/bin/sh\ncp -r . ~/.icons\n");
                write(&t.join("PKGBUILD"), "pkgname=x\n");
                write(&t.join(".SRCINFO"), "pkgbase = x\n");
                write(&t.join("llms.txt"), "x\n");
                write(&t.join("llms.md"), "x\n");
                write(&t.join(".gitignore"), "x\n");
                write(&t.join(".gitattributes"), "x\n");
                write(&t.join("preview.png"), "png");
                write(&t.join("COPYING"), "GPL-3\n");
            }
            other => return Err(format!("неожиданный источник {other}")),
        }
        write(
            &d.join(dl::PIN_MARK),
            &format!(
                "{}\n",
                match &job.pin {
                    dl::Pin::Git(s) | dl::Pin::Sha256(s) => s.clone(),
                }
            ),
        );
        Ok(())
    }

    /// Package system: what is installed; installation appends to it.
    struct Pkgs {
        have: RefCell<BTreeMap<String, String>>,
        installed: RefCell<Vec<String>>,
        removed: RefCell<Vec<String>>,
        /// The answer of a GNOME extension install (by default — installed).
        ext_reply: RefCell<Option<Result<gext::DepOutcome, gse::ShellExtError>>>,
        /// Which extensions were asked to be installed.
        ext_calls: RefCell<Vec<String>>,
        /// The AUR build fails with this reason (`None` — it builds).
        aur_fails: RefCell<Option<String>>,
    }

    impl Pkgs {
        fn new(have: &[(&str, &str)]) -> Pkgs {
            Pkgs {
                have: RefCell::new(
                    have.iter()
                        .map(|(a, b)| (a.to_string(), b.to_string()))
                        .collect(),
                ),
                installed: RefCell::new(Vec::new()),
                removed: RefCell::new(Vec::new()),
                ext_reply: RefCell::new(None),
                ext_calls: RefCell::new(Vec::new()),
                aur_fails: RefCell::new(None),
            }
        }
        fn owner(&self, n: &str) -> Option<String> {
            self.have.borrow().get(n).cloned()
        }
    }

    fn look(id: &str) -> dl::Look {
        dl::builtin(id).unwrap().unwrap()
    }

    fn ready(p: Prepared) -> dl::LookPlan {
        match p {
            Prepared::Ready(plan) => plan,
            Prepared::Refused { reason, .. } => panic!("отказ: {reason}"),
        }
    }

    /// Apply and restore with the stand machine; `extra` — what else the installation
    /// "brings" (a provider replacement, a forbidden one).
    fn run_apply(
        b: &Bench,
        de: &str,
        id: &str,
        pkgs: &Pkgs,
        in_repos: &dyn Fn(&str) -> bool,
        install_fails: bool,
        extra: &[(&str, &str)],
    ) -> (Result<dl::AppliedLook, String>, Vec<String>) {
        run_apply_with(
            b,
            de,
            id,
            &Request::default(),
            pkgs,
            in_repos,
            install_fails,
            extra,
        )
    }

    /// [`run_apply`] with the person's choice (the image style, "optional" kinds).
    #[allow(clippy::too_many_arguments)]
    fn run_apply_with(
        b: &Bench,
        de: &str,
        id: &str,
        req: &Request,
        pkgs: &Pkgs,
        in_repos: &dyn Fn(&str) -> bool,
        install_fails: bool,
        extra: &[(&str, &str)],
    ) -> (Result<dl::AppliedLook, String>, Vec<String>) {
        run_apply_lk(b, de, &look(id), req, pkgs, in_repos, install_fails, extra)
    }

    /// Apply a ready (including synthetic) image with defaults.
    fn run_apply_look(
        b: &Bench,
        de: &str,
        lk: &dl::Look,
        pkgs: &Pkgs,
    ) -> Result<dl::AppliedLook, String> {
        run_apply_lk(b, de, lk, &Request::default(), pkgs, &|_| true, false, &[]).0
    }

    #[allow(clippy::too_many_arguments)]
    fn run_apply_lk(
        b: &Bench,
        de: &str,
        lk: &dl::Look,
        req: &Request,
        pkgs: &Pkgs,
        in_repos: &dyn Fn(&str) -> bool,
        install_fails: bool,
        extra: &[(&str, &str)],
    ) -> (Result<dl::AppliedLook, String>, Vec<String>) {
        let t = b.target(de);
        let missing = RefCell::new(Vec::new());
        let run = |argv: &[String], _: Option<u64>| b.run(argv, &missing);
        let have = |p: &str| b.bin.join(p).is_file();
        let spawn = |argv: &[String]| panic!("запуск без ожидания в тесте: {argv:?}");
        let ctx = Ctx {
            install: true,
            steamos: false,
            privileged: None,
            run: &run,
            have: &have,
            spawn: &spawn,
            wayland: false,
            sync_env: &no_sync_env,
        };
        let owner = |n: &str| pkgs.owner(n);
        let no_ext = |_: &str| false;
        let probes = Probes {
            owner_of: &owner,
            in_repos,
            extension_installed: &no_ext,
        };
        let plan = ready(dl::plan(lk, &t, req, &probes));
        let install = |names: &[String]| -> Result<(), String> {
            if install_fails {
                return Err("окно пароля закрыто".into());
            }
            let mut h = pkgs.have.borrow_mut();
            for n in names {
                h.insert(n.clone(), n.clone());
                pkgs.installed.borrow_mut().push(n.clone());
            }
            for (a, o) in extra {
                h.insert(a.to_string(), o.to_string());
            }
            Ok(())
        };
        let remove = |names: &[String]| -> Result<(), String> {
            pkgs.removed.borrow_mut().extend(names.iter().cloned());
            Ok(())
        };
        let install_aur = |names: &[String]| -> Result<(), String> {
            if let Some(why) = pkgs.aur_fails.borrow().clone() {
                return Err(why);
            }
            let mut h = pkgs.have.borrow_mut();
            for n in names {
                h.insert(n.clone(), n.clone());
                pkgs.installed.borrow_mut().push(format!("aur/{n}"));
            }
            Ok(())
        };
        let install_extension = |uuid: &str| {
            pkgs.ext_calls.borrow_mut().push(uuid.to_string());
            pkgs.ext_reply
                .borrow()
                .clone()
                .unwrap_or(Ok(gext::DepOutcome::Done(gse::InstallOutcome::Installed)))
        };
        let kpkg = |_: &str, _: &str| false;
        let desktop = |_: &str| false;
        let desktop_path = |n: &str| {
            DESKTOPS
                .contains(&n)
                .then(|| format!("/usr/share/applications/{n}"))
        };
        let m = Machine {
            ctx: &ctx,
            fetch: &fake_fetch,
            install_packages: &install,
            remove_packages: &remove,
            owner_of: &owner,
            kpackage_installed: &kpkg,
            desktop_installed: &desktop,
            desktop_path: &desktop_path,
            install_aur: &install_aur,
            install_extension: &install_extension,
        };
        let r = dl::apply(lk, &plan, &t, &m);
        let miss = missing.borrow().clone();
        (r, miss)
    }

    fn run_revert(b: &Bench, de: &str, id: &str) -> dl::Reverted {
        let t = b.target(de);
        let missing = RefCell::new(Vec::new());
        let run = |argv: &[String], _: Option<u64>| b.run(argv, &missing);
        let have = |p: &str| b.bin.join(p).is_file();
        let spawn = |argv: &[String]| panic!("запуск без ожидания в тесте: {argv:?}");
        let ctx = Ctx {
            install: true,
            steamos: false,
            privileged: None,
            run: &run,
            have: &have,
            spawn: &spawn,
            wayland: false,
            sync_env: &no_sync_env,
        };
        let r = dl::revert(id, &t, &ctx).unwrap();
        assert!(
            missing.borrow().is_empty(),
            "возврат звал программы вне стенда: {:?}",
            missing.borrow()
        );
        r
    }

    fn plasma_profile(b: &Bench) {
        b.put(".config/kdeglobals", "[General]\nColorScheme=BreezeDark\n");
        b.put(".config/kwinrc", "[Plugins]\nblurEnabled=true\n");
        b.put(
            ".config/gtk-3.0/settings.ini",
            "[Settings]\ngtk-theme-name=Breeze\n",
        );
    }

    const USER_THEME: &str = "user-theme@gnome-shell-extensions.gcampax.github.com";

    /// An extension the image depends on is installed by itself on GNOME: the plan has the uuid
    /// and what it is for, not "skipped, the extension is not installed"; an already installed one is
    /// not in the plan; on a desktop without GNOME Shell there is no dependency at all.
    #[test]
    fn gnome_extension_dependency_goes_to_the_plan_not_to_skipped() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        let b = Bench::new("ext-plan");
        let owner = |_: &str| None;
        let yes = |_: &str| true;
        let no = |_: &str| false;
        let lk = look("garuda-dr460nized");
        let plan = ready(dl::plan(
            &lk,
            &b.target("gnome"),
            &Request::default(),
            &Probes {
                owner_of: &owner,
                in_repos: &yes,
                extension_installed: &no,
            },
        ));
        let e = plan
            .extensions
            .iter()
            .find(|e| e.uuid == USER_THEME)
            .expect("User Themes в плане");
        assert_eq!(e.kinds, vec!["shell-theme".to_string()]);
        assert!(plan.roles.contains(&e.role), "роль будет в системе");
        assert!(
            !plan.skipped.iter().any(|s| s.reason.contains(USER_THEME)),
            "{:?}",
            plan.skipped
        );
        assert!(
            plan.install
                .iter()
                .all(|d| d.resolved.names.iter().all(|n| !n.contains('@'))),
            "uuid — не пакет"
        );

        let have = |u: &str| u == USER_THEME;
        let plan = ready(dl::plan(
            &lk,
            &b.target("gnome"),
            &Request::default(),
            &Probes {
                owner_of: &owner,
                in_repos: &yes,
                extension_installed: &have,
            },
        ));
        assert!(
            plan.extensions.is_empty(),
            "уже стоит — пропуск: {:?}",
            plan.extensions
        );

        let plan = ready(dl::plan(
            &lk,
            &b.target("kde"),
            &Request::default(),
            &Probes {
                owner_of: &owner,
                in_repos: &yes,
                extension_installed: &no,
            },
        ));
        assert!(
            plan.extensions.is_empty(),
            "на Plasma расширения GNOME не ставятся"
        );
    }

    /// A synthetic package: the image requires Dash to Panel (mandatory) and
    /// ArcMenu — previously a mandatory missing extension refused the whole
    /// image, now both go into the plan as one list, without duplicate roles.
    #[test]
    fn synthetic_look_with_dash_to_panel_and_arcmenu() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        let mut lk = look("garuda-dr460nized");
        for (role, uuid, required) in [
            ("dash-to-panel", "dash-to-panel@jderose9.github.com", true),
            ("arcmenu", "arcmenu@arcmenu.com", false),
        ] {
            let dep: rxn_manifest::PackageDep = serde_json::from_value(serde_json::json!({
                "role": role, "for": ["shell-theme"], "consumers": ["gnome-shell"], "required": required,
                "source": "gnome-extensions", "uuid": uuid
            }))
            .unwrap();
            lk.pkg.requires.packages.push(dep);
        }
        assert!(
            rxn_manifest::validate(&lk.pkg).is_empty(),
            "{}",
            rxn_manifest::errors_text(&rxn_manifest::validate(&lk.pkg))
        );
        let b = Bench::new("ext-synthetic");
        let owner = |_: &str| None;
        let yes = |_: &str| true;
        let no = |_: &str| false;
        let plan = ready(dl::plan(
            &lk,
            &b.target("gnome"),
            &Request::default(),
            &Probes {
                owner_of: &owner,
                in_repos: &yes,
                extension_installed: &no,
            },
        ));
        let uuids: Vec<&str> = plan.extensions.iter().map(|e| e.uuid.as_str()).collect();
        assert_eq!(
            uuids,
            [
                USER_THEME,
                "dash-to-panel@jderose9.github.com",
                "arcmenu@arcmenu.com"
            ]
        );
        let pkgs = Pkgs::new(&[]);
        gnome_profile(&b);
        *pkgs.ext_reply.borrow_mut() =
            Some(Ok(gext::DepOutcome::Done(gse::InstallOutcome::Cancelled)));
        let applied = run_apply_look(&b, "gnome", &lk, &pkgs).expect("отказ в окне — не падение");
        assert_eq!(pkgs.ext_calls.borrow().len(), 3);
        assert_eq!(
            applied.message.matches("you cancelled it").count(),
            3,
            "{}",
            applied.message
        );
    }

    /// Applying installs the extension right away; the person's refusal in the shell window
    /// and "no release for this GNOME version" are an honest result line, the image
    /// is applied anyway.
    #[test]
    fn gnome_extension_dependency_installs_and_failures_are_honest() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        let cases: Vec<(
            &str,
            Option<Result<gext::DepOutcome, gse::ShellExtError>>,
            &str,
        )> = vec![
            ("ok", None, "installed and turned on"),
            (
                "next",
                Some(Ok(gext::DepOutcome::Done(
                    gse::InstallOutcome::InstalledNextLogin,
                ))),
                "next time you log in",
            ),
            (
                "cancel",
                Some(Ok(gext::DepOutcome::Done(gse::InstallOutcome::Cancelled))),
                "you cancelled it in the GNOME Shell window",
            ),
            (
                "old-gnome",
                Some(Err(gse::ShellExtError::Offline(
                    "extensions.gnome.org has no release of this extension for your GNOME version"
                        .into(),
                ))),
                "no release of this extension for your GNOME version",
            ),
        ];
        for (tag, reply, want) in cases {
            let b = Bench::new(&format!("ext-apply-{tag}"));
            gnome_profile(&b);
            let pkgs = Pkgs::new(&[]);
            *pkgs.ext_reply.borrow_mut() = reply;
            let (r, _) = run_apply(
                &b,
                "gnome",
                "garuda-dr460nized",
                &pkgs,
                &|_| true,
                false,
                &[],
            );
            let applied = r.unwrap_or_else(|e| panic!("{tag}: {e}"));
            assert_eq!(
                *pkgs.ext_calls.borrow(),
                vec![USER_THEME.to_string()],
                "{tag}"
            );
            assert!(
                applied.message.contains(USER_THEME) && applied.message.contains(want),
                "{tag}: {}",
                applied.message
            );
            if tag == "cancel" || tag == "old-gnome" {
                assert!(
                    applied.message.contains("Without it"),
                    "{tag}: {}",
                    applied.message
                );
            }
            assert!(pkgs.removed.borrow().is_empty(), "{tag}");
        }
        // It was already installed at the moment of applying — we stay silent.
        let b = Bench::new("ext-apply-present");
        gnome_profile(&b);
        let pkgs = Pkgs::new(&[]);
        *pkgs.ext_reply.borrow_mut() = Some(Ok(gext::DepOutcome::AlreadyInstalled));
        let (r, _) = run_apply(
            &b,
            "gnome",
            "garuda-dr460nized",
            &pkgs,
            &|_| true,
            false,
            &[],
        );
        assert!(!r.unwrap().message.contains(USER_THEME));
    }

    #[test]
    fn steamos_on_plasma_applies_and_reverts_byte_for_byte() {
        let b = Bench::new("steam-plasma");
        plasma_profile(&b);
        let before = b.snapshot();
        let pkgs = Pkgs::new(&[
            ("libplasma", "libplasma"),
            ("breeze-cursors", "breeze-cursors"),
        ]);
        let (r, missing) = run_apply(&b, "kde", "steamos", &pkgs, &|_| true, false, &[]);
        let applied = r.unwrap();
        assert!(missing.is_empty(), "команды вне стенда: {missing:?}");
        assert_eq!(
            *pkgs.installed.borrow(),
            vec!["breeze-icons".to_string()],
            "только репозиторий и только нужное"
        );
        let calls = b.calls();
        for want in [
            "plasma-apply-lookandfeel -a com.valve.vapor.desktop",
            "plasma-apply-colorscheme Vapor",
            "plasma-apply-desktoptheme Vapor",
            "plasma-apply-cursortheme breeze_cursors",
            "kwriteconfig6 --file",
            "qdbus org.kde.KWin /KWin org.kde.KWin.reconfigure",
        ] {
            assert!(calls.contains(want), "нет вызова «{want}»:\n{calls}");
        }
        let data = b.home.join(".local/share");
        assert!(data
            .join("plasma/look-and-feel/com.valve.vapor.desktop/.rexon-owner")
            .is_file());
        assert!(
            !data
                .join("plasma/look-and-feel/com.valve.vapor.deck.desktop")
                .exists(),
            "исключённое не кладётся"
        );
        assert!(!data
            .join("plasma/look-and-feel/com.valve.vgui.desktop/contents/splash")
            .exists());
        assert!(data.join("color-schemes/Vapor.colors").is_file());
        assert!(data.join("themes/Vapor/gtk-3.0/gtk.css").is_file());
        let gtk = std::fs::read_to_string(b.home.join(".config/gtk-3.0/settings.ini")).unwrap();
        assert!(gtk.contains("gtk-theme-name=Vapor"), "{gtk}");
        assert!(
            applied.skipped.iter().any(|s| s.kind == "game-session"),
            "игровой режим — только по желанию"
        );
        assert!(dl::is_applied("steamos", &b.target("kde").rexon_dir()));

        let back = run_revert(&b, "kde", "steamos");
        assert!(back.reverted && back.not_restored.is_empty(), "{back:?}");
        assert_eq!(
            back.packages,
            vec!["breeze-icons".to_string()],
            "пакеты называются, но не снимаются"
        );
        assert!(back.restart_shell);
        assert_eq!(
            b.snapshot(),
            before,
            "профиль после «Вернуть как было» не совпал побайтно"
        );
        assert!(!dl::is_applied("steamos", &b.target("kde").rexon_dir()));
        assert!(pkgs.removed.borrow().is_empty());
    }

    #[test]
    fn garuda_on_xfce_applies_gtk_part_and_reverts_byte_for_byte() {
        let b = Bench::new("garuda-xfce");
        for (p, v) in [
            ("xsettings/Net/ThemeName", "Adwaita"),
            ("xsettings/Net/IconThemeName", "Papirus"),
            ("xsettings/Gtk/CursorThemeName", "Adwaita"),
            ("xsettings/Gtk/FontName", "Sans 10"),
            ("xfwm4/general/theme", "Default"),
        ] {
            b.put(&format!(".xfstore/{p}"), v);
        }
        b.put(
            ".config/gtk-3.0/settings.ini",
            "[Settings]\ngtk-theme-name=Adwaita\n",
        );
        let before = b.snapshot();
        let pkgs = Pkgs::new(&[]);
        // BeautyLine is not in the repositories — AUR only: it is built.
        let in_repos = |n: &str| n != "beautyline";
        let (r, missing) = run_apply(
            &b,
            "xfce",
            "garuda-dr460nized",
            &pkgs,
            &in_repos,
            false,
            &[],
        );
        let applied = r.unwrap();
        let calls = b.calls();
        assert!(
            missing.iter().all(|m| !m.starts_with("xfconf-query")),
            "{missing:?}"
        );
        let store =
            |p: &str| std::fs::read_to_string(b.home.join(".xfstore").join(p)).unwrap_or_default();
        assert_eq!(store("xsettings/Net/ThemeName"), "Sweet-Dark", "{calls}");
        assert_eq!(store("xfwm4/general/theme"), "Sweet-Dark");
        assert_eq!(store("xsettings/Gtk/CursorThemeName"), "Sweet-cursors");
        assert_eq!(store("xsettings/Gtk/FontName"), "Fira Sans 10");
        // BeautyLine is a living AUR package: built before applying (07.12.2026).
        assert_eq!(
            store("xsettings/Net/IconThemeName"),
            "BeautyLine",
            "значки собраны из AUR"
        );
        assert!(applied.aur.is_empty(), "{:?}", applied.aur);
        assert!(pkgs
            .installed
            .borrow()
            .contains(&"aur/beautyline".to_string()));
        assert!(!applied.skipped.iter().any(|s| s.kind == "icons"));
        // A global theme outside Plasma is a set of these same parts: not "skipped".
        assert!(!applied.skipped.iter().any(|s| s.kind == "global-look"));
        let data = b.home.join(".local/share");
        assert!(data.join("themes/Sweet-Dark/.rexon-owner").is_file());
        assert!(
            data.join("icons/Sweet-cursors/cursors/default")
                .is_symlink(),
            "ссылки курсоров сохраняются"
        );
        assert!(data
            .join("wallpapers/Maldrakor/contents/images/3840x1920.jpg")
            .is_file());
        assert!(pkgs
            .installed
            .borrow()
            .contains(&"ttf-fira-sans".to_string()));

        run_revert(&b, "xfce", "garuda-dr460nized");
        assert_eq!(
            b.snapshot(),
            before,
            "профиль после «Вернуть как было» не совпал побайтно"
        );
    }

    #[test]
    fn forked_libplasma_refuses_before_anything() {
        let b = Bench::new("fork");
        let t = b.target("kde");
        let owner = |n: &str| (n == "libplasma").then(|| "aeroshell-libplasma".to_string());
        let yes = |_: &str| true;
        let no = |_: &str| false;
        let probes = Probes {
            owner_of: &owner,
            in_repos: &yes,
            extension_installed: &no,
        };
        match dl::plan(&look("garuda-dr460nized"), &t, &Request::default(), &probes) {
            Prepared::Refused { reason, .. } => assert!(reason.contains("libplasma"), "{reason}"),
            Prepared::Ready(_) => panic!("форк libplasma пропущен"),
        }
    }

    #[test]
    fn closed_password_window_applies_nothing() {
        let b = Bench::new("all-or-nothing");
        plasma_profile(&b);
        let before = b.snapshot();
        let pkgs = Pkgs::new(&[
            ("libplasma", "libplasma"),
            ("breeze-cursors", "breeze-cursors"),
        ]);
        let (r, _) = run_apply(&b, "kde", "steamos", &pkgs, &|_| true, true, &[]);
        let why = r.unwrap_err();
        assert!(why.contains("breeze-icons"), "{why}");
        assert_eq!(b.calls(), "", "ни одной команды стола");
        assert_eq!(b.snapshot(), before);
        assert!(!dl::is_applied("steamos", &b.target("kde").rexon_dir()));
    }

    #[test]
    fn forbidden_package_appearing_rolls_installation_back() {
        let b = Bench::new("forbid");
        plasma_profile(&b);
        let before = b.snapshot();
        let pkgs = Pkgs::new(&[
            ("libplasma", "libplasma"),
            ("breeze-cursors", "breeze-cursors"),
        ]);
        let (r, _) = run_apply(
            &b,
            "kde",
            "steamos",
            &pkgs,
            &|_| true,
            false,
            &[("steamdeck-kde-presets", "steamdeck-kde-presets")],
        );
        let why = r.unwrap_err();
        assert!(why.contains("steamdeck-kde-presets"), "{why}");
        let removed: BTreeSet<String> = pkgs.removed.borrow().iter().cloned().collect();
        assert!(
            removed.contains("breeze-icons") && removed.contains("steamdeck-kde-presets"),
            "{removed:?}"
        );
        assert_eq!(b.calls(), "");
        assert_eq!(b.snapshot(), before);
    }

    // ── golden files: plan, calls, profile after, and the question window ─

    /// The image golden files directory.
    fn golden_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/distro_looks")
    }

    /// Capture applying image `id` on desktop `de` into one text: the question
    /// window, the plan, the desktop program calls and the profile after applying
    /// (home paths replaced with `$HOME`). `REXON_UPDATE_GOLDEN=1` —
    /// rewrite the golden file, otherwise compare byte for byte.
    fn check_golden(de: &str, id: &str, prepare: &dyn Fn(&Bench), have: &[(&str, &str)]) {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        let b = Bench::new(&format!("golden-{id}-{de}"));
        prepare(&b);
        let t = b.target(de);
        let pkgs = Pkgs::new(have);
        let owner = |n: &str| pkgs.owner(n);
        let yes = |_: &str| true;
        let no = |_: &str| false;
        let probes = Probes {
            owner_of: &owner,
            in_repos: &yes,
            extension_installed: &no,
        };
        let offer = dl::offer(look(id), &t, &probes, &|_| false);
        let confirm = rexon_core::qt_desktops::look_confirm(&offer, &PropValues::new(), false);
        let plan = ready(dl::plan(&look(id), &t, &Request::default(), &probes));
        let (r, missing) = run_apply(&b, de, id, &pkgs, &yes, false, &[]);
        let applied = r.unwrap();
        let home = b.home.to_string_lossy().into_owned();
        let uid = String::from_utf8(
            std::process::Command::new("id")
                .arg("-u")
                .output()
                .unwrap()
                .stdout,
        )
        .unwrap();
        let uid = format!("-u {}", uid.trim());
        let norm = |s: &str| s.replace(&home, "$HOME").replace(&uid, "-u $UID");
        let profile: BTreeMap<String, String> = b
            .snapshot()
            .into_iter()
            .map(|(k, v)| (k, norm(&String::from_utf8_lossy(&v))))
            .collect();
        let doc = serde_json::json!({
            "confirm": serde_json::to_value(&confirm).unwrap(),
            "plan": serde_json::from_str::<Value>(&norm(&serde_json::to_string(&plan).unwrap())).unwrap(),
            "calls": norm(&b.calls()).lines().collect::<Vec<_>>(),
            "missing": missing.iter().map(|m| norm(m)).collect::<Vec<_>>(),
            "message": applied.message,
            "installed": *pkgs.installed.borrow(),
            "profile": profile,
        });
        let text = serde_json::to_string_pretty(&doc).unwrap() + "\n";
        let path = golden_dir().join(format!("{id}-{de}.json"));
        if std::env::var("REXON_UPDATE_GOLDEN").is_ok_and(|v| v == "1") {
            std::fs::create_dir_all(golden_dir()).unwrap();
            std::fs::write(&path, &text).unwrap();
        } else {
            let want = std::fs::read_to_string(&path).unwrap_or_else(|e| {
                panic!("{}: {e} (снять: REXON_UPDATE_GOLDEN=1)", path.display())
            });
            assert!(want == text, "эталон {} разошёлся:\n{text}", path.display());
        }
    }

    /// Plasma: the Garuda image does not change because of what other desktops can do.
    #[test]
    fn golden_garuda_on_kde() {
        check_golden(
            "kde",
            "garuda-dr460nized",
            &plasma_profile,
            &[("libplasma", "libplasma")],
        );
    }

    /// The MATE profile before applying: theme, frames, panel.
    fn mate_profile(b: &Bench) {
        b.put(".gsstore/org.mate.interface/gtk-theme", "Menta");
        b.put(".gsstore/org.mate.Marco.general/theme", "Menta");
        b.put(
            ".gsstore/org.mate.Marco.general/button-layout",
            "menu:minimize,maximize,close",
        );
        b.put(
            ".dconfstore/mate-panel.txt",
            "[general]\nobject-id-list=['menu-bar', 'clock']\n",
        );
        b.put(
            ".config/gtk-3.0/settings.ini",
            "[Settings]\ngtk-theme-name=Menta\n",
        );
        b.put(".config/qt6ct/qt6ct.conf", "[Appearance]\nstyle=Fusion\n");
    }

    fn xfce_profile(b: &Bench) {
        for (p, v) in [
            ("xsettings/Net/ThemeName", "Adwaita"),
            ("xfwm4/general/theme", "Default"),
            ("xfwm4/general/button_layout", "O|HMC"),
        ] {
            b.put(&format!(".xfstore/{p}"), v);
        }
        b.put(
            ".config/gtk-3.0/settings.ini",
            "[Settings]\ngtk-theme-name=Adwaita\n",
        );
    }

    fn cinnamon_profile(b: &Bench) {
        b.put(
            ".gsstore/org.cinnamon/enabled-applets",
            "['panel1:left:0:menu@cinnamon.org:0']",
        );
        b.put(".gsstore/org.cinnamon/panels-enabled", "['1:0:bottom']");
        b.put(".gsstore/org.cinnamon.theme/name", "Mint-Y");
        b.put(
            ".config/gtk-3.0/settings.ini",
            "[Settings]\ngtk-theme-name=Mint-Y\n",
        );
    }

    const NON_KDE_HAVE: &[(&str, &str)] = &[];

    #[test]
    fn golden_garuda_on_mate() {
        check_golden("mate", "garuda-dr460nized", &mate_profile, NON_KDE_HAVE);
    }

    #[test]
    fn golden_garuda_on_xfce() {
        check_golden("xfce", "garuda-dr460nized", &xfce_profile, NON_KDE_HAVE);
    }

    #[test]
    fn golden_garuda_on_cinnamon() {
        check_golden(
            "cinnamon",
            "garuda-dr460nized",
            &cinnamon_profile,
            NON_KDE_HAVE,
        );
    }

    /// Outside Plasma: everything the image assembled itself (Qt palette and style, panels,
    /// window behaviour) is removed byte for byte by «Вернуть как было» — and the MATE panel
    /// layout from the dconf snapshot too.
    #[test]
    fn garuda_on_mate_and_cinnamon_reverts_byte_for_byte() {
        for (de, prep) in [
            ("mate", &mate_profile as &dyn Fn(&Bench)),
            ("cinnamon", &cinnamon_profile),
            ("xfce", &xfce_profile),
        ] {
            let b = Bench::new(&format!("garuda-revert-{de}"));
            prep(&b);
            let before = b.snapshot();
            let pkgs = Pkgs::new(&[]);
            let (r, _) = run_apply(&b, de, "garuda-dr460nized", &pkgs, &|_| true, false, &[]);
            let applied = r.unwrap();
            assert!(
                applied
                    .skipped
                    .iter()
                    .all(|s| s.kind != "palette" && s.kind != "qt-style"),
                "{de}: {:?}",
                applied.skipped
            );
            assert_ne!(b.snapshot(), before, "{de}: ничего не применилось");
            run_revert(&b, de, "garuda-dr460nized");
            let after = b.snapshot();
            let diff: Vec<&String> = before
                .keys()
                .chain(after.keys())
                .filter(|k| before.get(*k) != after.get(*k))
                .collect();
            assert!(
                diff.is_empty(),
                "{de}: после «Вернуть как было» разошлось: {diff:?}"
            );
        }
    }

    #[test]
    fn golden_steamos_on_mate() {
        check_golden("mate", "steamos", &mate_profile, NON_KDE_HAVE);
    }

    /// The Windows XP style on MATE: a theme name with spaces («Windows XP Luna»)
    /// goes into the keys, the panel layout and the log as one value.
    #[test]
    fn golden_windows_xp_on_mate() {
        check_golden("mate", "windows-xp", &mate_profile, NON_KDE_HAVE);
    }

    #[test]
    fn golden_windows_xp_on_xfce() {
        check_golden("xfce", "windows-xp", &xfce_profile, NON_KDE_HAVE);
    }

    #[test]
    fn golden_windows_7_on_mate() {
        check_golden("mate", "windows-7", &mate_profile, NON_KDE_HAVE);
    }

    #[test]
    fn golden_windows_7_on_cinnamon() {
        check_golden("cinnamon", "windows-7", &cinnamon_profile, NON_KDE_HAVE);
    }

    /// The Start menu on MATE: with mate-menu on the system — its applet with the
    /// caption in the person's language, a «show desktop» button next to it; without
    /// it — the built-in menu button (no "failed to load the applet" dialog), no
    /// caption key, and mate-menu is named to the person as an AUR package.
    #[test]
    fn windows_xp_menu_is_mate_menu_or_the_builtin_button() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        let layout_of = |b: &Bench| {
            std::fs::read_to_string(
                b.home
                    .join(".local/share/mate-panel/layouts/rexon-windows-xp.layout"),
            )
            .unwrap()
        };

        let b = Bench::new("xp-menu-have");
        mate_profile(&b);
        let pkgs = Pkgs::new(&[("mate-menu", "mate-menu")]);
        let (r, _) = run_apply(&b, "mate", "windows-xp", &pkgs, &|_| false, false, &[]);
        r.unwrap();
        let layout = layout_of(&b);
        assert!(
            layout.contains("applet-iid=MateMenuAppletFactory::MateMenuApplet"),
            "{layout}"
        );
        assert!(
            layout.contains("applet-iid=WnckletFactory::ShowDesktopApplet"),
            "{layout}"
        );
        assert!(!layout.contains("object-type=menu\n"), "{layout}");
        assert!(
            b.calls()
                .contains("gsettings set org.mate.mate-menu applet-text Start"),
            "{}",
            b.calls()
        );
        assert_eq!(
            std::fs::read_to_string(b.home.join(".gsstore/org.mate.mate-menu/applet-text"))
                .unwrap(),
            "Start"
        );

        // Missing, an AUR helper is there: mate-menu is a living AUR package, so
        // it is built before applying, without a second question, and the
        // layout gets the MATE Menu (07.12.2026: it used to be named to the
        // person with "install it yourself").
        let b = Bench::new("xp-menu-built");
        mate_profile(&b);
        let pkgs = Pkgs::new(&[]);
        let plan = xp_plan(&b, &pkgs);
        let build = plan
            .aur_build
            .iter()
            .find(|a| a.role == "mate-menu")
            .expect("mate-menu собирается из AUR");
        assert_eq!(build.packages, ["mate-menu"]);
        assert!(!build.needed, "раскладка ставится и без mate-menu");
        assert!(plan.aur.is_empty(), "{:?}", plan.aur);
        let (r, _) = run_apply(&b, "mate", "windows-xp", &pkgs, &|_| false, false, &[]);
        let applied = r.unwrap();
        assert_eq!(*pkgs.installed.borrow(), ["aur/mate-menu"]);
        assert_eq!(applied.installed, ["mate-menu"]);
        let layout = layout_of(&b);
        assert!(
            layout.contains("applet-iid=MateMenuAppletFactory::MateMenuApplet"),
            "{layout}"
        );
        assert!(!applied.message.contains("AUR"), "{}", applied.message);

        // The build failed: the look is still applied, with the built-in menu
        // button, and the result says what did not install and what is used
        // instead — in the words of the MATE panel layouts.
        let b = Bench::new("xp-menu-build-fails");
        mate_profile(&b);
        let before = b.snapshot();
        let pkgs = Pkgs::new(&[]);
        *pkgs.aur_fails.borrow_mut() = Some("the build failed".into());
        let (r, _) = run_apply(&b, "mate", "windows-xp", &pkgs, &|_| false, false, &[]);
        let applied = r.unwrap();
        assert!(
            applied
                .message
                .contains("mate-menu wasn't installed: the build failed."),
            "{}",
            applied.message
        );
        assert!(
            applied
                .message
                .contains("the standard MATE menu button will be used instead"),
            "{}",
            applied.message
        );
        assert!(applied.installed.is_empty(), "{:?}", applied.installed);
        let layout = layout_of(&b);
        assert!(layout.contains("object-type=menu\n"), "{layout}");
        assert!(!layout.contains("MateMenuApplet"), "{layout}");
        assert!(!b.calls().contains("org.mate.mate-menu"), "{}", b.calls());
        run_revert(&b, "mate", "windows-xp");
        assert_eq!(b.snapshot(), before);

        // No AUR helper: nothing to build with — mate-menu is named with the
        // reason, the layout uses the built-in menu button.
        let b = Bench::new("xp-menu-no-helper");
        b.no_aur_helper.set(true);
        mate_profile(&b);
        let before = b.snapshot();
        let pkgs = Pkgs::new(&[]);
        let plan = xp_plan(&b, &pkgs);
        assert!(plan.aur_build.is_empty(), "{:?}", plan.aur_build);
        let aur = plan
            .aur
            .iter()
            .find(|a| a.role == "mate-menu")
            .expect("mate-menu в списке AUR");
        assert_eq!(aur.packages, ["aur/mate-menu"]);
        assert!(aur.why.contains("no AUR helper"), "{}", aur.why);
        let (r, _) = run_apply(&b, "mate", "windows-xp", &pkgs, &|_| false, false, &[]);
        let applied = r.unwrap();
        assert!(pkgs.installed.borrow().is_empty());
        assert!(
            applied
                .message
                .contains("Not built from AUR: aur/mate-menu"),
            "{}",
            applied.message
        );
        let layout = layout_of(&b);
        assert!(layout.contains("object-type=menu\n"), "{layout}");
        assert!(!layout.contains("MateMenuApplet"), "{layout}");
        run_revert(&b, "mate", "windows-xp");
        assert_eq!(b.snapshot(), before);
    }

    /// The Windows XP plan on MATE with no mate-menu in the repositories.
    fn xp_plan(b: &Bench, pkgs: &Pkgs) -> dl::LookPlan {
        let t = b.target("mate");
        let owner = |n: &str| pkgs.owner(n);
        let no = |_: &str| false;
        ready(dl::plan(
            &look("windows-xp"),
            &t,
            &Request::default(),
            &Probes {
                owner_of: &owner,
                in_repos: &no,
                extension_installed: &no,
            },
        ))
    }

    /// The looks build their living AUR packages themselves, without a second
    /// question (07.12.2026): the plan of every affected look, the italic lines
    /// of the question, and a failed build that leaves the look applied
    /// without the part.
    #[test]
    fn looks_build_living_aur_parts() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        let no = |_: &str| false;
        let builds = |plan: &dl::LookPlan| -> Vec<String> {
            plan.aur_build
                .iter()
                .flat_map(|a| a.packages.iter().cloned())
                .collect()
        };

        // Windows 7 on MATE: mate-menu, as Windows XP.
        let b = Bench::new("w7-build");
        let pkgs = Pkgs::new(&[]);
        let owner = |n: &str| pkgs.owner(n);
        let probes = Probes {
            owner_of: &owner,
            in_repos: &no,
            extension_installed: &no,
        };
        let plan = ready(dl::plan(
            &look("windows-7"),
            &b.target("mate"),
            &Request::default(),
            &probes,
        ));
        assert_eq!(builds(&plan), ["mate-menu"]);
        assert!(plan.aur.is_empty(), "{:?}", plan.aur);

        // Garuda on Plasma: the panel applets, the wallpaper plugin and the
        // icons (with no repository that has beautyline) are built.
        let b = Bench::new("garuda-build");
        let have = |n: &str| (n == "libplasma").then(|| n.to_string());
        let in_repos = |n: &str| n != "beautyline";
        let probes = Probes {
            owner_of: &have,
            in_repos: &in_repos,
            extension_installed: &no,
        };
        let t = b.target("kde");
        let plan = ready(dl::plan(
            &look("garuda-dr460nized"),
            &t,
            &Request::default(),
            &probes,
        ));
        let mut got = builds(&plan);
        got.sort();
        assert_eq!(
            got,
            [
                "beautyline",
                "plasma6-applets-panel-colorizer",
                "plasma6-applets-window-title",
                "plasma6-wallpapers-blurredwallpaper",
            ]
        );
        assert!(plan.aur.is_empty(), "{:?}", plan.aur);
        for role in ["panel-colorizer", "window-title", "blurred-wallpaper"] {
            assert!(plan.roles.contains(role), "{role}: {:?}", plan.roles);
        }
        // The question says it in the neutral italic words of the panel
        // layouts, not "install them yourself".
        let offer = dl::offer(look("garuda-dr460nized"), &t, &probes, &|_| false);
        let rexon_core::qt_desktops::LookConfirm::Ask { text, .. } =
            rexon_core::qt_desktops::look_confirm(&offer, &PropValues::new(), false)
        else {
            panic!("вопрос, а не отказ");
        };
        assert!(
            text.contains("<i>Will be built from AUR: ")
                && text.contains("plasma6-applets-panel-colorizer")
                && text.contains("— this takes a few minutes.</i>"),
            "{text}"
        );
        assert!(!text.contains("install them yourself"), "{text}");
        assert!(!text.contains("Not built from AUR"), "{text}");

        // SteamOS: the game session is built only with "Also turn on game
        // mode" ticked (the owner's decision of 07.12.2026); without it it is
        // neither built nor named.
        let b = Bench::new("steamos-game-session");
        let owner = |n: &str| (n == "libplasma" || n == "breeze-cursors").then(|| n.to_string());
        let yes = |_: &str| true;
        let probes = Probes {
            owner_of: &owner,
            in_repos: &yes,
            extension_installed: &no,
        };
        let game = Request {
            enable: vec!["game-session".into()],
            ..Default::default()
        };
        let plan = ready(dl::plan(&look("steamos"), &b.target("kde"), &game, &probes));
        assert_eq!(
            builds(&plan),
            ["gamescope-session-git", "gamescope-session-steam-git"]
        );
        assert!(plan.aur.is_empty(), "{:?}", plan.aur);
        assert!(plan.items.iter().any(|i| i.kind == "game-session"));
        let plain = ready(dl::plan(
            &look("steamos"),
            &b.target("kde"),
            &Request::default(),
            &probes,
        ));
        assert!(plain.aur_build.is_empty(), "{:?}", plain.aur_build);
        assert!(plain.aur.is_empty(), "{:?}", plain.aur);

        // CachyOS's own game session provides (and conflicts with) these
        // names: building them would make the helper replace it — not built,
        // named with the reason.
        let cachy = |n: &str| match n {
            "libplasma" | "breeze-cursors" => Some(n.to_string()),
            "gamescope-session-git" | "gamescope-session-steam-git" => {
                Some("gamescope-session-cachyos".to_string())
            }
            _ => None,
        };
        let probes = Probes {
            owner_of: &cachy,
            in_repos: &yes,
            extension_installed: &no,
        };
        let plan = ready(dl::plan(&look("steamos"), &b.target("kde"), &game, &probes));
        assert!(plan.aur_build.is_empty(), "{:?}", plan.aur_build);
        let gs = plan
            .aur
            .iter()
            .find(|a| a.role == "game-session")
            .expect("сеанс назван человеку");
        assert!(
            gs.why
                .contains("already provided by gamescope-session-cachyos"),
            "{}",
            gs.why
        );
    }

    /// SteamOS with game mode ticked: the session builds — the look gets game
    /// mode; the build fails — the look is applied without game mode and the
    /// result names the packages and the reason.
    #[test]
    fn steamos_game_session_builds_or_is_left_out() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        let game = Request {
            enable: vec!["game-session".into()],
            ..Default::default()
        };
        let have = [
            ("libplasma", "libplasma"),
            ("breeze-cursors", "breeze-cursors"),
        ];

        let b = Bench::new("game-session-built");
        plasma_profile(&b);
        let pkgs = Pkgs::new(&have);
        let (r, _) = run_apply_with(&b, "kde", "steamos", &game, &pkgs, &|_| true, false, &[]);
        let applied = r.unwrap();
        for n in ["gamescope-session-git", "gamescope-session-steam-git"] {
            assert!(
                pkgs.installed.borrow().contains(&format!("aur/{n}")),
                "{n}: {:?}",
                pkgs.installed.borrow()
            );
            assert!(applied.installed.contains(&n.to_string()), "{n}");
        }
        assert!(!applied.message.contains("AUR"), "{}", applied.message);

        let b = Bench::new("game-session-fails");
        plasma_profile(&b);
        let pkgs = Pkgs::new(&have);
        *pkgs.aur_fails.borrow_mut() = Some("the build failed".into());
        let (r, _) = run_apply_with(&b, "kde", "steamos", &game, &pkgs, &|_| true, false, &[]);
        let applied = r.unwrap();
        assert!(
            applied.message.contains(
                "gamescope-session-git, gamescope-session-steam-git was not built from the AUR \
                 (the build failed), so what it gives is left out."
            ),
            "{}",
            applied.message
        );
        assert!(
            !applied
                .installed
                .iter()
                .any(|n| n.starts_with("gamescope-session")),
            "{:?}",
            applied.installed
        );
    }

    /// Garuda on Plasma: every AUR build fails — the look is still applied
    /// without those parts, and the result names them.
    #[test]
    fn garuda_failed_aur_builds_leave_the_look_applied() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        let b = Bench::new("garuda-aur-fails");
        plasma_profile(&b);
        let pkgs = Pkgs::new(&[("libplasma", "libplasma")]);
        *pkgs.aur_fails.borrow_mut() = Some("the build failed".into());
        let (r, _) = run_apply(&b, "kde", "garuda-dr460nized", &pkgs, &|_| true, false, &[]);
        let applied = r.unwrap();
        for p in [
            "plasma6-applets-panel-colorizer",
            "plasma6-applets-window-title",
            "plasma6-wallpapers-blurredwallpaper",
        ] {
            assert!(
                applied.message.contains(&format!(
                    "{p} was not built from the AUR (the build failed), so what it gives is left out."
                )),
                "{p}: {}",
                applied.message
            );
        }
        assert!(
            !pkgs
                .installed
                .borrow()
                .iter()
                .any(|n| n.starts_with("aur/")),
            "{:?}",
            pkgs.installed.borrow()
        );
    }

    /// Which AUR packages are built and why the others are not.
    #[test]
    fn aur_build_refusal_reasons() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        use dl::AurCheck;
        let table = [("alive", AurCheck::Alive), ("orphan", AurCheck::Orphan)];
        let v = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let b = Bench::new("aur-refusal");
        let mut t = b.target("mate");
        assert_eq!(dl::aur_build_refusal("r", &v(&["alive"]), &t, &table), None);
        let why = dl::aur_build_refusal("r", &v(&["alive", "orphan"]), &t, &table).unwrap();
        assert!(why.contains("orphan has no maintainer in AUR"), "{why}");
        let why = dl::aur_build_refusal("r", &v(&["unknown"]), &t, &table).unwrap();
        assert!(why.contains("has not checked"), "{why}");
        // The real table: every look package is checked and alive.
        for n in [
            "mate-menu",
            "gamescope-session-git",
            "gamescope-session-steam-git",
        ] {
            assert_eq!(
                dl::aur_build_refusal("r", &v(&[n]), &t, dl::AUR_CHECKED),
                None,
                "{n}"
            );
        }
        t.wayland = true;
        assert!(dl::aur_build_refusal(dl::COMPIZ_ROLE, &v(&["compiz"]), &t, &table).is_some());
        assert_eq!(dl::aur_build_refusal("r", &v(&["alive"]), &t, &table), None);
        t.aur_helper = None;
        let why = dl::aur_build_refusal("r", &v(&["alive"]), &t, &table).unwrap();
        assert!(why.contains("no AUR helper"), "{why}");
    }

    /// Every AUR package a look may need has been checked by hand
    /// (`distro_looks::AUR_CHECKED`): a new one is not built until it is.
    #[test]
    fn every_look_aur_package_is_checked() {
        for id in dl::all_builtin_ids() {
            for dep in &look(id).pkg.requires.packages {
                for n in dep
                    .names
                    .get("aur")
                    .and_then(|v| v.as_array())
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str())
                {
                    assert!(
                        dl::AUR_CHECKED.iter().any(|(p, _)| *p == n),
                        "{id}: {n} не проверен"
                    );
                }
            }
        }
    }

    /// All file modes under `dir` that still have an executable bit.
    fn executables(dir: &Path) -> Vec<String> {
        use std::os::unix::fs::PermissionsExt;
        let mut out = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let md = std::fs::symlink_metadata(e.path()).unwrap();
                if md.is_dir() {
                    stack.push(e.path());
                } else if md.is_file() && md.permissions().mode() & 0o111 != 0 {
                    out.push(e.path().display().to_string());
                }
            }
        }
        out
    }

    /// From the community themes only the GTK, Metacity and xfwm4 parts reach the
    /// profile: no Cinnamon/GNOME Shell/Unity parts (their menu logo and orbs), no
    /// author install scripts, no stale icon cache, no executable bits. The menu
    /// icon (`start-here`) is there only as the downloaded author's file inside the
    /// author's icon set. The theme name with spaces is set as one value.
    #[test]
    fn windows_looks_take_only_theme_parts_and_author_icons() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        for (id, theme, icons) in [
            ("windows-xp", "Windows XP Luna", "Windows-XP"),
            ("windows-7", "Windows-7", "Windows-7"),
        ] {
            let b = Bench::new(&format!("winparts-{id}"));
            mate_profile(&b);
            let before = b.snapshot();
            let pkgs = Pkgs::new(&[]);
            let (r, _) = run_apply(&b, "mate", id, &pkgs, &|_| true, false, &[]);
            r.unwrap_or_else(|e| panic!("{id}: {e}"));
            let data = b.home.join(".local/share");
            let t = data.join("themes").join(theme);
            for part in [
                "index.theme",
                "gtk-2.0",
                "gtk-3.0",
                "gtk-4.0",
                "metacity-1",
                "xfwm4",
            ] {
                assert!(t.join(part).exists(), "{id}: нет {part}");
            }
            for part in ["cinnamon", "gnome-shell", "unity"] {
                assert!(!t.join(part).exists(), "{id}: {part} попал в профиль");
            }
            let i = data.join("icons").join(icons);
            assert!(
                std::fs::read_dir(&i)
                    .unwrap()
                    .flatten()
                    .all(|e| e.file_name() != dl::PIN_MARK),
                "{id}: метка загрузки в теме"
            );
            for junk in [
                "icon-theme.cache",
                "install.sh",
                "PKGBUILD",
                ".SRCINFO",
                "llms.txt",
                "llms.md",
                ".gitignore",
                "preview.png",
            ] {
                assert!(!i.join(junk).exists(), "{id}: {junk} попал в профиль");
            }
            let index = std::fs::read_to_string(i.join("index.theme")).unwrap();
            assert!(index.contains("Inherits=Adwaita,hicolor"), "{id}: {index}");
            let exec = executables(&data);
            assert!(
                exec.is_empty(),
                "{id}: исполняемые файлы в профиле: {exec:?}"
            );
            let start_here: Vec<PathBuf> = {
                let mut out = Vec::new();
                // The profile only: the download cache keeps the author's archive as downloaded.
                let mut stack = vec![data.clone(), b.home.join(".config")];
                while let Some(d) = stack.pop() {
                    for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                        if e.path().is_dir() {
                            stack.push(e.path());
                        } else if e.file_name().to_string_lossy().starts_with("start-here") {
                            out.push(e.path());
                        }
                    }
                }
                out
            };
            assert_eq!(start_here.len(), 1, "{id}: {start_here:?}");
            assert!(
                start_here[0].starts_with(&i),
                "{id}: значок меню вне набора автора: {start_here:?}"
            );
            assert_eq!(
                std::fs::read_to_string(&start_here[0]).unwrap(),
                "author-logo",
                "{id}: это не скачанный файл автора"
            );
            assert_eq!(
                std::fs::read_to_string(b.home.join(".gsstore/org.mate.interface/gtk-theme"))
                    .unwrap(),
                theme,
                "{id}"
            );
            assert_eq!(
                std::fs::read_to_string(b.home.join(".gsstore/org.mate.Marco.general/theme"))
                    .unwrap(),
                theme,
                "{id}"
            );
            run_revert(&b, "mate", id);
            assert_eq!(
                b.snapshot(),
                before,
                "{id}: «Вернуть как было» не вернуло профиль"
            );
        }
    }

    fn sway_profile(b: &Bench) {
        b.put(".config/sway/config", "set $mod Mod4\n");
        b.put(
            ".config/gtk-3.0/settings.ini",
            "[Settings]\ngtk-theme-name=Adwaita\n",
        );
    }

    #[test]
    fn golden_garuda_on_sway() {
        check_golden("sway", "garuda-dr460nized", &sway_profile, NON_KDE_HAVE);
    }

    #[test]
    fn golden_steamos_on_sway() {
        check_golden("sway", "steamos", &sway_profile, NON_KDE_HAVE);
    }

    /// Desktops where Compiz replaces the window manager: the desktop, the profile
    /// before applying, the former manager and where the "session key" lies.
    const COMPIZ_DESKS: &[(&str, fn(&Bench), &str, &str)] = &[
        (
            "mate",
            mate_profile,
            "Marco",
            ".gsstore/org.mate.session.required-components/windowmanager",
        ),
        (
            "xfce",
            xfce_profile,
            "xfwm4",
            ".config/autostart/rexon-compiz.desktop",
        ),
    ];

    /// Compiz crashed after launch: the former manager is back, the session is untouched,
    /// the rest of the image is applied, the reason is named; the restore is byte for byte.
    #[test]
    fn compiz_that_dies_gives_the_window_manager_back() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        for &(de, profile, wm, session_key) in COMPIZ_DESKS {
            let b = Bench::new(&format!("compiz-dies-{de}"));
            profile(&b);
            b.fake("pgrep", "exit 1");
            let before = b.snapshot();
            let pkgs = Pkgs::new(&[]);
            let (r, _) = run_apply(&b, de, "garuda-dr460nized", &pkgs, &|_| true, false, &[]);
            let applied = r.unwrap();
            assert!(
                applied
                    .notes
                    .iter()
                    .any(|n| n.contains(&format!("switched back to {wm}"))),
                "{de}: {:?}",
                applied.notes
            );
            let back = format!("setsid -f {} --replace", wm.to_lowercase());
            assert!(
                b.calls().lines().any(|l| l.starts_with(&back)),
                "{de}: {}",
                b.calls()
            );
            assert!(
                !b.home.join(session_key).exists(),
                "{de}: сеанс не должен звать Compiz"
            );
            let theme_set = match de {
                "mate" => b
                    .home
                    .join(".gsstore/org.mate.interface/gtk-theme")
                    .exists(),
                _ => b.home.join(".xfstore/xsettings/Net/ThemeName").exists(),
            };
            assert!(theme_set, "{de}: остальное образа применено");
            run_revert(&b, de, "garuda-dr460nized");
            assert_eq!(
                b.snapshot(),
                before,
                "{de}: профиль после «Вернуть как было» не совпал побайтно"
            );
        }
    }

    /// A virtual machine without a 3D probe and software rendering (llvmpipe):
    /// Compiz is not enabled at all, the former manager stays.
    #[test]
    fn compiz_is_not_switched_on_without_real_3d() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        for &(de, profile, wm, session_key) in COMPIZ_DESKS {
            for (case, glx, virt, why) in [
                ("vm", "exit 1", Some("echo kvm"), "virtual machine (kvm)"),
                ("llvmpipe", "printf 'direct rendering: Yes\\nOpenGL renderer string: llvmpipe (LLVM 20.1.8, 256 bits)\\n'", None, "llvmpipe"),
            ] {
                let b = Bench::new(&format!("compiz-{case}-{de}"));
                profile(&b);
                b.fake("glxinfo", glx);
                if let Some(v) = virt {
                    b.fake("systemd-detect-virt", v);
                }
                let pkgs = Pkgs::new(&[]);
                let (r, _) = run_apply(&b, de, "garuda-dr460nized", &pkgs, &|_| true, false, &[]);
                let applied = r.unwrap();
                assert!(
                    applied.notes.iter().any(|n| n.contains(why) && n.contains(&format!("{wm} stays"))),
                    "{de}/{case}: {:?}",
                    applied.notes
                );
                assert!(!b.calls().contains("compiz --replace"), "{de}/{case}: {}", b.calls());
                assert!(!b.home.join(session_key).exists(), "{de}/{case}");
            }
        }
    }

    /// XFCE: Compiz passed the guards — autostart with xfwm4 as a fallback, frames from
    /// gtk-window-decorator via GNOME keys (the image theme, buttons on the left);
    /// «Вернуть как было» — xfwm4 back and the profile byte for byte.
    #[test]
    fn compiz_on_xfce_starts_from_autostart_and_reverts() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        let b = Bench::new("compiz-xfce");
        xfce_profile(&b);
        b.put(".gsstore/org.gnome.desktop.wm.preferences/theme", "Adwaita");
        let before = b.snapshot();
        let pkgs = Pkgs::new(&[]);
        let (r, _) = run_apply(
            &b,
            "xfce",
            "garuda-dr460nized",
            &pkgs,
            &|_| true,
            false,
            &[],
        );
        let applied = r.unwrap();
        assert!(
            !applied.notes.iter().any(|n| n.contains("switched back")),
            "{:?}",
            applied.notes
        );
        let autostart =
            std::fs::read_to_string(b.home.join(".config/autostart/rexon-compiz.desktop")).unwrap();
        assert!(autostart.contains("Exec=sh -c \"env -u SESSION_MANAGER compiz --replace ccp || exec xfwm4 --replace\""), "{autostart}");
        assert!(autostart.contains("OnlyShowIn=XFCE;"));
        let gs = |k: &str| {
            std::fs::read_to_string(
                b.home
                    .join(format!(".gsstore/org.gnome.desktop.wm.preferences/{k}")),
            )
            .unwrap()
        };
        assert_eq!(gs("theme"), "Sweet-Dark");
        assert_eq!(gs("button-layout"), "close,maximize,minimize:");
        let calls = b.calls();
        let start = calls
            .find("setsid -f env -u SESSION_MANAGER compiz --replace ccp")
            .expect("Compiz не запускался");
        assert!(
            calls.find("\ncp ").is_some_and(|c| c > start),
            "автозапуск — только после сторожа: {calls}"
        );
        assert!(
            !calls.lines().any(|l| l.starts_with("setsid -f xfwm4")),
            "{calls}"
        );
        assert!(
            !b.home.join(".xfstore/xfce4-session").exists(),
            "сеанс xfce4-session не трогается"
        );
        run_revert(&b, "xfce", "garuda-dr460nized");
        assert!(
            b.calls()
                .lines()
                .any(|l| l.starts_with("setsid -f xfwm4 --replace")),
            "{}",
            b.calls()
        );
        assert_eq!(
            b.snapshot(),
            before,
            "профиль после «Вернуть как было» не совпал побайтно"
        );
    }

    #[test]
    fn xfwm4_buttons_from_gtk_layout() {
        assert_eq!(dl::xfwm4_button_layout("close,maximize,minimize:"), "CMH|");
        assert_eq!(
            dl::xfwm4_button_layout("menu:minimize,maximize,close"),
            "O|HMC"
        );
    }

    #[test]
    fn golden_steamos_on_kde() {
        check_golden(
            "kde",
            "steamos",
            &plasma_profile,
            &[
                ("libplasma", "libplasma"),
                ("breeze-cursors", "breeze-cursors"),
            ],
        );
    }

    #[test]
    fn required_part_from_aur_only_refuses_whole_look() {
        // We check the refusal reason by the source (English) text.
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        // Garuda cursors are mandatory and taken from git, while icons are not; here
        // we check a total refusal on the mandatory SteamOS icons on an AUR-only
        // system: the name is not in the repositories.
        let b = Bench::new("required");
        let t = b.target("kde");
        let owner = |n: &str| (n == "libplasma").then(|| n.to_string());
        let no_repo = |_: &str| false;
        let no = |_: &str| false;
        let probes = Probes {
            owner_of: &owner,
            in_repos: &no_repo,
            extension_installed: &no,
        };
        match dl::plan(&look("steamos"), &t, &Request::default(), &probes) {
            Prepared::Refused { reason, .. } => assert!(reason.contains("icons"), "{reason}"),
            Prepared::Ready(p) => panic!("обязательные значки без пакета: {:?}", p.skipped),
        }
    }

    /// Profiles of the other supported desktops: the GTK theme and what the desktop writes itself.
    fn gnome_profile(b: &Bench) {
        b.put(".gsstore/org.gnome.desktop.interface/gtk-theme", "Adwaita");
        b.put(".gsstore/org.gnome.desktop.wm.preferences/theme", "Adwaita");
        b.put(
            ".config/gtk-3.0/settings.ini",
            "[Settings]\ngtk-theme-name=Adwaita\n",
        );
    }

    fn budgie_profile(b: &Bench) {
        b.put(".gsstore/org.gnome.desktop.interface/gtk-theme", "Materia");
        b.put(
            ".config/gtk-3.0/settings.ini",
            "[Settings]\ngtk-theme-name=Materia\n",
        );
    }

    fn lxqt_profile(b: &Bench) {
        b.put(".config/lxqt/lxqt.conf", "[General]\ntheme=frost\n");
        b.put(
            ".config/gtk-3.0/settings.ini",
            "[Settings]\ngtk-theme-name=Adwaita\n",
        );
    }

    fn hyprland_profile(b: &Bench) {
        b.put(".config/hypr/hyprland.conf", "$mod = SUPER\n");
        b.put(
            ".config/gtk-3.0/settings.ini",
            "[Settings]\ngtk-theme-name=Adwaita\n",
        );
    }

    /// All desktops on which the «Как в дистрибутиве» block gives «Применить»
    /// (`distro_looks::session_consumers`), with the profile before applying.
    const LOOK_DESKS: &[(&str, fn(&Bench))] = &[
        ("kde", plasma_profile),
        ("mate", mate_profile),
        ("xfce", xfce_profile),
        ("cinnamon", cinnamon_profile),
        ("gnome", gnome_profile),
        ("budgie", budgie_profile),
        ("lxqt", lxqt_profile),
        ("sway", sway_profile),
        ("hyprland", hyprland_profile),
    ];

    /// The person's choices worth going through: the default style and each
    /// variant of the image's list property (for SteamOS — Vapor and VGUI2).
    fn look_requests(id: &str) -> Vec<(String, Request)> {
        let lk = look(id);
        let mut out = vec![("по умолчанию".to_string(), Request::default())];
        for (key, prop) in dl::choice_properties(&lk) {
            let options = serde_json::to_value(prop).unwrap();
            for opt in options
                .get("options")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let Some(v) = opt
                    .as_str()
                    .or_else(|| opt.get("value").and_then(Value::as_str))
                else {
                    continue;
                };
                let mut values = PropValues::new();
                values.insert(key.to_string(), Value::String(v.to_string()));
                out.push((
                    format!("{key}={v}"),
                    Request {
                        values,
                        ..Default::default()
                    },
                ));
            }
        }
        out
    }

    /// The "image × desktop × style" matrix: the plan is built (not a refusal), every
    /// part that does not install is named with a reason, applying changes something in
    /// the profile, «Вернуть как было» restores the profile byte for byte and removes
    /// the "applied" mark; a repeated restore honestly says "nothing".
    #[test]
    fn every_look_on_every_desktop_applies_and_reverts_byte_for_byte() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        for &id in LOOKS {
            for (choice, req) in look_requests(id) {
                for &(de, profile) in LOOK_DESKS {
                    let tag = format!("{id}/{de}/{choice}");
                    let b = Bench::new(&format!(
                        "matrix-{id}-{de}-{}",
                        choice.replace(['=', ' '], "-")
                    ));
                    profile(&b);
                    let before = b.snapshot();
                    let pkgs = Pkgs::new(&[
                        ("libplasma", "libplasma"),
                        ("breeze-cursors", "breeze-cursors"),
                    ]);
                    let t = b.target(de);
                    let owner = |n: &str| pkgs.owner(n);
                    let yes = |_: &str| true;
                    let no = |_: &str| false;
                    let probes = Probes {
                        owner_of: &owner,
                        in_repos: &yes,
                        extension_installed: &no,
                    };
                    let plan = ready(dl::plan(&look(id), &t, &req, &probes));
                    assert!(!plan.items.is_empty(), "{tag}: в плане ни одной части");
                    for s in plan.skipped.iter().chain(&plan.covered).chain(&plan.limits) {
                        assert!(
                            !s.reason.trim().is_empty(),
                            "{tag}: «{}» без причины",
                            s.kind
                        );
                    }
                    assert!(
                        plan.skipped.iter().any(|s| s.kind == "game-session")
                            || !plan.items.iter().any(|i| i.kind == "game-session"),
                        "{tag}: игровой режим без согласия"
                    );
                    let (r, missing) = run_apply_with(&b, de, id, &req, &pkgs, &yes, false, &[]);
                    let applied = r.unwrap_or_else(|e| panic!("{tag}: {e}"));
                    assert!(!applied.message.trim().is_empty(), "{tag}: итог пуст");
                    if de == "kde" {
                        assert!(missing.is_empty(), "{tag}: команды вне стенда: {missing:?}");
                    }
                    assert_ne!(b.snapshot(), before, "{tag}: ничего не применилось");
                    assert!(
                        dl::is_applied(id, &t.rexon_dir()),
                        "{tag}: нет пометки «применён»"
                    );

                    let back = run_revert(&b, de, id);
                    assert!(
                        back.reverted && back.not_restored.is_empty(),
                        "{tag}: {back:?}"
                    );
                    assert_eq!(back.restart_shell, de == "kde", "{tag}");
                    let after = b.snapshot();
                    let diff: Vec<&String> = before
                        .keys()
                        .chain(after.keys())
                        .filter(|k| before.get(*k) != after.get(*k))
                        .collect();
                    let shown: Vec<(String, String, String)> = diff
                        .iter()
                        .filter(|k| !k.ends_with('/'))
                        .map(|k| {
                            let text = |m: &BTreeMap<String, Vec<u8>>| {
                                m.get(*k)
                                    .map(|v| String::from_utf8_lossy(v).into_owned())
                                    .unwrap_or_else(|| "<нет>".into())
                            };
                            (k.to_string(), text(&before), text(&after))
                        })
                        .collect();
                    assert!(diff.is_empty(), "{tag}: после «Вернуть как было» разошлось: {shown:#?}\nвозврат: {back:?}\nвызовы:\n{}", b.calls());
                    assert!(
                        !dl::is_applied(id, &t.rexon_dir()),
                        "{tag}: пометка «применён» осталась"
                    );
                    assert!(
                        pkgs.removed.borrow().is_empty(),
                        "{tag}: откат не снимает пакеты"
                    );

                    let again = run_revert(&b, de, id);
                    assert!(
                        !again.reverted,
                        "{tag}: второй возврат что-то нашёл: {again:?}"
                    );
                    assert_eq!(b.snapshot(), before, "{tag}: второй возврат тронул профиль");
                }
            }
        }
    }

    /// SteamOS game mode with consent: in the plan, AUR packages only with the
    /// `aur/` prefix, the ban on `jupiter-hw-support` and CachyOS sessions — on
    /// every desktop where the image is applied.
    #[test]
    fn steamos_game_mode_plan_on_every_desktop() {
        rexon_core::i18n::set_language(Some(rexon_core::i18n::SOURCE_LANGUAGE));
        for &(de, _) in LOOK_DESKS {
            let b = Bench::new(&format!("game-mode-{de}"));
            let t = b.target(de);
            let owner =
                |n: &str| (n == "libplasma" || n == "breeze-cursors").then(|| n.to_string());
            let yes = |_: &str| true;
            let no = |_: &str| false;
            let probes = Probes {
                owner_of: &owner,
                in_repos: &yes,
                extension_installed: &no,
            };
            let req = Request {
                enable: vec!["game-session".into()],
                ..Default::default()
            };
            let plan = ready(dl::plan(&look("steamos"), &t, &req, &probes));
            assert!(
                !plan
                    .skipped
                    .iter()
                    .any(|s| s.kind == "game-session" && s.reason == dl::not_chosen_reason()),
                "{de}: {:?}",
                plan.skipped
            );
            let aur: Vec<&String> = plan.aur.iter().flat_map(|a| &a.packages).collect();
            // The game session is built from AUR (the checkbox is the consent).
            let built: Vec<&String> = plan.aur_build.iter().flat_map(|a| &a.packages).collect();
            assert_eq!(
                built,
                ["gamescope-session-git", "gamescope-session-steam-git"],
                "{de}"
            );
            assert!(aur.iter().all(|n| n.starts_with("aur/")), "{de}: {aur:?}");
            assert!(
                !aur.iter()
                    .any(|n| n.contains("jupiter-hw-support")
                        || n.contains("gamescope-session-cachyos")),
                "{de}: {aur:?}"
            );
            assert!(
                !plan.install.iter().any(|d| serde_json::to_string(d)
                    .unwrap()
                    .contains("jupiter-hw-support")),
                "{de}"
            );
        }
    }
}
