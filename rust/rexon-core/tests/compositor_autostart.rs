//! Checks of autostart through compositor configs on fake home
//! directories: insertion, a repeat without changes, bit-exact removal, configs with
//! include/source, a missing config. Live configs are not touched: the HOME of
//! each check is its own directory under `CARGO_TARGET_TMPDIR`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use rexon_core::compositor_autostart::{
    self as ca, Change, Compositor, Refusal, SessionEnv, Syntax, TextEdit,
};

mod i18n_pin;

fn argv(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// A fresh fake home.
fn sandbox(name: &str) -> SessionEnv {
    let root = format!(
        "{}/compositor_autostart/{name}",
        env!("CARGO_TARGET_TMPDIR")
    );
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(format!("{root}/home/.config")).unwrap();
    fs::create_dir_all(format!("{root}/etc/xdg")).unwrap();
    SessionEnv {
        home: format!("{root}/home"),
        config_home: format!("{root}/home/.config"),
        config_dirs: vec![format!("{root}/etc/xdg")],
        sysconf: format!("{root}/etc"),
        ..Default::default()
    }
}

fn put(path: &str, text: &str) {
    fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap()
}

const TRAY: &[&str] = &["/opt/Rexon Apps/rexon-main-window", "--tray"];

/// A full cycle on one file: insertion → repeat (no changes) → bit-exact
/// removal. Returns the text after insertion.
fn cycle(env: &SessionEnv, c: Compositor, path: &str, before: Option<&str>) -> String {
    let mut env = env.clone();
    env.installed = vec![c];
    let r = ca::sync_command(&env, "tray", Some(&argv(TRAY)));
    let o = r
        .outcomes
        .iter()
        .find(|o| o.compositor == c)
        .expect("композитор в отчёте");
    assert_eq!(o.path, path, "{c:?}: не тот файл");
    assert!(o.result.is_ok(), "{c:?}: {:?}", o.result);
    let after = read(path);
    assert_ne!(Some(after.as_str()), before, "{c:?}: блок не лёг");

    // Repeat — the file does not change by a single byte.
    let r2 = ca::sync_command(&env, "tray", Some(&argv(TRAY)));
    let o2 = r2.outcomes.iter().find(|o| o.compositor == c).unwrap();
    assert_eq!(
        o2.result,
        Ok(Change::Unchanged),
        "{c:?}: повтор что-то менял"
    );
    assert_eq!(read(path), after);

    // Removal — byte for byte the former file (or no file again).
    ca::sync_command(&env, "tray", None);
    match before {
        Some(b) => assert_eq!(read(path), b, "{c:?}: снятие не вернуло прежний файл"),
        None => assert!(
            !Path::new(path).exists(),
            "{c:?}: заведённый файл не удалён"
        ),
    }
    after
}

#[test]
fn sway_existing_config_with_include_and_no_trailing_newline() {
    let env = sandbox("sway_existing");
    let path = format!("{}/sway/config", env.config_home);
    let before = "include /etc/sway/config.d/*\nset $mod Mod4\nbindsym $mod+Return exec foot";
    put(&path, before);
    let after = cycle(&env, Compositor::Sway, &path, Some(before));
    assert!(
        after.contains("\nexec '/opt/Rexon Apps/rexon-main-window' --tray\n"),
        "{after}"
    );
    assert!(after.contains("# >>> rexon:tray +nl >>>"), "{after}");
}

#[test]
fn sway_missing_user_config_includes_system_one() {
    let env = sandbox("sway_missing");
    put(
        &format!("{}/sway/config", env.sysconf),
        "bindsym Mod4+Return exec foot\n",
    );
    let path = format!("{}/sway/config", env.config_home);
    let after = cycle(&env, Compositor::Sway, &path, None);
    let sys = format!("{}/sway/config", env.sysconf);
    assert!(after.contains(&format!("include {sys}\n")), "{after}");
    assert!(after.contains(" +new "), "{after}");
}

#[test]
fn sway_i3_config_is_used_when_it_comes_first() {
    let env = sandbox("sway_i3");
    let path = format!("{}/.i3/config", env.home);
    put(&path, "bar {}\n");
    cycle(&env, Compositor::Sway, &path, Some("bar {}\n"));
}

#[test]
fn sway_without_any_config_refuses() {
    let mut env = sandbox("sway_none");
    env.installed = vec![Compositor::Sway];
    env.vars.insert("SWAYSOCK".into(), "/run/x".into());
    let r = ca::sync_command(&env, "tray", Some(&argv(TRAY)));
    assert_eq!(r.outcomes[0].result, Err(Refusal::ConfigMissing));
    assert!(!Path::new(&format!("{}/sway/config", env.config_home)).exists());
    let msg = r
        .current_refusal(&env)
        .expect("текущий сеанс sway — отказ сказан");
    assert!(
        msg.contains("Sway") && msg.contains("exec '/opt/Rexon Apps/rexon-main-window' --tray"),
        "{msg}"
    );
    assert!(r.covered().is_empty(), "the line did not go in anywhere");
}

#[test]
fn hyprland_lua_preferred_over_conf() {
    let env = sandbox("hypr_lua");
    let lua = format!("{}/hypr/hyprland.lua", env.config_home);
    let conf = format!("{}/hypr/hyprland.conf", env.config_home);
    let before_lua = "hl.config({ general = { gaps_in = 5 } })\n";
    put(&lua, before_lua);
    put(&conf, "source = ~/.config/hypr/extra.conf\n");
    let after = cycle(&env, Compositor::Hyprland, &lua, Some(before_lua));
    assert!(
        after.contains(
            "hl.on(\"hyprland.start\", function() hl.exec_cmd(\"'/opt/Rexon Apps/rexon-main-window' --tray\") end)\n"
        ),
        "{after}"
    );
    assert_eq!(
        read(&conf),
        "source = ~/.config/hypr/extra.conf\n",
        "conf не тронут"
    );
}

#[test]
fn hyprland_legacy_conf_with_source() {
    let env = sandbox("hypr_conf");
    let conf = format!("{}/hypr/hyprland.conf", env.config_home);
    let before = "source = ~/.config/hypr/a.conf\nexec-once = waybar\n";
    put(&conf, before);
    let after = cycle(&env, Compositor::Hyprland, &conf, Some(before));
    assert!(
        after.ends_with(
            "exec-once = '/opt/Rexon Apps/rexon-main-window' --tray\n# <<< rexon:tray <<<\n"
        ),
        "{after}"
    );
}

#[test]
fn hyprland_missing_config_is_not_created() {
    let mut env = sandbox("hypr_none");
    env.installed = vec![Compositor::Hyprland];
    let r = ca::sync_command(&env, "tray", Some(&argv(TRAY)));
    assert_eq!(r.outcomes[0].result, Err(Refusal::ConfigMissing));
    assert!(!Path::new(&format!("{}/hypr", env.config_home)).exists());
}

#[test]
fn hyprland_conf_refuses_hash_in_command() {
    assert_eq!(
        ca::launch_line(Syntax::HyprConf, "t", &argv(&["/a#b/x"])),
        Err(Refusal::BadCharacters)
    );
    assert!(ca::launch_line(Syntax::HyprLua, "t", &argv(&["/a#b/x"])).is_ok());
}

/// sway splits an `exec` line into commands by `,` and `;` outside quotes, and for
/// a command of ONE quoted word it strips the quotes before `sh -c`. Verified
/// on headless sway 1.12: `exec touch /x/a,b` created `/x/a` and complained
/// «Unknown/invalid command 'b'», `exec '/x/my dir/prog'` launched
/// nothing — the shell got `/x/my` and `dir/prog`.
#[test]
fn sway_line_survives_comma_and_single_spaced_word() {
    assert_eq!(
        ca::launch_line(Syntax::Sway, "t", &argv(&["touch", "/x/a,b"])),
        Ok(vec!["exec touch '/x/a,b'".to_string()])
    );
    assert_eq!(
        ca::launch_line(Syntax::Sway, "t", &argv(&["/x/my dir/prog"])),
        Ok(vec!["exec \"'/x/my dir/prog'\"".to_string()])
    );
    // One word without quotes and several words — as before.
    assert_eq!(
        ca::launch_line(Syntax::Sway, "t", &argv(&["/usr/bin/rexon"])),
        Ok(vec!["exec /usr/bin/rexon".to_string()])
    );
    // A double quote inside the single word would break the wrapping.
    assert_eq!(
        ca::launch_line(Syntax::Sway, "t", &argv(&["/x/a \"b\""])),
        Err(Refusal::BadCharacters)
    );
}

#[test]
fn niri_kdl_and_niri_config_env() {
    let env = sandbox("niri");
    let path = format!("{}/niri/config.kdl", env.config_home);
    let before = "include \"extra.kdl\"\ninput {\n    keyboard { }\n}\n";
    put(&path, before);
    let after = cycle(&env, Compositor::Niri, &path, Some(before));
    assert!(
        after.contains("spawn-at-startup \"/opt/Rexon Apps/rexon-main-window\" \"--tray\"\n"),
        "{after}"
    );
    assert!(after.contains("// >>> rexon:tray >>>"), "{after}");

    let mut env2 = sandbox("niri_env");
    let custom = format!("{}/my-niri.kdl", env2.home);
    put(&custom, "layout {}\n");
    env2.vars.insert("NIRI_CONFIG".into(), custom.clone());
    cycle(&env2, Compositor::Niri, &custom, Some("layout {}\n"));
}

#[test]
fn niri_missing_config_is_not_created() {
    let mut env = sandbox("niri_none");
    env.installed = vec![Compositor::Niri];
    let r = ca::sync_command(&env, "tray", Some(&argv(TRAY)));
    assert_eq!(r.outcomes[0].result, Err(Refusal::ConfigMissing));
}

#[test]
fn river_init_inserted_before_exec_and_stays_executable() {
    let env = sandbox("river");
    let path = format!("{}/river/init", env.config_home);
    let before = "#!/bin/sh\nriverctl map normal Super Return spawn foot\nexec rill\n";
    put(&path, before);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    let mut e = env.clone();
    e.installed = vec![Compositor::River];
    ca::sync_command(&e, "tray", Some(&argv(TRAY)));
    let after = read(&path);
    let pos_block = after
        .find("'/opt/Rexon Apps/rexon-main-window' --tray &")
        .expect("строка есть");
    assert!(
        pos_block < after.find("exec rill").unwrap(),
        "блок обязан стоять до exec: {after}"
    );
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o755
    );
    ca::sync_command(&e, "tray", None);
    assert_eq!(read(&path), before);
}

#[test]
fn river_non_shell_init_refused() {
    let mut env = sandbox("river_bin");
    let path = format!("{}/river/init", env.config_home);
    put(&path, "#!/usr/bin/env python3\nprint(1)\n");
    env.installed = vec![Compositor::River];
    let r = ca::sync_command(&env, "tray", Some(&argv(TRAY)));
    assert_eq!(r.outcomes[0].result, Err(Refusal::Unsupported));
    assert_eq!(read(&path), "#!/usr/bin/env python3\nprint(1)\n");
}

#[test]
fn labwc_existing_and_created_with_system_autostart() {
    let env = sandbox("labwc");
    let path = format!("{}/labwc/autostart", env.config_home);
    let before = "swaybg -c '#113344' >/dev/null 2>&1 &\nwaybar &";
    put(&path, before);
    cycle(&env, Compositor::Labwc, &path, Some(before));

    let env2 = sandbox("labwc_new");
    let sys = format!("{}/labwc/autostart", env2.config_dirs[0]);
    put(&sys, "waybar &\n");
    let path2 = format!("{}/labwc/autostart", env2.config_home);
    let after = cycle(&env2, Compositor::Labwc, &path2, None);
    assert!(
        after.contains(&format!(". {sys}\n")),
        "системный autostart исполняется первым: {after}"
    );
}

#[test]
fn wayfire_inside_existing_section_and_plugin_check() {
    let env = sandbox("wayfire");
    let path = format!("{}/wayfire.ini", env.config_home);
    let before = "[core]\nplugins = \\\n  autostart \\\n  command\n\n[autostart]\nautostart_wf_shell = true\n";
    put(&path, before);
    let after = cycle(&env, Compositor::Wayfire, &path, Some(before));
    let head = after.find("[autostart]\n").unwrap();
    let key = after
        .find("rexon_tray = '/opt/Rexon Apps/rexon-main-window' --tray")
        .unwrap();
    assert!(
        head < key && key < after.find("autostart_wf_shell").unwrap(),
        "{after}"
    );

    let mut off = sandbox("wayfire_off");
    let p = format!("{}/wayfire.ini", off.config_home);
    put(&p, "[core]\nplugins = command expo\n");
    off.installed = vec![Compositor::Wayfire];
    let r = ca::sync_command(&off, "tray", Some(&argv(TRAY)));
    assert_eq!(r.outcomes[0].result, Err(Refusal::PluginOff));
}

#[test]
fn wayfire_missing_config_created_and_vendored_path() {
    let env = sandbox("wayfire_new");
    let path = format!("{}/wayfire.ini", env.config_home);
    let after = cycle(&env, Compositor::Wayfire, &path, None);
    assert!(after.contains("[autostart]\nrexon_tray = "), "{after}");

    let env2 = sandbox("wayfire_vendored");
    let vendored = format!("{}/wayfire/wayfire.ini", env2.config_home);
    put(&vendored, "[core]\n");
    cycle(&env2, Compositor::Wayfire, &vendored, Some("[core]\n"));
}

#[test]
fn update_changes_only_body_and_keeps_flags() {
    let env = sandbox("update");
    let path = format!("{}/sway/config", env.config_home);
    put(&path, "bar {}");
    let mut e = env.clone();
    e.installed = vec![Compositor::Sway];
    ca::sync_command(&e, "tray", Some(&argv(&["/old/rexon", "--tray"])));
    ca::sync_command(&e, "tray", Some(&argv(&["/new/rexon", "--tray"])));
    let t = read(&path);
    assert!(
        t.contains("exec /new/rexon --tray") && !t.contains("/old/"),
        "{t}"
    );
    ca::sync_command(&e, "tray", None);
    assert_eq!(read(&path), "bar {}");
}

#[test]
fn two_ids_live_side_by_side_and_come_off_independently() {
    let env = sandbox("two_ids");
    let path = format!("{}/niri/config.kdl", env.config_home);
    put(&path, "layout {}\n");
    let mut e = env.clone();
    e.installed = vec![Compositor::Niri];
    ca::sync_command(&e, "tray", Some(&argv(TRAY)));
    let with_tray = read(&path);
    ca::sync_command(&e, "session-splash", Some(&argv(&["/x/splash"])));
    ca::sync_command(&e, "session-splash", None);
    assert_eq!(read(&path), with_tray);
    ca::sync_command(&e, "tray", None);
    assert_eq!(read(&path), "layout {}\n");
}

#[test]
fn not_installed_compositor_gets_block_removed() {
    let env = sandbox("uninstalled");
    let path = format!("{}/sway/config", env.config_home);
    put(&path, "bar {}\n");
    let mut e = env.clone();
    e.installed = vec![Compositor::Sway];
    ca::sync_command(&e, "tray", Some(&argv(TRAY)));
    e.installed.clear();
    ca::sync_command(&e, "tray", Some(&argv(TRAY)));
    assert_eq!(read(&path), "bar {}\n");
}

/// The record stays plain (the old `NotShowIn=` with compositor names goes),
/// the line goes through the start-once helper where XDG may run the record.
#[test]
fn mirror_desktop_keeps_record_plain_and_guards_line() {
    let mut env = sandbox("mirror");
    put(&format!("{}/sway/config", env.config_home), "bar {}\n");
    put(
        &format!("{}/niri/config.kdl", env.config_home),
        "layout {}\n",
    );
    env.installed = vec![Compositor::Sway, Compositor::Niri, Compositor::Hyprland];
    let desktop = format!(
        "[Desktop Entry]\nType=Application\nNotShowIn=sway;Hyprland;niri;river;labwc;Wayfire;wayfire;\nName=Rexon\nExec={} --tray\n",
        rexon_core::installer::desktop_exec_arg(TRAY[0])
    );
    let m = ca::mirror_desktop(&env, "tray", &desktop);
    assert!(!m.desktop.contains("NotShowIn"), "{}", m.desktop);
    let guard = ca::guard_path(&env);
    assert_eq!(read(&guard), ca::GUARD_SCRIPT);
    let niri = read(&format!("{}/niri/config.kdl", env.config_home));
    assert!(
        niri.contains(&format!(
            "spawn-at-startup \"sh\" \"{guard}\" \"rexon\" \"/opt/Rexon Apps/rexon-main-window\" \"--tray\""
        )),
        "{niri}"
    );
    let sway = read(&format!("{}/sway/config", env.config_home));
    assert!(
        sway.contains(&format!(
            "exec sh {guard} rexon '/opt/Rexon Apps/rexon-main-window' --tray"
        )),
        "{sway}"
    );
    assert!(m
        .report
        .outcomes
        .iter()
        .all(|o| o.compositor == Compositor::Hyprland || o.line == ca::LineKind::Guarded));
    // A repeat changes nothing.
    let again = ca::mirror_desktop(&env, "tray", &m.desktop);
    assert_eq!(again.desktop, m.desktop);
    assert_eq!(read(&format!("{}/niri/config.kdl", env.config_home)), niri);
}

/// `dex -a` in the same config (or in a file it includes) — no line of ours:
/// dex starts the record, our line would be the second start.
#[test]
fn no_line_where_config_runs_xdg_autostart() {
    let mut env = sandbox("dex");
    let inc = format!("{}/sway/config.d/90-autostart.conf", env.config_home);
    put(&inc, "exec dex --autostart --environment sway\n");
    put(
        &format!("{}/sway/config", env.config_home),
        &format!("bar {{}}\ninclude {}/sway/config.d/*\n", env.config_home),
    );
    put(
        &format!("{}/niri/config.kdl", env.config_home),
        "// spawn-at-startup \"dex\" \"-a\"\nlayout {}\n",
    );
    env.installed = vec![Compositor::Sway, Compositor::Niri];
    let desktop = "[Desktop Entry]\nType=Application\nName=Rexon\nExec=/usr/bin/rexon --tray\n";
    // An old line of ours goes away too.
    ca::sync_command(&env, "tray", Some(&argv(&["/usr/bin/rexon", "--tray"])));
    let m = ca::mirror_desktop(&env, "tray", desktop);
    let sway = m
        .report
        .outcomes
        .iter()
        .find(|o| o.compositor == Compositor::Sway)
        .unwrap();
    assert_eq!(sway.line, ca::LineKind::Skipped);
    assert!(!read(&format!("{}/sway/config", env.config_home)).contains("rexon:tray"));
    // A commented-out dex does not count.
    let niri = m
        .report
        .outcomes
        .iter()
        .find(|o| o.compositor == Compositor::Niri)
        .unwrap();
    assert_eq!(niri.line, ca::LineKind::Guarded);
    // The session counts it as working: dex starts the record.
    env.vars.insert("SWAYSOCK".into(), "/run/sway".into());
    assert!(ca::works_in_current_session(
        &env,
        "tray",
        Some(desktop),
        || false
    ));
    assert!(m.report.current_refusal(&env).is_none());
}

/// A record XDG will not run in this compositor (`OnlyShowIn=` of another
/// desktop) gets a line WITHOUT the helper: nothing else would start it here.
#[test]
fn only_show_in_elsewhere_gives_plain_line() {
    let mut env = sandbox("onlyshowin");
    put(&format!("{}/sway/config", env.config_home), "bar {}\n");
    env.installed = vec![Compositor::Sway];
    let desktop = "[Desktop Entry]\nType=Application\nName=W\nExec=/usr/bin/w\nOnlyShowIn=MATE;\n";
    let m = ca::mirror_desktop_as(&env, "w", "w", desktop, ca::Scope::Installed);
    assert_eq!(m.report.outcomes[0].line, ca::LineKind::Plain);
    let sway = read(&format!("{}/sway/config", env.config_home));
    assert!(sway.contains("exec /usr/bin/w\n"), "{sway}");
    assert!(!std::path::Path::new(&ca::guard_path(&env)).exists());
}

/// Uninstalling Rexon: its records and lines go, a Conky widget's record and
/// line (and the helper they use) stay.
#[test]
fn uninstall_keeps_conky_working() {
    let mut env = sandbox("uninstall");
    put(&format!("{}/sway/config", env.config_home), "bar {}\n");
    env.installed = vec![Compositor::Sway];
    let tray = rexon_core::tray::autostart_path(Some(&env.config_home), &env.home);
    let tray_text = "[Desktop Entry]\nType=Application\nName=Rexon\nExec=/usr/bin/rexon --tray\n";
    put(&tray, tray_text);
    ca::mirror_desktop(&env, "tray", tray_text);
    let conky = format!("{}/autostart/rexon-conky-w.desktop", env.config_home);
    let conky_text = "[Desktop Entry]\nType=Application\nName=Conky — w\nExec=conky -c /h/w.conf\n";
    put(&conky, conky_text);
    ca::mirror_desktop_as(
        &env,
        "conky-w",
        "rexon-conky-w",
        conky_text,
        ca::Scope::Installed,
    );
    let removed = ca::remove_rexon_autostart(&env);
    assert!(removed.contains(&tray), "{removed:?}");
    assert!(!std::path::Path::new(&tray).exists());
    assert!(std::path::Path::new(&conky).exists());
    let sway = read(&format!("{}/sway/config", env.config_home));
    assert!(!sway.contains("rexon:tray"), "{sway}");
    assert!(sway.contains("rexon:conky-w"), "{sway}");
    assert!(std::path::Path::new(&ca::guard_path(&env)).exists());
    // Without the Conky line nothing refers to the helper — it goes too.
    ca::remove_everywhere(&env, "conky-w");
    ca::remove_rexon_autostart(&env);
    assert!(!std::path::Path::new(&ca::guard_path(&env)).exists());
}

/// Every record Rexon writes for its own programs passes
/// `desktop-file-validate` (skipped where the validator is not installed).
#[test]
fn rexon_records_pass_desktop_file_validate() {
    let Some(validator) = rexon_core::utils::which(
        "desktop-file-validate",
        std::env::var("PATH").ok().as_deref(),
    ) else {
        eprintln!("desktop-file-validate is not installed — skipped");
        return;
    };
    let mut env = sandbox("validate");
    put(&format!("{}/sway/config", env.config_home), "bar {}\n");
    env.installed = Compositor::ALL.to_vec();
    let exec_tray = rexon_core::tray::autostart_exec(
        &rexon_core::installer::LaunchEntry::MainWindow("/opt/My Rexon/rexon-main-window".into()),
        None,
    )
    .expect("tray exec");
    let records = vec![
        (
            "tray",
            rexon_core::tray::autostart_desktop_content(&exec_tray),
        ),
        (
            "appdefaults",
            rexon_core::appdefaults::autostart_desktop_content("/usr/bin/rexon"),
        ),
        (
            "session-splash",
            rexon_core::session_splash::autostart_desktop_content(
                "/usr/bin/rexon --session-splash",
            ),
        ),
        (
            "wallpaper-engine",
            rexon_core::we_client::autostart_desktop_content("/usr/bin/waywallen"),
        ),
        (
            "fcitx",
            rexon_core::appdefaults::confined_autostart_text(
                "[Desktop Entry]\nType=Application\nName=Fcitx 5\nExec=fcitx5\nOnlyShowIn=GNOME;\n",
                rexon_core::appdefaults::CONFINED_AUTOSTARTS[1].only_show_in,
            ),
        ),
    ];
    for (id, text) in records {
        let m = ca::mirror_desktop(&env, id, &text);
        let file = format!("{}/check-{id}.desktop", env.home);
        put(&file, &m.desktop);
        let out = std::process::Command::new(&validator)
            .arg(&file)
            .output()
            .unwrap();
        assert!(
            out.status.success() && out.stdout.is_empty(),
            "{id}: {}{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr),
            m.desktop
        );
        assert!(!m.desktop.contains("sh -c"), "{id}: {}", m.desktop);
    }
}

/// The check after login, on traces.
#[test]
fn verdict_counts_traces() {
    let sit = ca::Situation {
        compositor_session: true,
        has_line: true,
        config_runs_xdg: false,
        record_shown: true,
    };
    let mut seen = ca::Seen::default();
    assert_eq!(ca::verdict(sit, &seen), ca::Verdict::Never);
    seen.line_unit = 1;
    seen.unit_exists = true;
    seen.unit_ran = true;
    assert_eq!(
        ca::verdict(sit, &seen),
        ca::Verdict::Once,
        "the hand-over is the same start"
    );
    seen.line_direct = 1;
    assert_eq!(ca::verdict(sit, &seen), ca::Verdict::Twice(2));
    // A full desktop: nothing of ours can start twice there.
    let full = ca::Situation {
        compositor_session: false,
        ..sit
    };
    assert_eq!(ca::verdict(full, &seen), ca::Verdict::NotObservable);
    // dex: its start is unseen; a unit start on top is a second one.
    let dex = ca::Situation {
        has_line: false,
        config_runs_xdg: true,
        ..sit
    };
    assert_eq!(
        ca::verdict(dex, &ca::Seen::default()),
        ca::Verdict::NotObservable
    );
    let unit_only = ca::Seen {
        unit_exists: true,
        unit_ran: true,
        ..Default::default()
    };
    assert_eq!(ca::verdict(dex, &unit_only), ca::Verdict::Twice(2));
    // "Only in KDE" in sway: not meant to start here.
    let elsewhere = ca::Situation {
        has_line: false,
        record_shown: false,
        ..sit
    };
    assert_eq!(
        ca::verdict(elsewhere, &ca::Seen::default()),
        ca::Verdict::NotObservable
    );
}

#[test]
fn ledger_and_unit_traces_of_this_login_only() {
    let text = "100 direct wayland-1\n200 unit wayland-1\n205 direct wayland-2\nbroken\n210 direct wayland-1\n";
    let lines = ca::ledger_of_login(text, 150, "wayland-1");
    assert_eq!(
        lines,
        vec![
            "200 unit wayland-1".to_string(),
            "210 direct wayland-1".to_string()
        ]
    );
    let mut seen = ca::Seen::default();
    ca::count_ledger(&mut seen, &lines);
    assert_eq!((seen.line_unit, seen.line_direct), (1, 1));
    let show = "LoadState=loaded\nActiveState=inactive\nInactiveExitTimestamp=@300\n";
    assert_eq!(ca::unit_trace(show, 150), (true, true));
    assert_eq!(
        ca::unit_trace(show, 400),
        (true, false),
        "a run of an earlier login"
    );
    assert_eq!(
        ca::unit_trace(
            "LoadState=not-found\nActiveState=inactive\nInactiveExitTimestamp=\n",
            0
        ),
        (false, false)
    );
}

#[test]
fn report_has_the_fields_the_developer_needs() {
    let item = ca::ItemReport {
        item: ca::CheckItem {
            id: "tray".into(),
            desktop_id: "rexon".into(),
            record_path: "/h/.config/autostart/rexon.desktop".into(),
        },
        name: "Rexon".into(),
        seen: ca::Seen {
            line_direct: 1,
            unit_exists: true,
            unit_ran: true,
            ledger: vec!["200 direct wayland-1".into()],
            ..Default::default()
        },
        situation: ca::Situation {
            compositor_session: true,
            has_line: true,
            config_runs_xdg: false,
            record_shown: true,
        },
        verdict: ca::Verdict::Twice(2),
        repaired: vec![],
        repeated: false,
    };
    assert!(item.needs_notice());
    let session = ca::ReportSession {
        rexon_version: "0.1.4".into(),
        os: "CachyOS".into(),
        xdg_current_desktop: "sway:wlroots".into(),
        session_type: "wayland".into(),
        wayland_display: "wayland-1".into(),
        compositor: "Sway".into(),
        launch_way: "sway-systemd".into(),
    };
    let files = vec![
        ca::ReportFile {
            path: "/h/.config/autostart/rexon.desktop".into(),
            text: Some("[Desktop Entry]\nExec=rexon --tray\n".into()),
        },
        ca::ReportFile {
            path: "/h/.local/share/autostart-helpers/start-once".into(),
            text: None,
        },
    ];
    let r = ca::report_text(&session, &[item.clone()], &files);
    for field in [
        "Rexon autostart report",
        "Rexon version: 0.1.4",
        "OS: CachyOS",
        "XDG_CURRENT_DESKTOP: sway:wlroots",
        "Compositor: Sway",
        "Session started by: sway-systemd",
        "Result: started 2 times",
        "Starts: compositor line direct 1",
        "Helper log: 200 direct wayland-1",
        "== Files",
        "Exec=rexon --tray",
        "start-once (missing)",
    ] {
        assert!(r.contains(field), "no «{field}»:\n{r}");
    }
    let (title, body) = ca::notice_text(&item);
    assert!(
        title.contains("Rexon") && body.contains('2'),
        "{title} / {body}"
    );
    // A problem repaired this login waits for the next one; repeated — said.
    let repaired = ca::ItemReport {
        repaired: vec!["/x".into()],
        ..item.clone()
    };
    assert!(!repaired.needs_notice());
    assert!(ca::ItemReport {
        repeated: true,
        ..repaired
    }
    .needs_notice());
    let counts = ca::next_problem_counts(&[("rexon".into(), 1)], &[item]);
    assert_eq!(counts, vec![("rexon".to_string(), 2)]);
    assert_eq!(
        ca::parse_problem_counts(&ca::serialize_problem_counts(&counts)),
        counts
    );
}

/// The helper itself, run by `sh`: without systemd (a PATH without
/// systemctl) it starts the program and writes `direct` into the log.
#[test]
fn guard_script_starts_directly_without_systemd() {
    let env = sandbox("guard-run");
    ca::ensure_guard(&env).unwrap();
    let root = std::path::Path::new(&env.home)
        .parent()
        .unwrap()
        .to_path_buf();
    let rt = root.join("run");
    fs::create_dir_all(&rt).unwrap();
    let bin = root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    // Only the tools the helper needs besides systemd.
    for tool in ["mkdir", "date", "printf", "grep", "sleep"] {
        if let Some(p) = rexon_core::utils::which(tool, Some("/usr/bin:/bin")) {
            let _ = std::os::unix::fs::symlink(p, bin.join(tool));
        }
    }
    let out = root.join("out");
    let status = std::process::Command::new("/bin/sh")
        .arg(ca::guard_path(&env))
        .arg("rexon")
        .arg("/bin/sh")
        .arg("-c")
        .arg(format!("echo started > {}", out.display()))
        .env_clear()
        .env("PATH", &bin)
        .env("XDG_RUNTIME_DIR", &rt)
        .env("WAYLAND_DISPLAY", "wayland-7")
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(read(&out.to_string_lossy()), "started\n");
    let log = read(&rt.join("autostart-helpers/rexon.log").to_string_lossy());
    assert!(log.ends_with(" direct wayland-7\n"), "{log}");
}

#[test]
fn unit_name_matches_systemd_escape() {
    assert_eq!(ca::xdg_unit_name("rexon"), "app-rexon@autostart.service");
    assert_eq!(
        ca::xdg_unit_name("rexon-conky-a b"),
        "app-rexon\\x2dconky\\x2da\\x20b@autostart.service"
    );
    if let Some(se) =
        rexon_core::utils::which("systemd-escape", std::env::var("PATH").ok().as_deref())
    {
        for id in [
            "rexon-session-splash",
            "rexon-conky-Мой виджет",
            ".x",
            "a.b_c:d",
        ] {
            let out = std::process::Command::new(&se)
                .arg("--")
                .arg(id)
                .output()
                .unwrap();
            assert_eq!(
                String::from_utf8_lossy(&out.stdout).trim_end(),
                ca::systemd_escape(id),
                "{id}"
            );
        }
    }
}

#[test]
fn record_visibility_and_registered_names() {
    let r = "[Desktop Entry]\nExec=x\n";
    assert!(ca::record_shown_in(r, &["sway"]));
    assert!(!ca::record_shown_in(
        &format!("{r}OnlyShowIn=KDE;\n"),
        &["sway"]
    ));
    assert!(ca::record_shown_in(
        &format!("{r}OnlyShowIn=KDE;X-sway;\n"),
        &["X-sway"]
    ));
    assert!(!ca::record_shown_in(
        &format!("{r}NotShowIn=sway;\n"),
        &["sway"]
    ));
    assert!(!ca::record_shown_in(
        &format!("{r}Hidden=true\n"),
        &["sway"]
    ));
    assert!(!ca::record_shown_in(
        &format!("{r}X-GNOME-Autostart-enabled=false\n"),
        &["sway"]
    ));
    assert!(ca::is_registered_desktop("DDE") && ca::is_registered_desktop("X-Cinnamon"));
    assert!(!ca::is_registered_desktop("Deepin") && !ca::is_registered_desktop("sway"));
    assert_eq!(
        ca::without_unregistered_not_show_in(
            "[Desktop Entry]\nNotShowIn=sway;Hyprland;niri;river;labwc;Wayfire;wayfire;\nExec=x\n"
        ),
        "[Desktop Entry]\nExec=x\n"
    );
    assert_eq!(
        ca::without_unregistered_not_show_in("[Desktop Entry]\nNotShowIn=KDE;sway;\nExec=x\n"),
        "[Desktop Entry]\nNotShowIn=KDE;\nExec=x\n"
    );
    for (line, runs) in [
        ("exec dex -a", true),
        ("exec dex --autostart --environment sway", true),
        ("exec-once = /usr/bin/dex -ae Hyprland", true),
        ("spawn-at-startup \"dex\" \"-a\"", true),
        ("hl.exec_cmd(\"dex -a\")", true),
        ("exec fbautostart", true),
        ("exec dex ~/x.desktop", false),
        ("exec index -a", false),
        ("exec swaybg -i dex.png", false),
    ] {
        assert_eq!(ca::line_runs_xdg_autostart(line), runs, "{line}");
    }
}

#[test]
fn session_detection_prefers_full_desktop() {
    let mut env = sandbox("detect");
    env.vars.insert("LABWC_PID".into(), "1".into());
    env.current_desktop = vec!["Budgie".into(), "GNOME".into()];
    assert_eq!(ca::current_session(&env), ca::CurrentSession::FullDesktop);
    env.current_desktop = vec!["labwc".into(), "wlroots".into()];
    assert_eq!(
        ca::current_session(&env),
        ca::CurrentSession::Compositor(Compositor::Labwc)
    );
    env.vars.clear();
    env.current_desktop = vec!["Hyprland".into()];
    assert_eq!(
        ca::current_session(&env),
        ca::CurrentSession::Compositor(Compositor::Hyprland)
    );
    env.current_desktop.clear();
    assert_eq!(ca::current_session(&env), ca::CurrentSession::Unknown);
}

#[test]
fn status_is_truthful_in_compositor_session() {
    let mut env = sandbox("status");
    env.vars.insert("NIRI_SOCKET".into(), "/run/niri".into());
    env.installed = vec![Compositor::Niri];
    let desktop = "[Desktop Entry]\nType=Application\nExec=x\n";
    // No config, the XDG target is not raised — it will not work.
    assert!(!ca::works_in_current_session(
        &env,
        "tray",
        Some(desktop),
        || false
    ));
    // niri-session raises xdg-desktop-autostart.target — it will work.
    assert!(ca::works_in_current_session(
        &env,
        "tray",
        Some(desktop),
        || true
    ));
    // The entry is hidden from niri and there is no line — it will not work even with the target.
    let hidden = ca::with_not_show_in(desktop, &["niri"]);
    assert!(!ca::works_in_current_session(
        &env,
        "tray",
        Some(&hidden),
        || true
    ));
    // The line is in place — it will work.
    put(
        &format!("{}/niri/config.kdl", env.config_home),
        "layout {}\n",
    );
    ca::sync_command(&env, "tray", Some(&argv(&["x"])));
    assert!(ca::works_in_current_session(
        &env,
        "tray",
        Some(&hidden),
        || false
    ));
    // A full desktop — as before.
    env.vars.clear();
    env.current_desktop = vec!["KDE".into()];
    assert!(ca::works_in_current_session(&env, "nothing", None, || {
        false
    }));
}

#[test]
fn foreign_block_helper_roundtrip() {
    // A common helper for foreign lines (desktop shell, etc.).
    let env = sandbox("helper");
    let path = format!("{}/hypr/hyprland.conf", env.config_home);
    let before = "monitor=,preferred,auto,1\n";
    put(&path, before);
    let body = vec!["exec-once = qs -c noctalia-shell".to_string()];
    assert_eq!(
        ca::ensure_block(&path, Syntax::HyprConf, "shell", &body, None),
        Ok(Change::Written)
    );
    assert_eq!(
        ca::ensure_block(&path, Syntax::HyprConf, "shell", &body, None),
        Ok(Change::Unchanged)
    );
    assert_eq!(
        ca::remove_block(&path, Syntax::HyprConf, "shell"),
        Ok(Change::Removed)
    );
    assert_eq!(read(&path), before);
    let missing = format!("{}/nope.conf", env.config_home);
    assert_eq!(
        ca::ensure_block(&missing, Syntax::HyprConf, "shell", &body, None),
        Err(Refusal::ConfigMissing)
    );
    assert_eq!(
        ca::remove_block(&missing, Syntax::HyprConf, "shell"),
        Ok(Change::Unchanged)
    );
}

/// The refusal strings are in the catalog and translated into Russian and German
/// (Russian is the source of meaning). The catalog is built by a real `msgfmt`.
#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po with the real msgfmt"
)]
fn refusal_texts_are_translated() {
    use rexon_core::i18n;
    let msgids = [
        "its settings file wasn't found",
        "its settings file is arranged in a way Rexon can't safely add to",
        "the launch command has characters this settings file can't hold",
        "startup programs are turned off in its settings",
        "its settings file couldn't be changed (%1)",
        "%1 doesn't start programs from the common startup list, and Rexon couldn't add itself to its settings: %2.",
        "Add this line to %1 yourself: %2",
    ];
    // The catalog keys are exactly the strings the module returns. The language is pinned:
    // otherwise `text()` returns the translation for the machine's locale (on a Russian or
    // German machine this one check went red), and in the full run it was green only
    // because a neighbouring check managed to switch the process language.
    let _lang = i18n_pin::en();
    assert_eq!(Refusal::ConfigMissing.text(), msgids[0]);
    assert_eq!(
        Refusal::Io("x".into()).text(),
        "its settings file couldn't be changed (x)"
    );
    // The Russian original is checked through the built catalog: msgmerge wraps
    // a long msgstr over several po lines, and searching the file text breaks.
    let ru_not_covered = "%1 не запускает программы из общего списка автозапуска, а вписать Rexon в его настройки не удалось: %2.";
    for lang in rexon_core::i18n::parse_linguas(rexon_core::i18n::LINGUAS) {
        let po = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../po/{lang}.po"));
        let out = std::env::temp_dir().join(format!("rexon-ca-{lang}-{}.mo", std::process::id()));
        let ok = std::process::Command::new("msgfmt")
            .arg("--check")
            .arg("-o")
            .arg(&out)
            .arg(&po)
            .status()
            .expect("msgfmt запускается")
            .success();
        assert!(ok, "msgfmt отверг {}", po.display());
        let cat = i18n::Catalog::load(&out).expect("каталог читается");
        let _ = fs::remove_file(&out);
        for id in msgids {
            let got = cat
                .get(None, id)
                .unwrap_or_else(|| panic!("{lang}: нет перевода «{id}»"));
            assert_ne!(got, id, "{lang}: не переведено «{id}»");
            assert_eq!(
                id.matches('%').count(),
                got.matches('%').count(),
                "{lang}: «{id}»"
            );
        }
        if lang == "ru" {
            assert_eq!(cat.get(None, msgids[5]), Some(ru_not_covered));
        }
    }
}

/// Two blocks in a file without a trailing `\n`: removal in install order does not
/// glue the second block's marker to the person's last line, and after
/// removing both the file is byte for byte the former one. In reverse order too.
#[test]
fn two_blocks_removed_in_install_order_keep_bytes() {
    let write = |e: TextEdit| match e {
        TextEdit::Write(t) => t,
        other => panic!("ждали Write, пришло {other:?}"),
    };
    for syntax in [
        Syntax::Sway,
        Syntax::HyprConf,
        Syntax::NiriKdl,
        Syntax::Shell,
    ] {
        let body = |id: &str| match syntax {
            Syntax::Sway => vec![format!("exec {id}")],
            Syntax::HyprConf => vec![format!("exec-once = {id}")],
            Syntax::NiriKdl => vec![format!("spawn-at-startup \"{id}\"")],
            _ => vec![format!("{id} &")],
        };
        let before = "first line\nlast line without newline";
        let one = write(ca::upsert_text(Some(before), syntax, "tray", &body("a"), &[]).unwrap());
        let two =
            write(ca::upsert_text(Some(&one), syntax, "session-env", &body("b"), &[]).unwrap());

        // In install order.
        let mid = write(ca::remove_text(&two, syntax, "tray"));
        assert!(
            mid.starts_with(&format!("{before}\n")),
            "{syntax:?}: метка прилипла к строке человека:\n{mid}"
        );
        assert!(
            ca::has_block(&mid, syntax, "session-env"),
            "{syntax:?}:\n{mid}"
        );
        assert_eq!(
            write(ca::remove_text(&mid, syntax, "session-env")),
            before,
            "{syntax:?}"
        );

        // In reverse order.
        let mid = write(ca::remove_text(&two, syntax, "session-env"));
        assert_eq!(mid, one, "{syntax:?}");
        assert_eq!(
            write(ca::remove_text(&mid, syntax, "tray")),
            before,
            "{syntax:?}"
        );
    }
}

/// A file created by us with two blocks: removing the first hands "the file is ours" over
/// to the second — after removing both the file is deleted rather than left empty.
#[test]
fn two_blocks_in_our_new_file_delete_it_in_the_end() {
    let syntax = Syntax::Shell;
    let one = match ca::upsert_text(None, syntax, "tray", &["a &".into()], &[]).unwrap() {
        TextEdit::Write(t) => t,
        e => panic!("{e:?}"),
    };
    let two =
        match ca::upsert_text(Some(&one), syntax, "session-env", &["b &".into()], &[]).unwrap() {
            TextEdit::Write(t) => t,
            e => panic!("{e:?}"),
        };
    let mid = match ca::remove_text(&two, syntax, "tray") {
        TextEdit::Write(t) => t,
        e => panic!("{e:?}"),
    };
    assert_eq!(
        ca::remove_text(&mid, syntax, "session-env"),
        TextEdit::Delete,
        "{mid}"
    );
}

/// The person appended lines after our block: the line break before them
/// stays, otherwise their line would be glued to the last line before the block.
#[test]
fn foreign_lines_after_block_keep_their_newline() {
    let syntax = Syntax::Sway;
    let one = match ca::upsert_text(
        Some("set $mod Mod4"),
        syntax,
        "tray",
        &["exec a".into()],
        &[],
    )
    .unwrap()
    {
        TextEdit::Write(t) => t,
        e => panic!("{e:?}"),
    };
    let edited = format!("{one}bindsym $mod+Return exec foot\n");
    assert_eq!(
        ca::remove_text(&edited, syntax, "tray"),
        TextEdit::Write("set $mod Mod4\nbindsym $mod+Return exec foot\n".into())
    );
}

/// Uninstalling Rexon also removes the session variables block — including from
/// `~/.xprofile` and `labwc/environment`, which are not among the compositor
/// configs — and the files return to their former bytes.
#[test]
fn remove_all_rexon_takes_session_env_too() {
    assert!(ca::REXON_IDS.contains(&ca::ID_SESSION_ENV));
    let env = sandbox("remove_all_session_env");
    let body = vec!["export TERMINAL='kitty'".to_string()];
    let files = [
        (
            format!("{}/.xprofile", env.home),
            "xrdb -merge ~/.Xresources",
        ),
        (
            format!("{}/labwc/environment", env.config_home),
            "XKB_DEFAULT_LAYOUT=us\n",
        ),
    ];
    for (path, before) in &files {
        let with =
            match ca::upsert_text(Some(before), Syntax::Shell, ca::ID_SESSION_ENV, &body, &[])
                .unwrap()
            {
                TextEdit::Write(t) => t,
                e => panic!("{e:?}"),
            };
        put(path, &with);
    }
    let done = ca::remove_all_rexon(&env);
    assert_eq!(done.len(), files.len(), "{done:?}");
    for (path, before) in &files {
        assert_eq!(read(path), *before, "{path}");
    }
}

fn written(e: TextEdit) -> String {
    match e {
        TextEdit::Write(t) => t,
        other => panic!("ждали Write, пришло {other:?}"),
    }
}

/// The sway file was created by Rexon (a block with `+new` and an `include` of the system one), and
/// a second block of ours came after it. Removing the first does not take the `include` away: while the file
/// has our lines, without it sway would be left without the system config and
/// keys. After removing both the file is deleted.
#[test]
fn sway_include_stays_while_our_blocks_remain() {
    let syntax = Syntax::Sway;
    let include = vec!["include /etc/sway/config".to_string()];
    let one = written(ca::upsert_text(None, syntax, "tray", &["exec a".into()], &include).unwrap());
    let two = written(
        ca::upsert_text(
            Some(&one),
            syntax,
            "session-splash",
            &["exec b".into()],
            &include,
        )
        .unwrap(),
    );
    assert_eq!(two.matches("include /etc/sway/config").count(), 1, "{two}");

    let mid = written(ca::remove_text(&two, syntax, "tray"));
    assert!(
        mid.contains("include /etc/sway/config\n"),
        "include ушёл вместе с первым блоком:\n{mid}"
    );
    assert!(mid.contains("exec b") && !mid.contains("exec a"), "{mid}");
    assert!(
        mid.find("include").unwrap() < mid.find("exec b").unwrap(),
        "include должен идти до строк запуска:\n{mid}"
    );
    // Repeating the install of the second block does not duplicate the include and changes nothing.
    assert_eq!(
        ca::upsert_text(
            Some(&mid),
            syntax,
            "session-splash",
            &["exec b".into()],
            &include
        )
        .unwrap(),
        TextEdit::Unchanged
    );
    assert_eq!(
        ca::remove_text(&mid, syntax, "session-splash"),
        TextEdit::Delete,
        "{mid}"
    );

    // Reverse order — as before: the file is deleted.
    let mid = written(ca::remove_text(&two, syntax, "session-splash"));
    assert_eq!(mid, one);
    assert_eq!(ca::remove_text(&mid, syntax, "tray"), TextEdit::Delete);

    // The person appended their own lines to our file: the include stays before them.
    let edited = format!("{one}bindsym Mod4+Return exec foot\n");
    assert_eq!(
        written(ca::remove_text(&edited, syntax, "tray")),
        "include /etc/sway/config\nbindsym Mod4+Return exec foot\n"
    );
}

/// The same on disk through `sync_command`: a created `~/.config/sway/config`
/// with two of our lines; removing the first keeps the `include`.
#[test]
fn sway_created_config_keeps_include_on_disk() {
    let env = sandbox("sway_two_blocks");
    put(
        &format!("{}/sway/config", env.sysconf),
        "bindsym Mod4+Return exec foot\n",
    );
    let path = format!("{}/sway/config", env.config_home);
    let mut e = env.clone();
    e.installed = vec![Compositor::Sway];
    ca::sync_command(&e, "tray", Some(&argv(TRAY)));
    ca::sync_command(&e, "session-splash", Some(&argv(&["/x/splash"])));
    ca::sync_command(&e, "tray", None);
    let t = read(&path);
    assert!(
        t.contains(&format!("include {}/sway/config\n", env.sysconf)),
        "{t}"
    );
    assert!(t.contains("exec /x/splash"), "{t}");
    ca::sync_command(&e, "session-splash", None);
    assert!(!Path::new(&path).exists(), "заведённый файл не удалён");
}

/// labwc (its own `autostart` is executed by the system one) and Wayfire (the
/// `[autostart]` header was created by the first block): the second block does not hide inside the first,
/// and the preamble moves to the second. Both removal orders restore the file.
#[test]
fn preamble_moves_to_next_block_labwc_and_wayfire() {
    let cases: [(Syntax, Vec<String>, [&str; 2]); 2] = [
        (
            Syntax::Shell,
            vec![". /etc/xdg/labwc/autostart".into()],
            ["a &", "b &"],
        ),
        (Syntax::WayfireIni, vec![], ["rexon_a = a", "rexon_b = b"]),
    ];
    for (syntax, pre, [a, b]) in cases {
        let one = written(ca::upsert_text(None, syntax, "tray", &[a.into()], &pre).unwrap());
        let two = written(
            ca::upsert_text(Some(&one), syntax, "session-splash", &[b.into()], &pre).unwrap(),
        );
        // The second block is entirely after the first, not inside it.
        assert!(
            two.starts_with(&one),
            "{syntax:?}: второй блок лёг внутрь первого:\n{two}"
        );
        let mid = written(ca::remove_text(&two, syntax, "tray"));
        let head = if syntax == Syntax::Shell {
            ". /etc/xdg/labwc/autostart"
        } else {
            "[autostart]"
        };
        assert!(
            mid.contains(head) && mid.find(head).unwrap() < mid.find(b).unwrap(),
            "{syntax:?}:\n{mid}"
        );
        assert_eq!(
            ca::remove_text(&mid, syntax, "session-splash"),
            TextEdit::Delete,
            "{syntax:?}: {mid}"
        );
    }
    // Wayfire, a foreign file without a section: after removing both — the former bytes.
    let before = "[core]\nplugins = autostart\n";
    let one = written(
        ca::upsert_text(
            Some(before),
            Syntax::WayfireIni,
            "tray",
            &["rexon_a = a".into()],
            &[],
        )
        .unwrap(),
    );
    let two = written(
        ca::upsert_text(
            Some(&one),
            Syntax::WayfireIni,
            "session-splash",
            &["rexon_b = b".into()],
            &[],
        )
        .unwrap(),
    );
    assert_eq!(two.matches("[autostart]").count(), 1, "{two}");
    let mid = written(ca::remove_text(&two, Syntax::WayfireIni, "tray"));
    assert!(mid.contains("[autostart]\nrexon_b = b"), "{mid}");
    assert_eq!(
        written(ca::remove_text(&mid, Syntax::WayfireIni, "session-splash")),
        before
    );
}
