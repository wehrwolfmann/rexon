//! Golden check of `app.rs` (the `--recover-kde` emergency rollback, shortcuts, login
//! hooks).
//!
//! `golden/app_cases.json` — the golden file. Once it was captured read-only from the live
//! `rexon.app` (the pure `_strip_fork_applets_text` on a synthetic
//! appletsrc, token detectors on edge-case lines, key tables of
//! fonts, KWin effects and single-tab flags). Since 02.10.2026 Python in
//! Rexon is only an archive: the snapshot is frozen and serves as Rust's OWN golden
//! reference, not a record of someone else's behaviour. There is nothing to recapture it with and no reason to —
//! a deliberate behaviour change edits the golden file as well.

mod i18n_pin;

use rexon_core::app;
use rexon_core::i18n;
use serde_json::Value;

fn fx() -> Value {
    serde_json::from_str(include_str!("golden/app_cases.json")).unwrap()
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}

fn strs(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(s).collect()
}

#[test]
fn strip_fork_applets_cases() {
    let g = fx();
    for case in ["strip_full", "strip_none", "strip_preamble", "strip_empty"] {
        let c = &g[case];
        let (out, removed) = app::strip_fork_applets(s(&c["in"]));
        assert_eq!(out, s(&c["out"]), "текст после чистки [{case}]");
        assert_eq!(removed, strs(&c["removed"]), "удалённые plugin [{case}]");
    }
}

/// Without fork applets the text must come back BYTE FOR BYTE as the original: the panel
/// file is rewritten only when there is something to remove.
#[test]
fn strip_is_identity_without_fork() {
    let g = fx();
    let src = s(&g["strip_none"]["in"]);
    let (out, removed) = app::strip_fork_applets(src);
    assert_eq!(out, src);
    assert!(removed.is_empty());
}

/// A fork applet's section is dropped together with its nested subsections, while
/// the neighbouring stock systemtray and its extraItems stay untouched.
#[test]
fn strip_keeps_stock_applets() {
    let g = fx();
    let (out, removed) = app::strip_fork_applets(s(&g["strip_full"]["in"]));
    assert_eq!(
        removed.len(),
        2,
        "должно уйти два форк-апплета: {removed:?}"
    );
    assert!(!out.contains("SevenStart"), "остался форк-апплет");
    assert!(!out.contains("aeroshell"), "остался форк-апплет");
    assert!(
        !out.contains("favoritesPortedToKAstats"),
        "осиротевшая подсекция форк-апплета не удалена"
    );
    assert!(
        out.contains("org.kde.plasma.systemtray"),
        "снесён systemtray"
    );
    assert!(
        out.contains("org.kde.plasma.battery"),
        "снесены extraItems системного лотка"
    );
    assert!(
        out.contains("org.kde.plasma.kickoff"),
        "снесён стоковый kickoff"
    );
}

#[test]
fn fork_token_detection() {
    let g = fx();
    for (text, want) in g["fork_token"].as_object().unwrap() {
        assert_eq!(
            app::has_fork_token(text),
            want.as_bool().unwrap(),
            "строка {text:?}"
        );
    }
}

#[test]
fn kvantum_aero_detection() {
    let g = fx();
    for (theme, want) in g["kvantum_aero"].as_object().unwrap() {
        assert_eq!(
            app::is_aero_kvantum_theme(theme),
            want.as_bool().unwrap(),
            "тема {theme:?}"
        );
    }
}

#[test]
fn reset_tables() {
    let g = fx();
    assert_eq!(app::KDE_FONT_KEYS, strs(&g["font_keys"]).as_slice());
    assert_eq!(app::KWIN_FORK_EFFECTS, strs(&g["kwin_effects"]).as_slice());

    // argv are built from these same tables — we check the shape on the first element.
    let fonts = app::kde_font_reset_argv("kwriteconfig6");
    assert_eq!(fonts.len(), app::KDE_FONT_KEYS.len());
    assert_eq!(
        fonts[0],
        vec![
            "kwriteconfig6",
            "--file",
            "kdeglobals",
            "--group",
            "General",
            "--key",
            "font",
            "--delete"
        ]
    );
    let effects = app::kwin_effect_reset_argv("kwriteconfig5");
    assert_eq!(effects.len(), app::KWIN_FORK_EFFECTS.len());
    assert_eq!(
        effects[0],
        vec![
            "kwriteconfig5",
            "--file",
            "kwinrc",
            "--group",
            "Plugins",
            "--key",
            "aeroglassblurEnabled",
            "--delete"
        ]
    );
    assert_eq!(
        app::kwin_reconfigure_argv("qdbus6"),
        vec![
            "qdbus6",
            "org.kde.KWin",
            "/KWin",
            "org.kde.KWin.reconfigure"
        ]
    );
    assert_eq!(
        app::widget_style_breeze_argv("kwriteconfig6"),
        vec![
            "kwriteconfig6",
            "--file",
            "kdeglobals",
            "--group",
            "KDE",
            "--key",
            "widgetStyle",
            "Breeze"
        ]
    );
}

#[test]
fn single_tab_table_matches_original() {
    let g = fx();
    let want = g["single_tab_flags"].as_object().unwrap();
    assert_eq!(app::SINGLE_TAB_FLAGS.len(), want.len(), "число вкладок");
    for (flag, module) in app::SINGLE_TAB_FLAGS {
        assert_eq!(
            want.get(*flag).map(s),
            Some(*module),
            "модуль вкладки {flag}"
        );
    }
}

#[test]
fn cli_routing() {
    use app::Route;
    let args = |xs: &[&str]| -> Vec<String> { xs.iter().map(|s| (*s).to_string()).collect() };

    assert_eq!(app::route(&args(&[])), Route::MainWindow);
    assert_eq!(app::route(&args(&["--qt"])), Route::MainWindow);
    assert_eq!(
        app::route(&args(&["--apply-defaults"])),
        Route::ApplyDefaults
    );
    assert_eq!(app::route(&args(&["--sanitize-gtk"])), Route::SanitizeGtk);
    assert_eq!(
        app::route(&args(&["--session-splash"])),
        Route::SessionSplash
    );
    assert_eq!(app::route(&args(&["--recover-kde"])), Route::RecoverKde);
    assert_eq!(
        app::route(&args(&["--settings-qt"])),
        Route::SingleTab {
            module: "rexon.qt_settings.app"
        }
    );

    // Priority as in the original: service hooks before UI, tabs before
    // the splash and the emergency rollback.
    assert_eq!(
        app::route(&args(&["--recover-kde", "--apply-defaults"])),
        Route::ApplyDefaults
    );
    assert_eq!(
        app::route(&args(&["--recover-kde", "--compare-qt"])),
        Route::SingleTab {
            module: "rexon.qt_compare.app"
        }
    );
    // Several tabs at once — the first in the table wins.
    assert_eq!(
        app::route(&args(&["--desktops-qt", "--appearance-qt"])),
        Route::SingleTab {
            module: "rexon.appearance_page"
        }
    );
    // An unknown flag does not change the route.
    assert_eq!(app::route(&args(&["--чего-то-нет"])), Route::MainWindow);
}

#[test]
fn main_window_args_drop_legacy_alias() {
    let args: Vec<String> = ["--qt", "--verbose", "путь/файл"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    assert_eq!(app::main_window_args(&args), vec!["--verbose", "путь/файл"]);
}

// ============================================================================
// Desktop shortcuts: `--page=<name>`
// ============================================================================

#[test]
fn start_page_targets() {
    let one = |flag: &str| app::start_page(&[flag.to_string()]);
    assert_eq!(one("--page=install"), Some(("desktops", "")));
    assert_eq!(one("--page=backups"), Some(("settings", "")));
    assert_eq!(one("--page=compare"), Some(("desktops", "compare")));
    // Case and spaces arrive from foreign files — we must not fail on them.
    assert_eq!(one("--page=Backups"), Some(("settings", "")));
    // An unfamiliar name and a missing flag both mean "the default
    // section": the window must open rather than refuse because of a typo.
    assert_eq!(one("--page=такого-нет"), None);
    assert_eq!(one("--tray"), None);
    assert_eq!(app::start_page(&[]), None);
}

/// A section from the table must exist in the window's composition, otherwise the shortcut leads
/// nowhere — and one could find that out only by eye.
#[test]
fn start_page_sections_exist() {
    for (page, section, _) in app::PAGE_TARGETS {
        assert!(
            rexon_core::qt_main::SECTIONS.contains(section),
            "--page={page} ведёт в раздел «{section}», которого нет в окне"
        );
    }
}

/// A guard against relapse: a `--page=` appeared in the shortcut without an entry in
/// the table — so a menu item again promises what the product does not do.
#[test]
fn launcher_promises_no_unknown_pages() {
    for entry in [inst::LaunchEntry::Python, rust_entry()] {
        let desktop = inst::desktop_content_for(&entry);
        let mut found = 0;
        for tail in desktop.split(app::PAGE_FLAG).skip(1) {
            let name: String = tail
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            found += 1;
            assert!(
                app::start_page(&[format!("{}{name}", app::PAGE_FLAG)]).is_some(),
                "ярлык зовёт --page={name}, а разбор такого имени не знает"
            );
        }
        assert_eq!(found, 3, "в ярлыке ожидались три быстрых действия --page=");
    }
}

// ============================================================================
// Shortcut and autostart entry: the Rust window, fallback to Python
// ============================================================================

use rexon_core::installer as inst;

const RUST_BIN: &str = "/usr/lib/rexon/rexon-main-window";

fn rust_entry() -> inst::LaunchEntry {
    inst::LaunchEntry::MainWindow(RUST_BIN.to_string())
}

/// `.desktop` groups: group name → key/value pairs.
fn groups(text: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut out: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push((name.to_string(), Vec::new()));
        } else if let Some((k, v)) = line.split_once('=') {
            out.last_mut()
                .expect("ключ до первой группы")
                .1
                .push((k.into(), v.into()));
        }
    }
    out
}

fn key<'a>(g: &'a [(String, String)], k: &str) -> Option<&'a str> {
    g.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.as_str())
}

fn argv(exec: &str) -> Vec<String> {
    exec.split_whitespace().map(str::to_string).collect()
}

#[test]
fn launcher_main_entry_is_rust_window() {
    let text = inst::desktop_content_for(&rust_entry());
    let g = groups(&text);
    assert_eq!(g[0].0, "Desktop Entry");
    assert_eq!(key(&g[0].1, "Exec"), Some(RUST_BIN));
    assert_eq!(key(&g[0].1, "TryExec"), Some(RUST_BIN));
    // X- keys are in the main group, not in the group of the last action.
    assert_eq!(key(&g[0].1, "X-GNOME-UsesNotifications"), Some("true"));
    for (name, keys) in &g[1..] {
        assert!(
            key(keys, "X-GNOME-UsesNotifications").is_none(),
            "X-ключ в [{name}]"
        );
    }
}

#[test]
fn quick_actions_go_to_rust_window_and_are_understood() {
    let text = inst::desktop_content_for(&rust_entry());
    let g = groups(&text);
    let actions = key(&g[0].1, "Actions").unwrap();
    for id in ["InstallDE", "Backup", "Compare", "Recover"] {
        let (_, keys) = g
            .iter()
            .find(|(n, _)| *n == format!("Desktop Action {id}"))
            .unwrap_or_else(|| panic!("нет действия {id}"));
        assert!(actions.split(';').any(|a| a == id), "{id} не в Actions");
        let args = argv(key(keys, "Exec").unwrap());
        assert_eq!(args[0], RUST_BIN, "действие {id} ушло не на Rust-окно");
        // The Rust binary understands the flag through the same door: either a window section or
        // a route without a window. A flag nobody understands is a lie.
        let rest = args[1..].to_vec();
        let understood = rexon_core::cli::start_section(&rest).is_some()
            || app::route(&rest) == app::Route::RecoverKde;
        assert!(
            understood,
            "Rust-окно не понимает {rest:?} из действия {id}"
        );
    }
    assert!(
        text.contains(&format!("\nExec={RUST_BIN} {}\n", app::RECOVER_KDE_FLAG)),
        "аварийный откат обязан идти на Rust-окно"
    );
}

/// ⭐ 16.09.2026: the «Rexon (классическое окно)» item is NO LONGER in the shortcut.
/// Neither the distro package nor a manual install ships the classic Python window:
/// the `rexon` command in both leads to the same Rust window, and the item
/// would open a copy of what the shortcut itself opens. The guard holds this for
/// any entry.
#[test]
fn launcher_has_no_classic_window_entry() {
    for entry in [rust_entry(), inst::LaunchEntry::Python] {
        let text = inst::desktop_content_for(&entry);
        let g = groups(&text);
        let actions = key(&g[0].1, "Actions").unwrap();
        assert_eq!(actions, "InstallDE;Backup;Compare;Recover;", "{entry:?}");
        assert!(!actions.split(';').any(|a| a == "Classic"), "{entry:?}");
        assert!(
            g.iter().all(|(n, _)| n != "Desktop Action Classic"),
            "{entry:?}"
        );
        assert!(!text.contains(inst::CLASSIC_WINDOW_ENTRY), "{entry:?}");
        assert!(
            !text.contains(rexon_core::single_instance::CLASSIC_FLAG),
            "{entry:?}"
        );
    }
}

#[test]
fn variable_fallback_leads_to_python() {
    let cands = vec![RUST_BIN.to_string()];
    let all = |_: &str| true;
    for v in ["python", "Python", " PYTHON\n"] {
        assert_eq!(
            inst::choose_launch_entry(Some(v), &cands, all),
            inst::LaunchEntry::Python,
            "REXON_ENTRY={v:?}"
        );
    }
    for v in [None, Some(""), Some("rust"), Some("pythonic")] {
        assert_eq!(
            inst::choose_launch_entry(v, &cands, all),
            rust_entry(),
            "{v:?}"
        );
    }
    assert_eq!(inst::ENTRY_ENV, "REXON_ENTRY");
}

#[test]
fn without_binary_launcher_written_for_python_not_broken() {
    let cands = inst::main_window_candidates(Some("/usr/bin:/usr/local/bin"), "", &[]);
    let entry = inst::choose_launch_entry(None, &cands, |_| false);
    assert_eq!(entry, inst::LaunchEntry::Python);
    let text = inst::desktop_content_for(&entry);
    assert!(!text.contains("rexon-main-window"));
    let g = groups(&text);
    assert_eq!(key(&g[0].1, "Exec"), Some("rexon"));
    assert_eq!(key(&g[0].1, "TryExec"), Some("rexon"));
    // The first EXECUTABLE candidate, not the first in the list.
    let e = inst::choose_launch_entry(None, &cands, |p| p == RUST_BIN);
    assert_eq!(e, rust_entry());
    // A path with a control character cannot be written to `.desktop` — it is skipped.
    let bad = vec!["/x\ny/rexon-main-window".to_string()];
    assert_eq!(
        inst::choose_launch_entry(None, &bad, |_| true),
        inst::LaunchEntry::Python
    );
}

#[test]
fn window_binary_candidates_in_order() {
    let c = inst::main_window_candidates(
        Some("/usr/local/bin:relative::/usr/bin/:/usr/local/bin"),
        "/home/u",
        &["/home/u/tree".to_string()],
    );
    assert_eq!(
        c,
        vec![
            "/usr/local/bin/rexon-main-window",
            "/usr/bin/rexon-main-window",
            inst::PACKAGE_MAIN_WINDOW,
            "/usr/local/lib/rexon/rexon-main-window",
            // Installing into the home folder — the same layout.
            "/home/u/.local/lib/rexon/rexon-main-window",
            "/home/u/tree/rust/target/release/rexon-main-window",
        ]
    );
    // A system install puts the window according to the package layout.
    assert_eq!(
        inst::main_window_candidates(None, "", &[]),
        vec![
            inst::PACKAGE_MAIN_WINDOW,
            "/usr/local/lib/rexon/rexon-main-window"
        ]
    );
}

#[test]
fn autostart_follows_launcher_rule() {
    use rexon_core::tray::autostart_exec;
    let cands = vec![RUST_BIN.to_string()];
    for (env, exists) in [(None, true), (Some("python"), true), (None, false)] {
        let entry = inst::choose_launch_entry(env, &cands, |_| exists);
        let desktop = groups(&inst::desktop_content_for(&entry));
        let main = argv(key(&desktop[0].1, "Exec").unwrap());
        let auto = autostart_exec(&entry, Some("/usr/local/bin/rexon"))
            .expect("лаунчер задан — заводить есть чем");
        let auto = argv(&auto);
        assert_eq!(auto.last().map(String::as_str), Some("--tray"));
        // The tray is the owner — there is no one to take the lock from.
        assert!(!auto
            .iter()
            .any(|a| a == rexon_core::single_instance::CLASSIC_FLAG));
        // One owner: the autostart program is the same as the shortcut's (for
        // the Python entry the shortcut calls `rexon` from PATH, the tray — the found path).
        match &entry {
            inst::LaunchEntry::MainWindow(p) => {
                assert_eq!(main[0], *p);
                assert_eq!(auto[0], *p);
            }
            inst::LaunchEntry::Python => {
                assert_eq!(main[0], "rexon");
                assert_eq!(auto[0], "/usr/local/bin/rexon");
            }
        }
    }
}

/// ⛔ Guard of the session login hooks: the defaults autostart (`--apply-defaults`),
/// the splash (`.desktop` and the hybrid unit, `--session-splash`) and the tray are written
/// by ONE entry choice. With the Rust entry they contain neither an interpreter nor
/// the `rexon` module, and the window binary understands the flag itself; with the fallback to Python —
/// the former lines.
#[test]
fn login_hooks_without_python_for_rust_entry() {
    use rexon_core::{appdefaults as ad, session_splash as ss, tray};
    const PY_MARKS: [&str; 4] = ["python", "-m rexon", "from rexon", "import rexon"];
    let cands = vec![RUST_BIN.to_string()];
    let launcher = Some("/usr/local/bin/rexon");
    let py = "/usr/bin/python3";
    for (env, exists) in [(None, true), (Some("python"), true), (None, false)] {
        let entry = inst::choose_launch_entry(env, &cands, |_| exists);
        let hooks = [
            (
                "дефолты",
                ad::autostart_desktop_content(
                    &ad::autostart_exec_for(&entry, launcher, Some("/opt/self")).unwrap(),
                ),
                "--apply-defaults",
            ),
            (
                "заставка, .desktop",
                ss::autostart_desktop_content(&ss::desktop_launcher_exec(&entry, launcher, py)),
                ss::SESSION_SPLASH_FLAG,
            ),
            (
                "заставка, юнит",
                ss::systemd_unit_content(&ss::unit_launcher_exec(&entry, launcher, py)),
                ss::SESSION_SPLASH_FLAG,
            ),
            (
                "лоток",
                tray::autostart_desktop_content(&tray::autostart_exec(&entry, launcher).unwrap()),
                tray::START_HIDDEN_FLAG,
            ),
        ];
        for (name, text, flag) in hooks {
            let cmd = text
                .lines()
                .find_map(|l| {
                    l.strip_prefix("Exec=")
                        .or_else(|| l.strip_prefix("ExecStart="))
                })
                .unwrap_or_else(|| panic!("{name}: нет строки запуска\n{text}"));
            let args = argv(cmd);
            assert_eq!(args.last().map(String::as_str), Some(flag), "{name}: {cmd}");
            match &entry {
                inst::LaunchEntry::MainWindow(p) => {
                    assert_eq!(args[0], *p, "{name}");
                    for m in PY_MARKS {
                        assert!(
                            !text.contains(m),
                            "{name} при Rust-входе несёт «{m}»:\n{text}"
                        );
                    }
                    if flag != tray::START_HIDDEN_FLAG {
                        assert_ne!(
                            app::route(&args[1..]),
                            app::Route::MainWindow,
                            "{name}: Rust-окно не понимает {flag}"
                        );
                    }
                }
                inst::LaunchEntry::Python => assert_eq!(args[0], "/usr/local/bin/rexon", "{name}"),
            }
        }
    }
    assert_eq!(
        app::route(&["--apply-defaults".to_string()]),
        app::Route::ApplyDefaults
    );
    assert_eq!(
        app::route(&[ss::SESSION_SPLASH_FLAG.to_string()]),
        app::Route::SessionSplash
    );

    // ⛔A fallback without a launcher is NOT a line through an interpreter but empty: there is
    // nothing to write. Previously this produced `python3 -m rexon.app --session-splash`
    // — a command that autostart and the unit run without a working directory,
    // while the system interpreter's `sys.path` has no `rexon` package: the splash
    // silently did not show at login (fixed 16.09.2026, block H).
    let python = inst::LaunchEntry::Python;
    for got in [
        ss::desktop_launcher_exec(&python, None, py),
        ss::unit_launcher_exec(&python, None, py),
        ss::launcher_exec(None, py),
        ss::launcher_exec(Some("  "), py),
    ] {
        assert_eq!(
            got, "",
            "откат без лаунчера обязан молчать, а не звать python"
        );
    }
    assert_eq!(tray::autostart_exec(&python, None), None);
    // The defaults have their own last link — the running Rexon binary ITSELF:
    // it handles `--apply-defaults`, no intermediary is needed.
    assert_eq!(
        ad::autostart_exec_for(&python, None, Some("/opt/rexon/bin/rexon")).as_deref(),
        Some("/opt/rexon/bin/rexon")
    );
    assert_eq!(ad::autostart_exec_for(&python, Some(""), None), None);
    // The launcher was found — all three hooks call IT, by full path.
    assert_eq!(
        ss::desktop_launcher_exec(&python, launcher, py),
        "/usr/local/bin/rexon --session-splash"
    );
    assert_eq!(
        tray::autostart_exec(&python, launcher).as_deref(),
        Some("/usr/local/bin/rexon --tray")
    );
    assert_eq!(
        ad::autostart_exec_for(&python, launcher, None).as_deref(),
        Some("/usr/local/bin/rexon")
    );

    // Quoting: `.desktop` and systemd have different rules.
    let odd = inst::LaunchEntry::MainWindow("/home/u/Rexon v5/rexon-main-window".into());
    assert_eq!(
        ss::desktop_launcher_exec(&odd, None, py),
        "\"/home/u/Rexon v5/rexon-main-window\" --session-splash"
    );
    assert_eq!(
        ss::unit_launcher_exec(&odd, None, py),
        "\"/home/u/Rexon v5/rexon-main-window\" --session-splash"
    );
    assert_eq!(
        ad::autostart_exec_for(&odd, None, None).as_deref(),
        Some("\"/home/u/Rexon v5/rexon-main-window\"")
    );
    let weird = inst::LaunchEntry::MainWindow("/a$b \"c\"\\d/rexon-main-window".into());
    assert_eq!(
        ss::unit_launcher_exec(&weird, None, py),
        "\"/a$$b \\\"c\\\"\\\\d/rexon-main-window\" --session-splash"
    );
    assert_eq!(ss::systemd_exec_arg("/a%b/x"), "/a%%b/x");
    assert_eq!(ss::systemd_exec_arg(RUST_BIN), RUST_BIN);
}

#[test]
fn path_with_space_is_quoted() {
    assert_eq!(inst::desktop_exec_arg("/usr/bin/x"), "/usr/bin/x");
    assert_eq!(inst::desktop_exec_arg("/опт/Загрузки/x"), "/опт/Загрузки/x");
    assert_eq!(inst::desktop_exec_arg("/a b/x"), "\"/a b/x\"");
    assert_eq!(inst::desktop_exec_arg("/a$b/x"), "\"/a\\\\$b/x\"");
    assert_eq!(inst::desktop_exec_arg("/a%b/x"), "/a%%b/x");
    let e = inst::LaunchEntry::MainWindow("/a b/rexon-main-window".into());
    assert_eq!(e.exec(&["--tray"]), "\"/a b/rexon-main-window\" --tray");
    assert_eq!(e.try_exec(), "/a b/rexon-main-window");
}

/// The generated shortcuts pass `desktop-file-validate` — on both entries
/// and on a path with a space and Cyrillic. The directory is in the build's temporary directory
/// (under `rust/target`), not in `/tmp`. No utility — the test says so
/// out loud instead of quietly turning green.
#[test]
fn launchers_pass_desktop_file_validate() {
    let Ok(out) = std::process::Command::new("desktop-file-validate")
        .arg("--help")
        .output()
    else {
        eprintln!("НЕ ПРОВЕРЕНО: desktop-file-validate не установлен");
        return;
    };
    assert!(out.status.success());
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("desktop-validate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let entries = [
        inst::LaunchEntry::Python,
        rust_entry(),
        inst::LaunchEntry::MainWindow("/home/u/Загрузки/Rexon v5/rexon-main-window".into()),
    ];
    for (i, entry) in entries.iter().enumerate() {
        for (kind, text) in [
            ("rexon", inst::desktop_content_for(entry)),
            ("rexon-recover", inst::recover_desktop_content_for(entry)),
        ] {
            let path = dir.join(format!("{kind}-{i}.desktop"));
            std::fs::write(&path, &text).unwrap();
            let r = std::process::Command::new("desktop-file-validate")
                .arg(&path)
                .output()
                .unwrap();
            let said = String::from_utf8_lossy(&r.stdout).to_string()
                + &String::from_utf8_lossy(&r.stderr);
            assert!(
                r.status.success() && said.trim().is_empty(),
                "{kind} {entry:?}: {said}"
            );
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The package's shortcuts are printed by the core generator (`desktop-entry --package`), and
/// the PKGBUILD installs the window binary exactly where this shortcut leads.
///
/// Previously the package shipped a static copy of `rexon.desktop`, and it fell behind on
/// the very first edit of the generator: the package shortcut stayed on the Python entry. The test
/// turns red if (a) the printing program diverges from the generator, (b)
/// the static copy returns to the package, (c) the window install path in the PKGBUILD
/// diverges from [`inst::PACKAGE_MAIN_WINDOW`].
#[test]
fn package_launchers_printed_by_core_generator() {
    let run = |args: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_desktop-entry"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    let package = inst::LaunchEntry::MainWindow(inst::PACKAGE_MAIN_WINDOW.to_string());
    assert_eq!(run(&["--package"]), inst::desktop_content_for(&package));
    assert_eq!(
        run(&["--package", "--recover"]),
        inst::recover_desktop_content_for(&package)
    );
    assert_eq!(
        run(&["--python"]),
        inst::desktop_content_for(&inst::LaunchEntry::Python)
    );
    let odd = "/home/u/Загрузки/Rexon v5/rexon-main-window";
    assert_eq!(
        run(&["--main-window", odd]),
        inst::desktop_content_for(&inst::LaunchEntry::MainWindow(odd.into()))
    );
    // Autostart is printed by the same functions the tray checkbox writes it with:
    // the shortcut and autostart must lead to one entry.
    let window_autostart = run(&["--main-window", odd, "--autostart"]);
    assert_eq!(
        window_autostart,
        rexon_core::tray::autostart_desktop_content(
            &rexon_core::tray::autostart_exec(&inst::LaunchEntry::MainWindow(odd.into()), None)
                .unwrap()
        )
    );
    assert!(
        window_autostart.contains(rexon_core::tray::START_HIDDEN_FLAG),
        "автозапуск Rust-окна без скрытого старта: {window_autostart}"
    );
    assert_eq!(
        run(&["--python", "--autostart"]),
        rexon_core::tray::autostart_desktop_content(
            &rexon_core::tray::autostart_exec(
                &inst::LaunchEntry::Python,
                Some(inst::PYTHON_ENTRY_CMD)
            )
            .unwrap()
        )
    );
    for bad in [
        &[][..],
        &["--package", "--python"],
        &["--main-window", "rel"],
        &["--x"],
        &["--package", "--recover", "--autostart"],
    ] {
        let st = std::process::Command::new(env!("CARGO_BIN_EXE_desktop-entry"))
            .args(bad)
            .output()
            .unwrap()
            .status;
        assert_eq!(st.code(), Some(2), "{bad:?}");
    }

    let aur = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/aur");
    let pkgbuild = packaging_recipe();
    for name in ["rexon.desktop", "rexon-recover.desktop"] {
        assert!(
            !aur.join(name).exists(),
            "статичная копия {name} вернулась в пакет"
        );
    }
    assert!(
        pkgbuild.contains("desktop-entry --package"),
        "PKGBUILD не печатает ярлык ядром"
    );
    assert!(
        pkgbuild.contains(&format!("\"$pkgdir{}\"", inst::PACKAGE_MAIN_WINDOW)),
        "PKGBUILD ставит окно не туда, куда ведёт ярлык ({})",
        inst::PACKAGE_MAIN_WINDOW
    );
}

/// The package ships both QML plugins of the wallpaper tab, and the `Qcm.Material` revision in
/// it is the same as the one written next to the vendor code.
///
/// Without both plugins `qml_modules::qml_plugins_ready` says "no", and
/// the vendor pages do not load in any window. A drifted pin is the most
/// unpleasant case: the QML is new, the library is old, and it can be seen only
/// by eye on the live page.
#[test]
fn wallpaper_tab_plugins_ship_in_package() {
    use rexon_core::qml_modules as qm;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let pkgbuild = packaging_recipe();

    let want = std::fs::read_to_string(
        root.join("data/qt_wallpaper_engine/qml_ui/waywallen/ui/QML_MATERIAL_PIN"),
    )
    .unwrap();
    let want = want.trim();
    assert!(
        pkgbuild.contains(&format!("_qm_pin={want}")),
        "пин Qcm.Material в PKGBUILD разошёлся с вендорным ({want})"
    );
    assert!(
        pkgbuild.contains("#commit=${_qm_pin}"),
        "источник QmlMaterial не закреплён коммитом"
    );
    // The module directory and both plugins — by names from the core, not retyped by hand.
    assert!(
        pkgbuild.contains(&format!("$pkgdir{}", qm::SYSTEM_MODULE_DIRS[0])),
        "пакет кладёт QML-модули не туда, где ядро их ищет ({})",
        qm::SYSTEM_MODULE_DIRS[0]
    );
    for rel in [qm::QCM_MATERIAL_REL, qm::WAYWALLEN_CONTROL_REL] {
        let (dir, _) = rel.rsplit_once('/').expect("у плагина есть каталог модуля");
        assert!(pkgbuild.contains(dir), "в PKGBUILD не назван модуль {dir}");
    }
}

/// The package recipe as a whole: the PKGBUILD and the build script it calls
/// (`scripts/package-build` stages the package; the literals the core checks live there).
fn packaging_recipe() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let pkgbuild = std::fs::read_to_string(root.join("packaging/aur/PKGBUILD")).unwrap();
    let script = std::fs::read_to_string(root.join("scripts/package-build")).unwrap();
    format!("{pkgbuild}\n{script}")
}

/// PKGBUILD arrays as makepkg sees them: `file` (relative to the repository root) is
/// executed by bash itself, with makepkg's `startdir` set to `startdir`.
/// Returns `name → values` for depends, makedepends, license, source,
/// sha256sums, noextract.
fn pkgbuild_arrays(
    file: &str,
    startdir: &str,
) -> std::collections::HashMap<&'static str, Vec<String>> {
    const NAMES: [&str; 6] = [
        "depends",
        "makedepends",
        "license",
        "source",
        "sha256sums",
        "noextract",
    ];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut cmd = std::process::Command::new("bash");
    // makepkg sets `CARCH` itself (for us — x86_64): the names of the
    // architecture-specific sources depend on it (`waywallen-kde-…-${CARCH}.zip`).
    cmd.env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("CARCH", "x86_64")
        .env("startdir", root.join(startdir))
        .arg("-c")
        .arg(
            r#"source "$1" || exit 1
for a in depends makedepends license source sha256sums noextract; do
  declare -n ref=$a
  for v in "${ref[@]}"; do printf '%s\t%s\n' "$a" "$v"; done
done"#,
        )
        .arg("pkgbuild")
        .arg(root.join(file));
    let out = cmd.output().expect("bash для чтения PKGBUILD");
    assert!(
        out.status.success(),
        "bash не прочёл {file}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut m: std::collections::HashMap<&'static str, Vec<String>> = Default::default();
    for line in String::from_utf8(out.stdout).unwrap().lines() {
        let (k, v) = line.split_once('\t').unwrap();
        let k = NAMES.into_iter().find(|n| *n == k).unwrap();
        m.entry(k).or_default().push(v.to_string());
    }
    m
}

/// The tag the protocol and the vendor interface were taken from (without `v`).
fn upstream_tag() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tag =
        std::fs::read_to_string(root.join("data/qt_wallpaper_engine/proto/UPSTREAM_TAG")).unwrap();
    tag.split_whitespace()
        .next()
        .unwrap()
        .trim_start_matches('v')
        .to_string()
}

/// The default wallpaper engine is separate distro packages (since 30.10.2026),
/// not an embedded AppImage; `.SRCINFO` describes it the same way.
///
/// Each condition is a separate breakage: the daemon's lower bound diverged from the
/// tag the protocol and interface were taken from — the package promises to work with
/// a daemon the core does not understand; the AppImage or the OWE source archive
/// leaked into the default variant — again something the distro
/// maintainers will not let in; the core looks for the daemon not where the
/// `waywallen` package puts it.
#[test]
fn packaged_engine_comes_from_system_packages() {
    use rexon_core::we_client as wc;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let pkgbuild = std::fs::read_to_string(root.join("packaging/aur/PKGBUILD")).unwrap();
    let release = std::fs::read_to_string(root.join("packaging/rexon/PKGBUILD")).unwrap();
    let tag = upstream_tag();
    assert!(
        pkgbuild.contains(&format!("\n_ww_min={tag}\n"))
            && release.contains(&format!("\n_ww_min={tag}\n")),
        "_ww_min в PKGBUILD разошёлся с proto/UPSTREAM_TAG ({tag})"
    );
    assert!(
        pkgbuild.contains("\n_owe_min="),
        "нет нижней границы плагина"
    );
    // Variables come before depends: bash expands the array at assignment time.
    let at = |needle: &str| {
        pkgbuild
            .find(needle)
            .unwrap_or_else(|| panic!("нет {needle}"))
    };
    assert!(at("\n_ww_min=") < at("depends=(") && at("\n_owe_min=") < at("depends=("));
    // The distribution recipe has no switch to the bundled engine: that is a separate file.
    for text in [&pkgbuild, &release] {
        assert!(!text.contains("REXON_BUNDLED_ENGINE") && !text.contains("AppImage"));
    }

    let unset = pkgbuild_arrays("packaging/aur/PKGBUILD", "packaging/aur");
    let rel = pkgbuild_arrays("packaging/rexon/PKGBUILD", "packaging/rexon");
    for k in ["depends", "makedepends", "license"] {
        assert_eq!(unset[k], rel[k], "{k} разошлись у rexon и rexon-git");
    }
    let deps = &unset["depends"];
    // Unversioned: waywallen-bin provides `waywallen` without a version, and
    // pacman does not count that for `waywallen>=…` (0.1.3-1 did not install).
    assert!(
        deps.iter().any(|d| d == "waywallen"),
        "нет зависимости на пакет демона (без версии): {deps:?}"
    );
    assert!(
        deps.iter().any(|d| d == "open-wallpaper-engine"),
        "нет зависимости на пакет Open Wallpaper Engine (без версии): {deps:?}"
    );
    for gone in ["fuse3", "at-spi2-core"] {
        assert!(
            !deps.iter().any(|d| d == gone),
            "в варианте по умолчанию лишняя зависимость {gone}"
        );
    }
    assert!(!unset["license"].iter().any(|l| l == "GPL-2.0-only"));
    assert!(
        !unset["source"]
            .iter()
            .any(|s| s.contains("AppImage") || s.contains("open-wallpaper-engine")),
        "в источники по умолчанию просочился вшитый движок: {:?}",
        unset["source"]
    );
    assert_eq!(unset["source"].len(), unset["sha256sums"].len());

    // .SRCINFO describes exactly the default variant.
    let srcinfo = std::fs::read_to_string(root.join("packaging/aur/.SRCINFO")).unwrap();
    let field = |name: &str| -> Vec<String> {
        srcinfo
            .lines()
            .filter_map(|l| {
                l.trim()
                    .strip_prefix(&format!("{name} = "))
                    .map(str::to_string)
            })
            .collect()
    };
    assert_eq!(
        field("depends"),
        *deps,
        ".SRCINFO отстал от depends по умолчанию (makepkg --printsrcinfo)"
    );
    assert_eq!(
        field("source"),
        unset["source"],
        ".SRCINFO отстал от source по умолчанию"
    );
    assert_eq!(field("license"), unset["license"]);
    let srcinfo = std::fs::read_to_string(root.join("packaging/rexon/.SRCINFO")).unwrap();
    let field = |name: &str| -> Vec<String> {
        srcinfo
            .lines()
            .filter_map(|l| {
                l.trim()
                    .strip_prefix(&format!("{name} = "))
                    .map(str::to_string)
            })
            .collect()
    };
    assert_eq!(
        field("source"),
        rel["source"],
        "packaging/rexon/.SRCINFO отстал от source"
    );
    assert_eq!(
        field("depends"),
        rel["depends"],
        "packaging/rexon/.SRCINFO отстал от depends"
    );

    // The core looks for the engine where the Arch packages put it.
    assert_eq!(wc::SYSTEM_DAEMON, "/usr/bin/waywallen");
    assert_eq!(
        wc::engine_layouts()[0].plugins_dir(),
        "/usr/share/waywallen/plugins",
        "open-wallpaper-engine ставит плагин в share/waywallen/plugins (install.lua)"
    );
}

/// The bundled variant (`packaging/PKGBUILD.bundled-engine`): the engine ships in the package where the
/// core looks for it (`we_client::ENGINE_DIR`), with the OWE GPL sources and without dependencies
/// on the engine packages.
///
/// Each condition is a separate breakage for the person: the path diverged — the core does not
/// see the engine and shows "not installed"; strip touched the engine
/// directory — the squashfs is cut off the AppImage, the engine is dead; no source
/// archive or no GPL-2.0-only in license — distributing a GPL plugin without
/// its source (GPL-2 §3(a)); depends on waywallen remained — the package cannot
/// be installed exactly where the variant is for; a source is named twice —
/// makepkg refuses.
#[test]
fn bundled_engine_variant_ships_where_core_looks() {
    use rexon_core::we_client as wc;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let pkgbuild = std::fs::read_to_string(root.join("packaging/PKGBUILD.bundled-engine")).unwrap();
    let tag = upstream_tag();
    let b = pkgbuild_arrays("packaging/PKGBUILD.bundled-engine", "packaging/aur");
    let deps = &b["depends"];
    for need in ["fuse3", "at-spi2-core"] {
        assert!(
            deps.iter().any(|d| d == need),
            "во вшитом варианте нет зависимости {need}"
        );
    }
    assert!(
        !deps
            .iter()
            .any(|d| d.starts_with("waywallen") || d.starts_with("open-wallpaper-engine")),
        "вшитый вариант требует пакеты движка: {deps:?}"
    );
    assert!(
        b["license"].iter().any(|l| l == "GPL-2.0-only"),
        "license=() молчит про GPL-2.0-only плагина"
    );

    // Checksums for every source, file names are not repeated.
    assert_eq!(
        b["source"].len(),
        b["sha256sums"].len(),
        "source и sha256sums разной длины"
    );
    let names: Vec<&str> = b["source"]
        .iter()
        .map(|s| s.split("::").next().unwrap())
        .collect();
    let uniq: std::collections::HashSet<&&str> = names.iter().collect();
    assert_eq!(uniq.len(), names.len(), "источник назван дважды: {names:?}");
    // The default variant is a prefix of the bundled one: checksums and order are not shifted.
    let d = pkgbuild_arrays("packaging/aur/PKGBUILD", "packaging/aur");
    assert_eq!(b["source"][..d["source"].len()], d["source"][..]);
    assert_eq!(
        b["sha256sums"][..d["sha256sums"].len()],
        d["sha256sums"][..]
    );
    // The AppImage is exactly the protocol tag (prepare() checks the same at build time).
    let appimage = format!("waywallen-{tag}-x86_64.AppImage");
    assert!(
        b["source"]
            .iter()
            .any(|s| s.starts_with(&format!("{appimage}::"))),
        "вшитый AppImage не тег протокола {tag}: {:?}",
        b["source"]
    );
    // The OWE archive is named as the core's updater expects it (it was renamed
    // in OWE v0.4.0).
    let owe = rexon_core::engine_update::targets("/home/u")
        .into_iter()
        .find(|t| t.key == "owe")
        .unwrap();
    assert!(
        b["noextract"]
            .iter()
            .any(|s| rexon_core::engine_update::asset_matches(
                s,
                &owe.asset_prefix,
                &owe.asset_suffix
            )),
        "no OWE release archive the core recognises: {:?}",
        b["noextract"]
    );

    // The layout in package() is the one the core looks for.
    assert!(
        pkgbuild.contains(&format!("local eng=\"$pkgdir{}\"", wc::ENGINE_DIR)),
        "пакет кладёт движок не туда, где его ищет ядро ({})",
        wc::ENGINE_DIR
    );
    assert!(
        pkgbuild.contains(&format!("\"$eng/{}\"", wc::ENGINE_APPIMAGE_NAME)),
        "имя AppImage в пакете разошлось с ядром"
    );
    assert!(
        pkgbuild.contains(&format!("\"$eng/{}/$_owe_id\"", wc::ENGINE_PLUGINS_SUBDIR)),
        "плагин OWE лежит не в <движок>/plugins — демон его не увидит"
    );
    assert!(pkgbuild.contains("\n_owe_id=org.waywallen.open-wallpaper-engine\n"));
    assert!(
        pkgbuild.contains("'!strip'"),
        "без !strip makepkg уничтожит AppImage"
    );
    assert!(
        pkgbuild.contains(&format!("-path \"$pkgdir{}\"", wc::ENGINE_DIR)),
        "_strip_own_binaries не обходит каталог движка — strip отрежет squashfs AppImage"
    );
    assert!(pkgbuild.contains(
        "\"$pkgdir/usr/share/rexon/sources/open-wallpaper-engine-${_owe_file_ver}-src.tar.xz\""
    ));
    // The bundled AppImage is checked against the protocol tag at build time too.
    assert!(
        pkgbuild.contains("\"$tag\" != \"v$_ww_ver\""),
        "нет сторожа вшитого _ww_ver"
    );

    // The core keeps the bundled layout as a fallback, after the system one.
    let layouts = wc::engine_layouts();
    let bundled = layouts
        .iter()
        .position(|l| l.kind == wc::EngineKind::Bundled && l.dir == wc::ENGINE_DIR)
        .expect("ядро не знает вшитой раскладки");
    let system = layouts
        .iter()
        .position(|l| l.kind == wc::EngineKind::System)
        .unwrap();
    assert!(system < bundled, "системный движок обязан идти первым");
    assert_eq!(
        layouts[bundled].daemon,
        wc::engine_appimage_path(wc::ENGINE_DIR)
    );
}

/// The Plasma wallpaper plugin (owner's decision of 25.11.2026): the default
/// package leaves it to the `plasma-wallpaper-waywallen` distribution package
/// (optdepends; the core installs it on KDE), only the bundled engine variant
/// still ships the release archive with its licenses.
#[test]
fn plasmoid_ships_only_with_bundled_engine() {
    use rexon_core::waywallen_kde_plugin as wkp;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plasmoid = |s: &String| s.contains("waywallen-kde-");
    for (file, dir) in [
        ("packaging/aur/PKGBUILD", "packaging/aur"),
        ("packaging/rexon/PKGBUILD", "packaging/rexon"),
    ] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        let d = pkgbuild_arrays(file, dir);
        assert!(
            !d["source"].iter().any(plasmoid),
            "{file} downloads the plasmoid: {:?}",
            d["source"]
        );
        assert!(
            !d["license"].iter().any(|l| l == "GPL-2.0-or-later"),
            "GPL-2.0-or-later came only from the plasmoid metadata: {:?}",
            d["license"]
        );
        assert!(
            text.contains(&format!("\n  '{}: ", wkp::PACKAGE_NAME)),
            "{file}: no optdepends on {}",
            wkp::PACKAGE_NAME
        );
        assert!(text.contains(&format!("\n  '{}: ", wkp::DISPLAY_MODULE_PACKAGE)));
        for gone in ["libplasma", "kirigami", "plasma-workspace"] {
            assert!(
                !text.contains(&format!("\n  '{gone}: ")),
                "the plugin package brings {gone} itself"
            );
        }
    }
    let script = std::fs::read_to_string(root.join("scripts/package-build")).unwrap();
    assert!(
        !script.contains("kpackage") && !script.contains("waywallen-kde"),
        "the shared install step ships the plasmoid"
    );
    let bundled = std::fs::read_to_string(root.join("packaging/PKGBUILD.bundled-engine")).unwrap();
    let b = pkgbuild_arrays("packaging/PKGBUILD.bundled-engine", "packaging/aur");
    assert!(
        b["source"].iter().any(plasmoid),
        "the bundled variant lost the plasmoid"
    );
    assert!(b["noextract"].iter().any(plasmoid));
    assert!(b["license"].iter().any(|l| l == "GPL-2.0-or-later"));
    for needle in [
        "bsdtar --no-same-owner -xf \"$srcdir/$_wwd_zip\"",
        "LICENSE.waywallen-kde-MIT",
        "LICENSE.waywallen-kde-GPL-2.0",
    ] {
        assert!(
            bundled.contains(needle),
            "the bundled variant does not install {needle}"
        );
    }
}

#[test]
fn paths() {
    assert_eq!(
        app::appletsrc_path("/home/u"),
        "/home/u/.config/plasma-org.kde.plasma.desktop-appletsrc"
    );
    assert_eq!(
        app::appletsrc_backup_path("/home/u/.config/x"),
        "/home/u/.config/x.rexon-bak"
    );
}

// ============================================================================
// --recover-kde: returning desktop wallpapers to the defaults
// ============================================================================

fn wp() -> Value {
    fx()["wallpaper_recover"].clone()
}

#[test]
fn desktop_containments_from_appletsrc() {
    let g = wp();
    // ⚠️ The divergence from Python is DELIBERATE (rule #16): the original did not
    // reset the "current containment" on a foreign section header, so
    // a «Папки» applet inside a PANEL was counted for the panel — it got into
    // the list of "desktops" (the captured golden: 1, 2, 3 — where 2 is
    // plugin=org.kde.panel). Here the panel is filtered out.
    let got = app::desktop_containment_ids(s(&g["appletsrc"]));
    assert_eq!(got, strs(&g["containments_fixed"]));
    assert_eq!(strs(&g["containments_python_buggy"]), vec!["1", "2", "3"]);
    assert!(!got.contains(&"2".to_string()), "панель не рабочий стол");

    // Ordinary cases match the original byte for byte.
    assert_eq!(
        app::desktop_containment_ids(s(&g["appletsrc_simple"])),
        strs(&g["containments_simple"])
    );
    assert!(app::desktop_containment_ids(s(&g["appletsrc_no_desktop"])).is_empty());
    assert!(app::desktop_containment_ids("").is_empty());
    // A nested header is not itself counted as a containment.
    assert!(app::desktop_containment_ids(
        "[Containments][1][Applets][2]\nplugin=org.kde.plasma.folder\n"
    )
    .is_empty());
    // A non-numeric number does not match (port of `\d+` in the regular expression).
    assert!(app::desktop_containment_ids(
        "[Containments][abc]\nplugin=org.kde.desktopcontainment\n"
    )
    .is_empty());
}

#[test]
fn wallpaper_reset_argv() {
    let g = wp();
    let kw = "/usr/bin/kwriteconfig6";
    assert_eq!(
        app::wallpaper_plugin_reset_argv(kw, "1"),
        strs(&g["wallpaper_plugin_argv"])
    );
    assert_eq!(
        app::wallpaper_image_argv(kw, "1", "/usr/share/wallpapers/Next/"),
        strs(&g["wallpaper_image_argv"])
    );
    let restart: Vec<Vec<&str>> = g["plasmashell_restart_argv"]
        .as_array()
        .unwrap()
        .iter()
        .map(strs)
        .collect();
    assert_eq!(app::plasmashell_restart_argv(), restart);
    assert_eq!(
        app::DEFAULT_WALLPAPER_DIRS,
        strs(&g["default_wallpaper_dirs"])
    );
    assert_eq!(app::FALLBACK_CONTAINMENT, s(&g["fallback_containment"]));
    assert_eq!(app::PYSIDE6_INSTALL_HINT, strs(&g["pyside6_hint"]));
}

// ============================================================================
// --recover-kde: the words the person will see
// ============================================================================
//
// ⭐ TEXT GUARD. The emergency rollback route moved to Rust entirely, and
// its strings live HERE. Since 02.10.2026 the golden reference is the Rust strings themselves, written
// below verbatim (`russian_fallback_as_before`, `собранные_строки_…`); the former
// check of fragments against the frozen revision of `rexon/app.py` was removed together with
// Python. Renamed a caption on our side — the check turns red until the golden reference is
// deliberately updated, and the divergence is visible at once, not on the live machine of
// a person whose desktop look is broken.

#[test]
fn refusal_on_foreign_desktop_in_same_words() {
    let _lang = i18n_pin::ru();
    assert!(app::is_plasma_desktop("KDE"));
    assert!(app::is_plasma_desktop("plasmawayland"));
    // An empty variable is "unknown", not "a foreign desktop": the route is also called
    // from a tty when the session no longer starts.
    assert!(app::is_plasma_desktop(""));
    assert!(!app::is_plasma_desktop("GNOME"));
    assert!(!app::is_plasma_desktop("XFCE"));

    let lines = app::not_plasma_lines("GNOME");
    assert_eq!(lines.len(), 3);
    assert!(lines[1].contains("GNOME"), "{}", lines[1]);
    assert_eq!(
        lines[0],
        "⚠️  Аварийное восстановление оформления пока умеет только KDE Plasma."
    );
    assert_eq!(
        lines[1],
        "    Текущий рабочий стол: GNOME. Ничего не изменено."
    );
}

#[test]
fn theme_from_backup_otherwise_default() {
    assert_eq!(
        app::recover_theme_target(Some(" org.kde.oxygen.desktop \n")),
        "org.kde.oxygen.desktop"
    );
    assert_eq!(
        app::recover_theme_target(Some("   ")),
        app::RECOVER_DEFAULT_TARGET
    );
    assert_eq!(app::recover_theme_target(None), app::RECOVER_DEFAULT_TARGET);
    assert_eq!(
        app::RECOVER_DEFAULT_TARGET,
        "org.kde.breezedark.desktop",
        "тема по умолчанию"
    );
    assert_eq!(app::RECOVER_COLORSCHEME, "BreezeDark", "цветовая схема");
    assert_eq!(
        app::lookandfeel_apply_argv("X"),
        vec!["plasma-apply-lookandfeel", "-a", "X"]
    );
    assert_eq!(
        app::colorscheme_apply_argv(),
        vec!["plasma-apply-colorscheme", app::RECOVER_COLORSCHEME]
    );
}

#[test]
fn fork_warning_matches_original() {
    let _lang = i18n_pin::ru();
    let forks = vec!["aeroshell-workspace-git".to_string()];
    let with_cmd = app::fork_warning_lines(&forks, true, "sudo pacman -Rns X");
    assert_eq!(with_cmd[1], "      • aeroshell-workspace-git");
    assert!(with_cmd[3].contains("sudo pacman -Rns X"), "{:?}", with_cmd);
    // The targets are not in the repositories — we do NOT print the command, otherwise the person
    // will run it by hand and get "target not found".
    let without = app::fork_warning_lines(&forks, false, "Первая\nВторая");
    assert_eq!(without[2], "    Первая");
    assert_eq!(without[3], "    Вторая");
    assert!(
        !without.iter().any(|l| l.contains("удалите их")),
        "{without:?}"
    );

    // The words of the title and caveats are rewritten (see JARGON_GONE), the structure is the same:
    // title, packages one by one, a call to action, the command, a caveat.
    assert_eq!(with_cmd.len(), 5, "{with_cmd:?}");
    assert!(
        with_cmd[0].starts_with("⚠️  ") && with_cmd[0].ends_with(':'),
        "{}",
        with_cmd[0]
    );
    assert!(
        with_cmd[2].starts_with("    ") && with_cmd[2].ends_with("удалите их:"),
        "{}",
        with_cmd[2]
    );
    assert_eq!(with_cmd[3], "      sudo pacman -Rns X");
    assert!(
        with_cmd[4].contains("выйдите из сеанса и войдите снова"),
        "{}",
        with_cmd[4]
    );
}

#[test]
fn assembled_strings_read_like_original() {
    let _lang = i18n_pin::ru();
    assert_eq!(
        app::sddm_already_stock_line(Some("breeze")),
        "🖥️ Экран входа (SDDM) уже со стандартными настройками (тема «breeze»)."
    );
    assert_eq!(
        app::sddm_already_stock_line(None),
        "🖥️ Экран входа (SDDM) уже со стандартными настройками."
    );
    assert_eq!(
        app::sddm_removing_line(&["a.conf".into(), "b.conf".into()], Some("breeze")),
        "🖥️ Экран входа (SDDM): убираю сторонние настройки [a.conf, b.conf] → вернётся тема «breeze»."
    );
    assert!(
        app::sddm_removing_line(&["a.conf".into()], None)
            .ends_with("вернётся вид по умолчанию дистрибутива."),
        "без имени темы — вид по умолчанию дистрибутива"
    );
    assert_eq!(
        app::applets_removed_line(&["x".into(), "y".into()], "/cfg/appletsrc.rexon-bak"),
        "🧱 С панели убраны сломанные виджеты от замен Plasma: 2 (x, y). Резервная копия: /cfg/appletsrc.rexon-bak"
    );
    assert_eq!(app::step_ok_line("готово"), "   ✅ готово");
    // Truncating foreign stderr — BY CHARACTERS: a slice in the middle of a multi-byte letter
    // panics in Rust, i.e. the route would crash on the failure itself.
    let long = "я".repeat(500);
    let cut = app::apply_failed_line(&long);
    assert_eq!(cut.chars().count(), "❌ Ошибка: ".chars().count() + 200);
}

/// Phrases the emergency rollback moved away from on 01.10.2026: the original spoke
/// jargon («сток», «оверрайды», «logout/login», «родной дефолт»,
/// «форки», «апплеты», «бэкап», «reboot», «раскладка панели») incomprehensible
/// to the buyer, while the emergency rollback is read precisely by a person for whom everything
/// broke. Not a single Russian rollback string may bring them back. The new
/// text is held by `собранные_строки_…` and `russian_fallback_as_before`, the structure by
/// `предупреждение_о_форках_…`.
const JARGON_GONE: &[(&str, &str)] = &[
    (
        "Обнаружены ПАКЕТЫ-ФОРКИ Plasma (подменяют ядро",
        "заголовок про пакеты-замены",
    ),
    (
        "Чтобы вернуться на сток ПОЛНОСТЬЮ, удалите их:",
        "призыв к полному откату",
    ),
    (
        "(затем logout/login). Сброс темы ниже",
        "оговорка про выход из сеанса",
    ),
    ("Эффекты KWin от форк-тем сняты.", "снятие эффектов KWin"),
    (
        "Не удалось определить родной дефолт Plymouth",
        "стандартная заставка не определена",
    ),
    ("применится после reboot", "смена загрузочной заставки"),
    ("уже на стоковом конфиге", "SDDM уже стандартный"),
    ("удаляю оверрайды [", "план сброса SDDM"),
    ("дистро-дефолту", "цель сброса SDDM без имени темы"),
    (
        "Найдены форки Plasma или их следы",
        "переход к чистке панели",
    ),
    (
        "Из панели удалено битых апплетов форк-темы: ",
        "итог чистки панели",
    ),
    (
        "lookandfeeltool не найден — раскладка панели не сброшена.",
        "нет lookandfeeltool",
    ),
    (
        "Раскладка панели сброшена на стандартную (Kickoff).",
        "сброс панели",
    ),
];

#[test]
fn original_jargon_replaced_deliberately() {
    let _lang = i18n_pin::ru();
    let lines = every_recover_line();
    assert!(lines.len() > 30, "сверять было нечего: {}", lines.len());
    for (old, what) in JARGON_GONE {
        assert!(
            !lines.iter().any(|l| l.contains(old)),
            "{what}: в русском тексте отката снова жаргон оригинала «{old}»"
        );
    }
    for jargon in [
        "сток",
        "оверрайд",
        "дефолт",
        "logout",
        "reboot",
        "форк",
        "апплет",
        "Бэкап",
    ] {
        for l in &lines {
            assert!(
                !l.contains(jargon),
                "жаргон «{jargon}» в строке отката: {l}"
            );
        }
    }
}

#[test]
fn default_wallpapers_chosen_in_order() {
    let _lang = i18n_pin::ru();
    // There is a stock candidate — we take it and look no further.
    let got = app::default_wallpaper_dir(
        &|p| p == "/usr/share/wallpapers/Next",
        &["Zebra".to_string()],
        &|_| true,
    );
    assert_eq!(
        got, "/usr/share/wallpapers/Next/",
        "слэш на конце обязателен"
    );

    // Not a single candidate — we take ANY installed wallpaper package, but
    // only a real one (with a picture directory inside).
    let got = app::default_wallpaper_dir(
        &|_| false,
        &["Aaa".to_string(), "Zebra".to_string()],
        &|p| p == "/usr/share/wallpapers/Zebra/contents/images",
    );
    assert_eq!(got, "/usr/share/wallpapers/Zebra/");

    // No wallpapers on the system at all — we do not invent a name.
    assert_eq!(app::default_wallpaper_dir(&|_| false, &[], &|_| false), "");
    assert_eq!(
        app::wallpaper_reset_line(2, ""),
        "🖼️  Обои сброшены на стандартные (на 2 рабочих столах)",
        "без картинки имя не называется"
    );
    assert!(app::wallpaper_reset_line(1, "/usr/share/wallpapers/Next/").ends_with(": Next"));
}

// ============================================================================
// Translation of the emergency rollback
// ============================================================================
//
// The `--recover-kde` strings were hard-coded in Russian; now the source language is
// English, Russian is in `po/ru.po`. The checks above hold the Russian word for
// word, those below — the English and the fallback without a catalog.

fn cyrillic(s: &str) -> bool {
    s.chars()
        .any(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё'))
}

/// All rollback strings the person may see — in one list.
fn every_recover_line() -> Vec<String> {
    let mut all = app::not_plasma_lines("GNOME");
    all.extend(app::fork_warning_lines(
        &["aeroshell-plasma".into()],
        true,
        "sudo pacman -Rns x",
    ));
    all.extend(app::fork_warning_lines(
        &["aeroshell-plasma".into()],
        false,
        "why",
    ));
    all.extend([
        app::recovering_line("org.kde.breeze.desktop"),
        app::restored_line("org.kde.breeze.desktop"),
        app::apply_failed_line("boom"),
        app::FONTS_RESET_LINE.to_string(),
        app::KWIN_EFFECTS_RESET_LINE.to_string(),
        app::kvantum_breeze_line("SevenAero"),
        app::PLYMOUTH_TARGET_UNKNOWN_LINE.to_string(),
        app::plymouth_already_stock_line("bgrt"),
        app::plymouth_switch_line("aero", "bgrt"),
        app::plymouth_failed_line("x"),
        app::manual_command_line("sudo plymouth-set-default-theme -R bgrt"),
        app::sddm_already_stock_line(Some("breeze")),
        app::sddm_already_stock_line(None),
        app::sddm_removing_line(&["a.conf".into()], Some("breeze")),
        app::sddm_removing_line(&["a.conf".into()], None),
        app::sddm_failed_line("x"),
        app::PANEL_AGGRESSIVE_LINE.to_string(),
        app::applets_removed_line(&["x".into()], "/b"),
        app::applets_rewrite_failed_line("x"),
        app::LOOKANDFEELTOOL_MISSING_LINE.to_string(),
        app::PANEL_LAYOUT_RESET_LINE.to_string(),
        app::wallpaper_reset_line(1, ""),
        app::wallpaper_reset_line(2, "/usr/share/wallpapers/Next/"),
        app::LOOKANDFEEL_MISSING_LINE.to_string(),
        app::MSG_NOTHING_TO_LAUNCH.to_string(),
    ]);
    all
}

#[test]
fn english_recover_lines_have_no_russian() {
    let _lang = i18n_pin::en();
    for line in every_recover_line() {
        assert!(
            !cyrillic(&line),
            "русская буква в английском тексте: {line}"
        );
    }
    assert_eq!(
        app::not_plasma_lines("GNOME"),
        vec![
            "⚠️  Emergency appearance recovery only supports KDE Plasma for now.",
            "    Current desktop: GNOME. Nothing was changed.",
            "    On this desktop, roll the appearance back with the desktop's own tools or \
             on the Appearance tab in Rexon.",
        ]
    );
    assert_eq!(app::recovering_line("X"), "🛟 Restoring the KDE theme: X");
    assert_eq!(app::restored_line("X"), "✅ Restored: X");
    assert_eq!(
        &**app::FONTS_RESET_LINE,
        "🔤 KDE fonts reset to the defaults."
    );
    assert_eq!(
        app::sddm_removing_line(&["a.conf".into(), "b.conf".into()], None),
        "🖥️ Login screen (SDDM): removing third-party settings [a.conf, b.conf] → it goes back \
         to the distribution default."
    );
    assert_eq!(
        app::plymouth_switch_line("aero", "bgrt"),
        "🐧 Boot splash: “aero” → “bgrt” (rebuilding the initramfs; takes effect after a reboot)."
    );
    assert_eq!(
        app::wallpaper_reset_line(1, ""),
        "🖼️  Wallpaper reset to the default one (1 desktop)"
    );
    assert_eq!(
        app::wallpaper_reset_line(3, "/usr/share/wallpapers/Next/"),
        "🖼️  Wallpaper reset to the default one (3 desktops): Next"
    );
    assert_eq!(app::manual_command_line("cmd"), "   To do it by hand: cmd");
    // Truncating foreign stderr by characters — in English too.
    let cut = app::apply_failed_line(&"я".repeat(500));
    assert_eq!(cut.chars().count(), "❌ Error: ".chars().count() + 200);
}

/// The emergency route is called when the system is already broken: the catalog may be
/// missing entirely. Then the strings are the English source ones, and not a single panic.
#[test]
fn recover_lines_fall_back_to_english_without_catalog() {
    let _lang = i18n_pin::en();
    assert_eq!(
        i18n::set_language(Some("xx")),
        i18n::SOURCE_LANGUAGE,
        "каталога xx нет"
    );
    let lines = every_recover_line();
    assert!(lines.iter().all(|l| !cyrillic(l)), "{lines:?}");
    assert_eq!(app::FONTS_RESET_LINE.msgid(), &**app::FONTS_RESET_LINE);
}

/// A string constant is compared and printed as translated text, in
/// the language selected now — not the one that was active at the first
/// access.
#[test]
fn fallback_constant_follows_language() {
    let ru = {
        let _lang = i18n_pin::ru();
        let text: &str = app::PANEL_LAYOUT_RESET_LINE;
        assert_eq!(text, "🧱 Панель возвращена к стандартному виду (Kickoff).");
        assert_eq!(app::PANEL_LAYOUT_RESET_LINE.to_string(), text);
        assert!(text.to_string() == *app::PANEL_LAYOUT_RESET_LINE);
        text
    };
    let _lang = i18n_pin::en();
    let en: &str = app::PANEL_LAYOUT_RESET_LINE;
    assert_eq!(en, "🧱 Panel layout reset to the default one (Kickoff).");
    assert_ne!(en, ru);
    assert_eq!(
        app::MSG_NOTHING_TO_LAUNCH.to_string(),
        app::MSG_NOTHING_TO_LAUNCH.msgid(),
        "английский = исходная строка"
    );
}

/// The Russian after moving the strings into the catalog — as before the move (the texts
/// were copied from the former `app.rs`, where they were hard-coded), except the strings with
/// jargon rewritten on 01.10.2026 (see [`JARGON_GONE`]): those have the new
/// text here.
#[test]
fn russian_fallback_as_before() {
    let _lang = i18n_pin::ru();
    let forks = vec!["aeroshell-plasma".to_string()];
    let before: Vec<(String, &str)> = vec![
        (app::not_plasma_lines("GNOME")[0].clone(), "⚠️  Аварийное восстановление оформления пока умеет только KDE Plasma."),
        (app::not_plasma_lines("GNOME")[1].clone(), "    Текущий рабочий стол: GNOME. Ничего не изменено."),
        (
            app::not_plasma_lines("GNOME")[2].clone(),
            "    Для него откат оформления делается средствами самого рабочего стола либо через \
             вкладку «Оформление» в Rexon.",
        ),
        (
            app::fork_warning_lines(&forks, true, "cmd")[0].clone(),
            "⚠️  Установлены ПАКЕТЫ-ЗАМЕНЫ частей Plasma (они подменяют саму Plasma, и сброс темы \
             их НЕ убирает):",
        ),
        (app::fork_warning_lines(&forks, true, "cmd")[2].clone(), "    Чтобы ПОЛНОСТЬЮ вернуть обычную Plasma, удалите их:"),
        (
            app::fork_warning_lines(&forks, true, "cmd")[4].clone(),
            "    (затем выйдите из сеанса и войдите снова). Сброс темы ниже меняет только внешний \
             вид — замены частей Plasma останутся.",
        ),
        (app::recovering_line("T"), "🛟 Восстанавливаю KDE-тему: T"),
        (app::restored_line("T"), "✅ Восстановлено: T"),
        (app::apply_failed_line("e"), "❌ Ошибка: e"),
        (app::FONTS_RESET_LINE.to_string(), "🔤 Шрифты KDE сброшены на стандартные."),
        (app::KWIN_EFFECTS_RESET_LINE.to_string(), "🪟 Эффекты KWin, оставленные заменами Plasma, сняты."),
        (app::kvantum_breeze_line("SevenAero"), "🎨 Тема Kvantum «SevenAero» (Aero) → стиль Breeze."),
        (app::PLYMOUTH_TARGET_UNKNOWN_LINE.to_string(), "⚠️ Не удалось узнать стандартную загрузочную заставку дистрибутива (Plymouth) — этот шаг пропущен."),
        (app::plymouth_already_stock_line("bgrt"), "🐧 Загрузочная заставка уже стандартная (bgrt)."),
        (
            app::plymouth_switch_line("aero", "bgrt"),
            "🐧 Загрузочная заставка: «aero» → «bgrt» (пересобирается initramfs, заработает после \
             перезагрузки).",
        ),
        (app::plymouth_failed_line("m"), "   ⚠️ Plymouth не сброшен: m"),
        (app::manual_command_line("c"), "   Вручную: c"),
        (app::sddm_failed_line("m"), "   ⚠️ SDDM не сброшен: m"),
        (app::PANEL_AGGRESSIVE_LINE.to_string(), "🔧 Найдены замены Plasma или их следы — убираю их остатки с панели."),
        (app::applets_rewrite_failed_line("e"), "⚠️ Не удалось переписать панель: e"),
        (app::LOOKANDFEELTOOL_MISSING_LINE.to_string(), "⚠️ Программа lookandfeeltool не найдена — панель не возвращена к стандартному виду."),
        (app::PANEL_LAYOUT_RESET_LINE.to_string(), "🧱 Панель возвращена к стандартному виду (Kickoff)."),
        (app::wallpaper_reset_line(1, "/usr/share/wallpapers/Next/"), "🖼️  Обои сброшены на стандартные (на 1 рабочем столе): Next"),
        (app::wallpaper_reset_line(5, "/usr/share/wallpapers/Next/"), "🖼️  Обои сброшены на стандартные (на 5 рабочих столах): Next"),
        (app::wallpaper_reset_line(22, ""), "🖼️  Обои сброшены на стандартные (на 22 рабочих столах)"),
        (
            app::LOOKANDFEEL_MISSING_LINE.to_string(),
            "❌ Ошибка: не удалось запустить plasma-apply-lookandfeel — KDE Plasma в системе не найдена. \
             Ничего не изменено.",
        ),
        (
            app::MSG_NOTHING_TO_LAUNCH.to_string(),
            "Не нашли, чем запускать Rexon: нет ни программы окна (из пакета, из установки в систему \
             или в домашнюю папку, из дерева разработчика), ни команды `rexon` в PATH. Запись \
             автозапуска не создана — она указывала бы в пустоту.",
        ),
    ];
    for (got, want) in before {
        assert_eq!(got, want);
    }
}

// ── The CI build installs what the package build needs ──────────────────────
//
// WHY. On 27.11.2026 the 0.1.2 release CI failed: the `rexon-gui` build script
// needs `qsb` from qt6-shadertools, the package recipe had it in makedepends,
// but the pacman line of the CI job did not. Locally everything was green —
// the package is installed on the developer's machine. The two lists live in
// different files and nothing compared them.
//
// What is compared: makedepends of both recipes (packaging/aur and
// packaging/rexon) against the packages of the `Install dependencies` step of
// the `app` job in `.github/workflows/ci.yml`. Everything that differs is in
// one of the three tables below, each entry with its reason; an entry that no
// longer matches anything is red too, so the tables cannot rot.
// `scripts/ci-local` runs the same CI jobs in podman to see it build.

const CI_WORKFLOW: &str = ".github/workflows/ci.yml";
const CI_APP_JOB: &str = "app";
const CI_APP_STEP: &str = "Install dependencies";

/// makedepends the CI job does not install, because the CI job does not run the
/// step that needs them. CI builds the cargo part only (`cargo build-app-debug`
/// and the splash); `scripts/package-build` does more.
const CI_SKIPS_MAKEDEPENDS: &[(&str, &str)] = &[
    ("glib2", "glib-compile-schemas runs when the package is staged (package-build install); CI stages no package"),
    ("cmake", "QML plugins of the wallpaper tab (tools/build_qml_*.sh), built by package-build, not by CI"),
    ("ninja", "QML plugins of the wallpaper tab (tools/build_qml_*.sh), built by package-build, not by CI"),
    ("lito", "the QExtra QML plugin (tools/build_qml_qextra.sh), built by package-build, not by CI"),
    ("clang", "the QExtra QML plugin (tools/build_qml_qextra.sh), built by package-build, not by CI"),
    ("lld", "the QExtra QML plugin (tools/build_qml_qextra.sh), built by package-build, not by CI"),
    ("llvm", "the QExtra QML plugin (tools/build_qml_qextra.sh), built by package-build, not by CI"),
    ("glslang", "the QExtra QML plugin (tools/build_qml_qextra.sh), built by package-build, not by CI"),
    ("vulkan-headers", "the QExtra QML plugin (tools/build_qml_qextra.sh), built by package-build, not by CI"),
    ("libpulse", "the QExtra QML plugin (tools/build_qml_qextra.sh), built by package-build, not by CI"),
];

/// A recipe name that CI installs under another name: (recipe, CI, why).
const CI_PACKAGE_ALIASES: &[(&str, &str, &str)] = &[(
    "java-runtime-headless",
    "jre-openjdk-headless",
    "a virtual package: pacman cannot install it by name, the JRE provides it \
     (ruffle_core's build script compiles its ActionScript classes with Java)",
)];

/// Installed by CI but named in neither recipe.
const CI_ONLY_PACKAGES: &[(&str, &str)] = &[
    ("base-devel", "makepkg assumes the group is installed and never lists it; the container has none of it"),
    ("pkgconf", "part of base-devel, which a recipe does not list; cxx-qt and the -sys crates find libraries with it"),
    ("zstd", "actions/cache under Swatinem/rust-cache packs the cache with zstd when it is present (gzip otherwise)"),
];

/// Qt modules of our build scripts (`.qt_module("…")`) → the Arch package with it.
const QT_MODULE_PACKAGES: &[(&str, &str)] = &[
    ("Core", "qt6-base"),
    ("Gui", "qt6-base"),
    ("Widgets", "qt6-base"),
    ("DBus", "qt6-base"),
    ("Network", "qt6-base"),
    ("Qml", "qt6-declarative"),
    ("Quick", "qt6-declarative"),
    ("WebSockets", "qt6-websockets"),
    ("Multimedia", "qt6-multimedia"),
    ("Svg", "qt6-svg"),
];

/// Native libraries our crates link by name (`rustc-link-lib=` in a build script,
/// `#[link(name = "…")]` in the code) → the Arch package with it.
const NATIVE_LIB_PACKAGES: &[(&str, &str)] =
    &[("LayerShellQtInterface", "layer-shell-qt"), ("mpv", "mpv")];

/// Packages of the pacman command in the `run:` of step `step` of job `job` in the
/// CI workflow. A deliberately small reader of the workflow's own layout (jobs at
/// two spaces, `- name:` steps, `run: |` blocks): if the layout changes, this
/// fails loudly instead of returning an empty list. `scripts/ci-local` reads the
/// file the same way.
fn ci_step_packages(workflow: &str, job: &str, step: &str) -> Vec<String> {
    let lines: Vec<&str> = workflow.lines().collect();
    let indent = |l: &str| l.len() - l.trim_start().len();
    let start = lines
        .iter()
        .position(|l| *l == format!("  {job}:"))
        .unwrap_or_else(|| panic!("{CI_WORKFLOW}: no job `{job}` (looked for a line `  {job}:`)"));
    let end = lines[start + 1..]
        .iter()
        .position(|l| !l.trim().is_empty() && indent(l) <= 2)
        .map_or(lines.len(), |p| start + 1 + p);
    let job_lines = &lines[start + 1..end];
    let at = job_lines
        .iter()
        .position(|l| l.trim() == format!("- name: {step}"))
        .unwrap_or_else(|| panic!("{CI_WORKFLOW}: job `{job}` has no step `- name: {step}`"));
    let step_indent = indent(job_lines[at]);
    let mut text = String::new();
    let mut i = at + 1;
    while i < job_lines.len()
        && (job_lines[i].trim().is_empty() || indent(job_lines[i]) > step_indent)
    {
        let l = job_lines[i];
        if let Some(rest) = l.trim().strip_prefix("run:") {
            let run_indent = indent(l);
            if rest.trim() == "|" {
                i += 1;
                while i < job_lines.len()
                    && (job_lines[i].trim().is_empty() || indent(job_lines[i]) > run_indent)
                {
                    text.push_str(job_lines[i]);
                    text.push('\n');
                    i += 1;
                }
                break;
            }
            text.push_str(rest);
            break;
        }
        i += 1;
    }
    let words: Vec<&str> = text.split_whitespace().filter(|w| *w != "\\").collect();
    let pacman = words
        .iter()
        .position(|w| *w == "pacman")
        .unwrap_or_else(|| {
            panic!("{CI_WORKFLOW}: step `{step}` of job `{job}` runs no pacman command:\n{text}")
        });
    let packages: Vec<String> = words[pacman + 1..]
        .iter()
        .filter(|w| !w.starts_with('-'))
        .map(|w| w.to_string())
        .collect();
    assert!(
        !packages.is_empty(),
        "{CI_WORKFLOW}: the pacman command of `{job}` / `{step}` names no packages"
    );
    packages
}

/// `name>=1.2` → `name`.
fn package_name(dep: &str) -> &str {
    dep.split(['<', '>', '=']).next().unwrap()
}

/// The reader of the workflow on a sample of its layout: a continued pacman
/// line, flags, another job after it.
#[test]
fn ci_step_packages_reads_the_workflow_layout() {
    let yml = "jobs:\n  core:\n    steps:\n      - name: Install dependencies\n        run: pacman -S --noconfirm a\n\
               \n  app:\n    steps:\n      - name: Other\n        run: echo pacman nope\n      - name: Install dependencies\n\
               \x20       run: |\n          pacman -Syu --noconfirm --needed \\\n            b c \\\n            d\n\n\
               \x20     - uses: actions/checkout@v4\n  i18n:\n    steps: []\n";
    assert_eq!(
        ci_step_packages(yml, "app", "Install dependencies"),
        ["b", "c", "d"]
    );
    assert_eq!(ci_step_packages(yml, "core", "Install dependencies"), ["a"]);
    assert_eq!(package_name("lito>=0.8.11"), "lito");
}

/// Every package the package build needs to BUILD is installed by the CI build
/// job, or is in a table above with the reason why not; see the block comment
/// above for the 27.11.2026 case.
#[test]
fn ci_installs_what_the_package_build_needs() {
    use std::collections::BTreeSet;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workflow = std::fs::read_to_string(root.join(CI_WORKFLOW)).unwrap();
    let ci: BTreeSet<String> = ci_step_packages(&workflow, CI_APP_JOB, CI_APP_STEP)
        .into_iter()
        .collect();
    let where_ci =
        format!("the pacman line of step `{CI_APP_STEP}` of job `{CI_APP_JOB}` in {CI_WORKFLOW}");
    let this = "rust/rexon-core/tests/app_parity.rs";

    let mut make: BTreeSet<String> = BTreeSet::new();
    let mut depends: BTreeSet<String> = BTreeSet::new();
    for (file, dir) in [
        ("packaging/aur/PKGBUILD", "packaging/aur"),
        ("packaging/rexon/PKGBUILD", "packaging/rexon"),
    ] {
        let a = pkgbuild_arrays(file, dir);
        make.extend(a["makedepends"].iter().map(|d| package_name(d).to_string()));
        depends.extend(a["depends"].iter().map(|d| package_name(d).to_string()));
    }

    let mut problems = Vec::new();
    for need in &make {
        if ci.contains(need) || CI_SKIPS_MAKEDEPENDS.iter().any(|(p, _)| p == need) {
            continue;
        }
        match CI_PACKAGE_ALIASES.iter().find(|(p, _, _)| p == need) {
            Some((_, alias, _)) if ci.contains(*alias) => {}
            Some((_, alias, _)) => problems.push(format!(
                "makedepends `{need}` is installed in CI as `{alias}`, which is missing: add `{alias}` to {where_ci}"
            )),
            None => problems.push(format!(
                "makedepends `{need}` is not installed by CI: add `{need}` to {where_ci} \
                 (if the CI build really does not need it, add it to CI_SKIPS_MAKEDEPENDS in {this} with the reason)"
            )),
        }
    }

    // What the code links: Qt modules and native libraries named in our crates.
    let mut linked: Vec<(String, String)> = Vec::new(); // (what, where)
    let mut sources = Vec::new();
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    for e in std::fs::read_dir(root.join("rust")).unwrap().flatten() {
        let crate_dir = e.path();
        let is_ours = crate_dir
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("rexon-");
        if !is_ours || !crate_dir.join("Cargo.toml").is_file() {
            continue;
        }
        if crate_dir.join("build.rs").is_file() {
            sources.push(crate_dir.join("build.rs"));
        }
        if crate_dir.join("src").is_dir() {
            walk(&crate_dir.join("src"), &mut sources);
        }
    }
    for path in &sources {
        let text = std::fs::read_to_string(path).unwrap();
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(path)
            .display()
            .to_string();
        for (open, kind) in [
            (".qt_module(\"", "qt"),
            ("rustc-link-lib=", "lib"),
            ("#[link(name = \"", "lib"),
        ] {
            for piece in text.split(open).skip(1) {
                let name: String = piece
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '+')
                    .collect();
                let name = name.trim_start_matches("dylib=").to_string();
                if !name.is_empty() {
                    linked.push((format!("{kind}:{name}"), rel.clone()));
                }
            }
        }
    }
    assert!(
        linked.iter().any(|(w, _)| w == "qt:Quick"),
        "no `.qt_module(\"Quick\")` found: the scan of the build scripts broke"
    );
    for (what, file) in &linked {
        let (kind, name) = what.split_once(':').unwrap();
        let table = if kind == "qt" {
            QT_MODULE_PACKAGES
        } else {
            NATIVE_LIB_PACKAGES
        };
        let Some((_, pkg)) = table.iter().find(|(n, _)| *n == name) else {
            let t = if kind == "qt" {
                "QT_MODULE_PACKAGES"
            } else {
                "NATIVE_LIB_PACKAGES"
            };
            problems.push(format!("{file} links `{name}`, which {t} in {this} does not know: add the Arch package that ships it"));
            continue;
        };
        if !depends.contains(*pkg) {
            problems.push(format!(
                "{file} links `{name}` from `{pkg}`, which is not in depends of the PKGBUILDs"
            ));
        }
        if !ci.contains(*pkg) {
            problems.push(format!(
                "{file} links `{name}` from `{pkg}`: add `{pkg}` to {where_ci}"
            ));
        }
    }

    // The other direction: what CI installs is needed by the recipe or explained.
    for got in &ci {
        let explained = make.contains(got)
            || depends.contains(got)
            || CI_PACKAGE_ALIASES.iter().any(|(_, a, _)| a == got)
            || CI_ONLY_PACKAGES.iter().any(|(p, _)| p == got);
        if !explained {
            problems.push(format!(
                "CI installs `{got}`, which neither PKGBUILD names: add it to the recipe, \
                 remove it from {where_ci}, or add it to CI_ONLY_PACKAGES in {this} with the reason"
            ));
        }
    }

    // The tables themselves stay current.
    for (p, _) in CI_SKIPS_MAKEDEPENDS {
        if !make.contains(*p) {
            problems.push(format!("CI_SKIPS_MAKEDEPENDS names `{p}`, which is no longer in makedepends: remove it from {this}"));
        }
        if ci.contains(*p) {
            problems.push(format!(
                "CI_SKIPS_MAKEDEPENDS names `{p}`, but CI installs it now: remove it from {this}"
            ));
        }
    }
    for (p, alias, _) in CI_PACKAGE_ALIASES {
        if !make.contains(*p) && !depends.contains(*p) {
            problems.push(format!("CI_PACKAGE_ALIASES names `{p}` ({alias}), which no PKGBUILD names: remove it from {this}"));
        }
    }
    for (p, _) in CI_ONLY_PACKAGES {
        if !ci.contains(*p) || make.contains(*p) || depends.contains(*p) {
            problems.push(format!("CI_ONLY_PACKAGES entry `{p}` is stale (CI does not install it or a PKGBUILD names it): remove it from {this}"));
        }
    }

    assert!(
        problems.is_empty(),
        "the CI build and the package recipe diverged:\n  {}",
        problems.join("\n  ")
    );
}
