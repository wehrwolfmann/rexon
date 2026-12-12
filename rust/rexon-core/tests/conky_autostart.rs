//! Conky widget autostart ([`rexon_core::conky_autostart`]): golden
//! `.desktop` files (delay, «только здесь», overlay, KDE after the panel),
//! lines for compositors without XDG autostart, and a stand of a real headless sway
//! in a private home directory.

use rexon_core::compositor_autostart::{Compositor, SessionEnv};
use rexon_core::conky_autostart::{self as ca, Options};

fn tmp(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rexon-conky-auto-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Puts the launch script where the record expects it and returns the
/// record's command.
fn installed_argv(entry: &rexon_core::ext_manager::ConkyEntry) -> Vec<String> {
    let p = std::path::Path::new(&entry.script_path);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, &entry.script).unwrap();
    let exec = entry
        .desktop
        .lines()
        .find_map(|l| l.strip_prefix("Exec="))
        .unwrap();
    rexon_core::compositor_autostart::exec_argv(exec).unwrap()
}

fn opts(delay: u32, only_in: &[&str]) -> Options {
    Options {
        delay,
        only_in: only_in.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn golden_entries() {
    let conf = "/h/.config/conky/My W/conky.conf";
    let e = rexon_core::ext_manager::conky_desktop_entry_with(
        "My W",
        conf,
        None,
        None,
        &opts(20, &["MATE"]),
        "/h/.local/share/autostart-helpers/rexon-conky-My W.sh",
    );
    assert_eq!(
        e.desktop,
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Conky — My W\n\
         Comment=Rexon Conky widget: My W\n\
         Exec=sh \"/h/.local/share/autostart-helpers/rexon-conky-My W.sh\" \"/h/.config/conky/My W/conky.conf\"\n\
         Path=/h/.config/conky/My W\n\
         OnlyShowIn=MATE;\n\
         X-Rexon-Conky-Delay=20\n\
         X-GNOME-Autostart-enabled=true\n\
         X-KDE-autostart-after=panel\n\
         StartupNotify=false\n\
         Terminal=false\n"
    );
    let body = format!(
        "sleep 20 && {}cd \"$(dirname \"$0\")\" && exec conky -c \"${{rexon_xw:-$0}}\"",
        rexon_core::conky_overlay::xwayland_shell(false, None)
    );
    assert_eq!(
        e.script,
        format!(
            "#!/bin/sh\n\
             # Starts the Conky widget \"My W\" at login: the autostart record\n\
             # and the window manager's startup line both run this file.\n\
             exec sh -c {} \"$@\"\n",
            rexon_core::compositor_autostart::shell_quote(&body)
        )
    );
    // Without a delay and a desktop — no `sleep`, no `OnlyShowIn`, "after the panel".
    let plain = rexon_core::ext_manager::conky_desktop_entry("w", "/h/w/c.conf", "/s/x.sh");
    assert!(
        !plain.script.contains("sleep")
            && !plain.desktop.contains("OnlyShowIn")
            && !plain.desktop.contains(ca::DELAY_KEY),
        "{plain:?}"
    );
    assert!(plain.desktop.contains("\nX-KDE-autostart-after=panel\n"));
    // With an overlay: conky with the overlay, the delay is the same.
    let via = rexon_core::ext_manager::conky_desktop_entry_with(
        "w",
        "/h/w/c.conf",
        Some("/s/o.rexon.conf"),
        None,
        &opts(5, &[]),
        "/s/x.sh",
    );
    let exec = via
        .desktop
        .lines()
        .find_map(|l| l.strip_prefix("Exec="))
        .unwrap();
    let argv = rexon_core::compositor_autostart::exec_argv(exec).unwrap();
    assert_eq!(argv, ["sh", "/s/x.sh", "/s/o.rexon.conf", "/h/w/c.conf"]);
    // Before launch — switch to XWayland, where Wayland output is unsuitable.
    let body = format!(
        "sleep 5 && {}cd \"$(dirname \"$1\")\" && exec conky -c \"${{rexon_xw:-$0}}\"",
        rexon_core::conky_overlay::xwayland_shell(false, None)
    );
    assert!(
        via.script
            .contains(&rexon_core::compositor_autostart::shell_quote(&body)),
        "{}",
        via.script
    );
}

/// Every record Rexon writes for a Conky widget is a plain, valid desktop
/// entry: `desktop-file-validate` is silent, and `Exec=` holds no `sh -c`
/// and no `$` (`systemd-xdg-autostart-generator` keeps `\$` as is).
#[test]
fn every_conky_record_is_valid() {
    let d = tmp("validate");
    let have = std::process::Command::new("desktop-file-validate")
        .arg("--help")
        .output()
        .is_ok();
    if !have {
        eprintln!("НЕ ПРОВЕРЕНО: desktop-file-validate не стоит (пакет desktop-file-utils)");
    }
    let s = |p: &str| p.to_string();
    let conf = s("/h/.config/conky/It's \"my\" w/conky.conf");
    let script = d
        .join("helpers/rexon-conky-w.sh")
        .to_string_lossy()
        .into_owned();
    let plan = rexon_core::conky_theme::ScriptLaunch {
        dir: s("/h/.conky/Theme X"),
        script: s("/h/.conky/Theme X/start.sh"),
        argv: vec![s("bash"), s("/h/.conky/Theme X/start.sh")],
    };
    let only: [&[&str]; 4] = [
        &[],
        &["MATE"],
        &["sway"],
        &["niri", "wlroots", "X-Cinnamon"],
    ];
    let mut records = Vec::new();
    for delay in [0, 15] {
        for o in only {
            let o = opts(delay, o);
            records.push(rexon_core::ext_manager::conky_desktop_entry_with(
                "w", &conf, None, None, &o, &script,
            ));
            records.push(rexon_core::ext_manager::conky_desktop_entry_with(
                "w",
                &conf,
                Some("/s/o x.rexon.conf"),
                Some("/s/x 1.rexon.conf"),
                &o,
                &script,
            ));
            let env = SessionEnv {
                home: d.to_string_lossy().into_owned(),
                config_home: d.join(".config").to_string_lossy().into_owned(),
                ..Default::default()
            };
            let b = ca::build_script(&env, "theme", "Theme X", &plan, Some(&conf), &o);
            records.push(rexon_core::ext_manager::ConkyEntry {
                desktop: b.desktop,
                script_path: b.script_path,
                script: b.script,
            });
        }
    }
    for (i, r) in records.iter().enumerate() {
        let exec = r
            .desktop
            .lines()
            .find_map(|l| l.strip_prefix("Exec="))
            .unwrap();
        assert!(!exec.contains("sh -c") && !exec.contains('$'), "{exec}");
        assert!(!r.desktop.contains("NotShowIn"), "{}", r.desktop);
        // Nothing of Rexon's program: the widget starts with Rexon removed.
        for t in [&r.desktop, &r.script] {
            assert!(
                !t.contains("bin/rexon") && !t.contains("lib/rexon") && !t.contains("rexon --"),
                "{t}"
            );
        }
        if have {
            let f = d.join(format!("rexon-conky-{i}.desktop"));
            std::fs::write(&f, &r.desktop).unwrap();
            let out = std::process::Command::new("desktop-file-validate")
                .arg(&f)
                .output()
                .unwrap();
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            assert!(
                out.status.success() && text.trim().is_empty(),
                "{text}\n{}",
                r.desktop
            );
        }
        // The script itself is valid shell.
        let st = std::process::Command::new("sh")
            .arg("-n")
            .arg("-c")
            .arg(&r.script)
            .status()
            .unwrap();
        assert!(st.success(), "{}", r.script);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// The delay from the entry through a real `sh`: conky starts no earlier than after
/// N seconds, from the widget's folder.
#[test]
fn delay_really_waits() {
    use std::os::unix::fs::PermissionsExt;
    let d = tmp("delay");
    let bin = d.join("bin");
    let w = d.join("w x");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&w).unwrap();
    let log = d.join("log");
    std::fs::write(
        bin.join("conky"),
        format!("#!/bin/sh\npwd > '{}'\n", log.display()),
    )
    .unwrap();
    std::fs::set_permissions(bin.join("conky"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let conf = w.join("conky.conf").to_string_lossy().into_owned();
    let entry = rexon_core::ext_manager::conky_desktop_entry_with(
        "w",
        &conf,
        None,
        None,
        &opts(1, &[]),
        &d.join("helpers/rexon-conky-w.sh").to_string_lossy(),
    );
    let argv = installed_argv(&entry);
    let t = std::time::Instant::now();
    let st = std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .current_dir("/")
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .status()
        .unwrap();
    assert!(st.success());
    assert!(
        t.elapsed() >= std::time::Duration::from_millis(950),
        "{:?}",
        t.elapsed()
    );
    assert_eq!(
        std::fs::read_to_string(&log).unwrap().trim(),
        w.to_string_lossy()
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// The autostart entry through a real `sh`: in a Cinnamon Wayland session conky goes
/// through XWayland with the file where the window is below windows (if it exists); in KDE and without
/// the file — with the file from the entry.
#[test]
fn autostart_takes_xwayland_file() {
    use std::os::unix::fs::PermissionsExt;
    let d = tmp("xwfile");
    let bin = d.join("bin");
    let w = d.join("it's w");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&w).unwrap();
    std::fs::write(
        bin.join("conky"),
        "#!/bin/sh\n[ \"$1\" = -v ] && { echo 'conky 1.26.0 compiled'; exit 0; }\necho \"$2 $XDG_SESSION_TYPE\"\n",
    )
    .unwrap();
    std::fs::set_permissions(bin.join("conky"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let conf = w.join("conky.conf").to_string_lossy().into_owned();
    let xw = d
        .join("state/it's+x.rexon.conf")
        .to_string_lossy()
        .into_owned();
    let overlay = d.join("state/o.rexon.conf").to_string_lossy().into_owned();
    let script = d.join("helpers/it's w.sh").to_string_lossy().into_owned();
    let run = |launch: Option<&str>, desk: &str| {
        let entry = rexon_core::ext_manager::conky_desktop_entry_with(
            "w",
            &conf,
            launch,
            Some(&xw),
            &Options::default(),
            &script,
        );
        let argv = installed_argv(&entry);
        let out = std::process::Command::new(&argv[0])
            .args(&argv[1..])
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .env("XDG_CURRENT_DESKTOP", desk)
            .env("WAYLAND_DISPLAY", "wayland-0")
            .env("DISPLAY", ":0")
            .env("XDG_SESSION_TYPE", "wayland")
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    // No XWayland file yet — conky with the author's file.
    let before = run(None, "X-Cinnamon");
    std::fs::create_dir_all(d.join("state")).unwrap();
    std::fs::write(&xw, "-- x").unwrap();
    let got = [
        before,
        run(None, "X-Cinnamon"),
        run(Some(&overlay), "X-Cinnamon"),
        run(None, "KDE"),
    ];
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(
        got,
        [
            format!("{conf} x11"),
            format!("{xw} x11"),
            format!("{xw} x11"),
            format!("{conf} wayland")
        ]
    );
}

fn sway_env(home: &std::path::Path) -> SessionEnv {
    let h = home.to_string_lossy().into_owned();
    let mut vars = std::collections::BTreeMap::new();
    vars.insert("SWAYSOCK".to_string(), "/run/fake.sock".to_string());
    SessionEnv {
        config_home: format!("{h}/.config"),
        home: h,
        config_dirs: vec!["/etc/xdg".into()],
        sysconf: {
            // The system sway config: our own file is created only with its `include`.
            let etc = home.join("etc");
            std::fs::create_dir_all(etc.join("sway")).unwrap();
            std::fs::write(etc.join("sway/config"), "# system\n").unwrap();
            etc.to_string_lossy().into_owned()
        },
        data_home: String::new(),
        current_desktop: vec!["sway".into()],
        vars,
        installed: vec![Compositor::Sway],
    }
}

/// A sway session: the launch line is a managed block in `~/.config/sway/config`
/// (the file is created) running the record's own command; the record stays
/// plain (no `NotShowIn=`); removal restores everything as it was and takes
/// the launch script away.
#[test]
fn sway_gets_its_own_line() {
    let d = tmp("sway");
    let env = sway_env(&d);
    let conf = "/h/.config/conky/Jhalak/Jhalak.conf";
    let built = ca::build(&env, "Jhalak", "Jhalak", conf, None, None, &opts(3, &[]));
    assert!(built.refusal.is_none(), "{:?}", built.refusal);
    assert!(!built.desktop.contains("NotShowIn"), "{}", built.desktop);
    let script = ca::script_path(&env, "Jhalak");
    assert_eq!(built.script_path, script);
    assert!(built.script.contains("sleep 3 && "), "{}", built.script);
    let cfg = d.join(".config/sway/config");
    let text = std::fs::read_to_string(&cfg).unwrap();
    assert!(text.contains(&format!("sh {script} {conf}")), "{text}");
    assert!(text.contains("rexon:conky-Jhalak"), "{text}");
    assert_eq!(built.configs, [cfg.to_string_lossy().into_owned()]);

    // «Только в MATE» in a sway session — sway has no line.
    let b2 = ca::build(
        &env,
        "Jhalak",
        "Jhalak",
        conf,
        None,
        None,
        &opts(3, &["MATE"]),
    );
    assert!(!cfg.exists(), "заведённый файл снят вместе с блоком");
    assert!(!b2.desktop.contains("NotShowIn") && b2.desktop.contains("\nOnlyShowIn=MATE;\n"));
    // «Только в sway» — the line only in sway; the name is not registered, so `X-sway`.
    let here = Options {
        delay: 0,
        only_in: ca::current_names(&env),
    };
    let b3 = ca::build(&env, "Jhalak", "Jhalak", conf, None, None, &here);
    assert!(std::fs::read_to_string(&cfg)
        .unwrap()
        .contains("rexon:conky-Jhalak"));
    assert!(
        b3.desktop.contains("\nOnlyShowIn=X-sway;\n"),
        "{}",
        b3.desktop
    );
    assert_eq!(ca::options_of(&b3.desktop), here);
    std::fs::create_dir_all(std::path::Path::new(&script).parent().unwrap()).unwrap();
    std::fs::write(&script, &b3.script).unwrap();
    ca::remove(&env, "Jhalak");
    assert!(!cfg.exists());
    assert!(!std::path::Path::new(&script).exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// A widget path sway cannot hold (`$`) goes into the launch script, so the
/// sway line holds only the script path. A launch script path sway cannot hold
/// (a home folder with `$`) — an honest refusal with an explanation, not a
/// line that sway will expand its own way.
#[test]
fn unsafe_path_is_refused_in_compositor_session() {
    let d = tmp("refuse");
    let env = sway_env(&d);
    rexon_core::i18n::set_language(Some("en"));
    let built = ca::build(
        &env,
        "w",
        "w",
        "/h/$w/conky.conf",
        None,
        None,
        &Options::default(),
    );
    assert!(built.refusal.is_none(), "{:?}", built.refusal);
    assert!(
        built.script.contains("'/h/$w/conky.conf'"),
        "{}",
        built.script
    );
    let line = std::fs::read_to_string(d.join(".config/sway/config")).unwrap();
    assert!(
        !line.contains('$') && line.contains(&built.script_path),
        "{line}"
    );
    ca::remove(&env, "w");

    let odd = d.join("home $x");
    std::fs::create_dir_all(&odd).unwrap();
    let env = sway_env(&odd);
    let built = ca::build(
        &env,
        "w",
        "w",
        "/h/w/conky.conf",
        None,
        None,
        &Options::default(),
    );
    assert!(
        built.refusal.as_deref().is_some_and(|r| r.contains("Sway")),
        "{:?}",
        built.refusal
    );
    assert!(!odd.join(".config/sway/config").exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// The switch on real files: a new entry gets the default delay;
/// the settings change and survive rewriting an old-form entry.
#[test]
fn toggle_and_options_keep_each_other() {
    use rexon_core::animations::SystemIo;
    use rexon_core::de_apply::{self as da, Ctx};
    let d = tmp("toggle");
    let home = d.to_string_lossy().into_owned();
    std::fs::create_dir_all(d.join(".config/conky/W")).unwrap();
    std::fs::write(
        d.join(".config/conky/W/conky.conf"),
        "conky.config = {}\nconky.text = [[x]]\n",
    )
    .unwrap();
    std::env::set_var("XDG_STATE_HOME", d.join("state"));
    let ctx = Ctx {
        home: home.clone(),
        xdg_config_home: None,
        wayland: false,
        de: "mate".into(),
    };
    let path = da::conky_autostart_path(&ctx, "W");
    let (ok, msg) = da::set_conky_autostart(&SystemIo, &ctx, "W", true);
    assert!(ok, "{msg}");
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(ca::options_of(&text).delay, ca::DEFAULT_DELAY);

    let (ok, _) = da::set_conky_autostart_options(
        &SystemIo,
        &ctx,
        "W",
        &Options {
            delay: 42,
            only_in: vec!["MATE".into()],
        },
    );
    assert!(ok);
    // An old-form entry with delay keys is rewritten without losing them.
    let old = format!(
        "[Desktop Entry]\nType=Application\nExec=conky -c '{home}/.config/conky/W/conky.conf'\nOnlyShowIn=MATE;\n{}=42\n",
        ca::DELAY_KEY
    );
    std::fs::write(&path, old).unwrap();
    assert!(da::conky_autostart(&SystemIo, &ctx, "W"));
    let now = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        ca::options_of(&now),
        Options {
            delay: 42,
            only_in: vec!["MATE".into()]
        }
    );
    let script = d.join(".local/share/autostart-helpers/rexon-conky-W.sh");
    let script_text = std::fs::read_to_string(&script).unwrap();
    assert!(
        now.contains("X-KDE-autostart-after=panel") && script_text.contains("sleep 42 && "),
        "{now}\n{script_text}"
    );
    assert!(
        now.contains(&format!("\nExec=sh {} ", script.display())),
        "{now}"
    );
    // Turning it off removes the entry and its launch script.
    assert!(da::set_conky_autostart(&SystemIo, &ctx, "W", false).0);
    assert!(!std::path::Path::new(&path).exists());
    assert!(!script.exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// Stand: a real headless sway (its own HOME and XDG_RUNTIME_DIR) reads
/// a config with the Rexon line and launches "conky" (a fake script records
/// where it was called from and with what). The person's live session is not involved.
/// No sway — the check is skipped.
#[test]
fn headless_sway_starts_the_widget() {
    use std::os::unix::fs::PermissionsExt;
    if std::process::Command::new("sway")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("НЕ ПРОВЕРЕНО: sway не стоит");
        return;
    }
    let d = tmp("swaystand");
    let home = d.join("home");
    let run = d.join("run");
    let bin = d.join("bin");
    let w = home.join(".config/conky/W");
    for p in [&home, &run, &bin, &w] {
        std::fs::create_dir_all(p).unwrap();
    }
    std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o700)).unwrap();
    let log = d.join("started");
    std::fs::write(
        bin.join("conky"),
        format!(
            "#!/bin/sh\n{{ pwd; printf '%s\\n' \"$@\"; }} > '{}'\n",
            log.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(bin.join("conky"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let conf = w.join("conky.conf").to_string_lossy().into_owned();
    std::fs::write(&conf, "conky.text = [[x]]\n").unwrap();
    // Our own minimal config (without the system one: the stand needs no panel or
    // keys) — Rexon appends its block to it.
    std::fs::create_dir_all(home.join(".config/sway")).unwrap();
    std::fs::write(
        home.join(".config/sway/config"),
        "output * bg #000000 solid_color\n",
    )
    .unwrap();
    let env = sway_env(&home);
    let built = ca::build(&env, "W", "W", &conf, None, None, &opts(1, &[]));
    assert!(built.refusal.is_none(), "{:?}", built.refusal);
    std::fs::create_dir_all(std::path::Path::new(&built.script_path).parent().unwrap()).unwrap();
    std::fs::write(&built.script_path, &built.script).unwrap();

    let mut sway = std::process::Command::new("sway")
        .arg("-c")
        .arg(home.join(".config/sway/config"))
        .env_clear()
        .env("HOME", &home)
        .env("XDG_RUNTIME_DIR", &run)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("WLR_BACKENDS", "headless")
        .env("WLR_LIBINPUT_NO_DEVICES", "1")
        .env("WLR_RENDERER", "pixman")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("sway запускается");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while !log.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let _ = sway.kill();
    let _ = sway.wait();
    let got = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(
        got,
        format!("{}\n-c\n{conf}\n", w.display()),
        "sway запустил строку Rexon"
    );
}

/// Wehrwolfmann's decision of 23.10.2026: the line is written only to the config of
/// the CURRENT session's compositor. Turned on in KDE — the sway and Hyprland configs are
/// untouched; turned on in sway — Hyprland is untouched; turning off removes the line
/// from everywhere it remained from earlier enables.
#[test]
fn only_the_current_compositor_config_is_touched() {
    let d = tmp("current");
    let mut env = sway_env(&d);
    env.installed = vec![Compositor::Sway, Compositor::Hyprland];
    let sway_cfg = d.join(".config/sway/config");
    let hypr_cfg = d.join(".config/hypr/hyprland.conf");
    std::fs::create_dir_all(sway_cfg.parent().unwrap()).unwrap();
    std::fs::create_dir_all(hypr_cfg.parent().unwrap()).unwrap();
    std::fs::write(&sway_cfg, "# мой sway\n").unwrap();
    std::fs::write(&hypr_cfg, "# мой Hyprland\n").unwrap();
    let conf = "/h/.config/conky/W/conky.conf";
    let opts = Options {
        delay: 0,
        only_in: Vec::new(),
    };

    // KDE: XDG autostart works by itself — no config is touched.
    let mut kde = env.clone();
    kde.current_desktop = vec!["KDE".into()];
    kde.vars.clear();
    let b = ca::build(&kde, "W", "W", conf, None, None, &opts);
    assert!(b.configs.is_empty() && b.refusal.is_none());
    assert!(!b.desktop.contains("NotShowIn"), "{}", b.desktop);
    assert_eq!(std::fs::read_to_string(&sway_cfg).unwrap(), "# мой sway\n");
    assert_eq!(
        std::fs::read_to_string(&hypr_cfg).unwrap(),
        "# мой Hyprland\n"
    );

    // sway: the line only in sway; the record stays plain.
    let b = ca::build(&env, "W", "W", conf, None, None, &opts);
    assert_eq!(b.configs, [sway_cfg.to_string_lossy().into_owned()]);
    assert!(!b.desktop.contains("NotShowIn"), "{}", b.desktop);
    assert!(std::fs::read_to_string(&sway_cfg)
        .unwrap()
        .contains("rexon:conky-W"));
    assert_eq!(
        std::fs::read_to_string(&hypr_cfg).unwrap(),
        "# мой Hyprland\n"
    );

    // Back in KDE (rewriting the entry): the sway line stays, it runs the
    // same launch script (now with the new delay); Hyprland is still untouched.
    let b = ca::build(
        &kde,
        "W",
        "W",
        conf,
        None,
        None,
        &Options {
            delay: 7,
            only_in: Vec::new(),
        },
    );
    assert!(!b.desktop.contains("NotShowIn"), "{}", b.desktop);
    assert!(b.script.contains("sleep 7 && "));
    assert!(std::fs::read_to_string(&sway_cfg)
        .unwrap()
        .contains(&b.script_path));
    assert_eq!(
        std::fs::read_to_string(&hypr_cfg).unwrap(),
        "# мой Hyprland\n"
    );

    // A leftover of a previous enable in Hyprland; turning off removes it everywhere.
    let mut hypr = env.clone();
    hypr.current_desktop = vec!["Hyprland".into()];
    hypr.vars.clear();
    hypr.vars
        .insert("HYPRLAND_INSTANCE_SIGNATURE".into(), "x".into());
    let b = ca::build(&hypr, "W", "W", conf, None, None, &opts);
    assert!(std::fs::read_to_string(&hypr_cfg)
        .unwrap()
        .contains("rexon:conky-W"));
    assert!(!b.desktop.contains("NotShowIn"), "{}", b.desktop);
    // «Только в Hyprland» removes the sway line.
    let here = Options {
        delay: 0,
        only_in: ca::current_names(&hypr),
    };
    ca::build(&hypr, "W", "W", conf, None, None, &here);
    assert_eq!(std::fs::read_to_string(&sway_cfg).unwrap(), "# мой sway\n");
    assert!(std::fs::read_to_string(&hypr_cfg)
        .unwrap()
        .contains("rexon:conky-W"));
    ca::build(&env, "W", "W", conf, None, None, &opts);
    ca::remove(&kde, "W");
    assert_eq!(std::fs::read_to_string(&sway_cfg).unwrap(), "# мой sway\n");
    assert_eq!(
        std::fs::read_to_string(&hypr_cfg).unwrap(),
        "# мой Hyprland\n"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// A record of the inline kind (before 09.12.2026): `Exec=[env PATH=…] sh -c
/// "<script>" <args>` with every `$` written `\$`, hidden from compositors
/// with `NotShowIn=`.
fn old_record(
    name: &str,
    dir: &str,
    body: &str,
    args: &[&str],
    path: Option<&str>,
    extra: &str,
) -> String {
    use rexon_core::installer::desktop_exec_arg;
    let mut exec = String::new();
    if let Some(p) = path {
        exec.push_str(&format!("env {} ", desktop_exec_arg(&format!("PATH={p}"))));
    }
    exec.push_str(&format!("sh -c {}", desktop_exec_arg(body)));
    for a in args {
        exec.push(' ');
        exec.push_str(&desktop_exec_arg(a));
    }
    format!(
        "[Desktop Entry]\nType=Application\nName=Conky — {name}\nComment=Rexon Conky widget: {name}\n\
         Exec={exec}\nPath={dir}\n{extra}X-GNOME-Autostart-enabled=true\nX-KDE-autostart-after=panel\n\
         StartupNotify=false\nTerminal=false\n"
    )
}

/// Migration of all three old kinds (a plain widget, a widget through the
/// overlay, a theme with its own `start.sh`): the inline script moves into the
/// launch script word for word, the record runs it, `NotShowIn=` goes,
/// "only in sway" becomes `X-sway`, the existing sway line is rewritten to the
/// record's command (a path sway cannot hold, such as one with `'`, keeps its
/// old line and the refusal, as before). The migrated records start the widget the same way.
#[test]
fn old_records_are_migrated() {
    use std::os::unix::fs::PermissionsExt;
    let d = tmp("migrate");
    let env = sway_env(&d);
    let auto = d.join(".config/autostart");
    let bin = d.join("bin");
    let w = d.join("conky/My w");
    let theme = d.join("conky/Theme X");
    for p in [&auto, &bin, &w, &theme] {
        std::fs::create_dir_all(p).unwrap();
    }
    let log = d.join("log");
    std::fs::write(
        bin.join("conky"),
        format!(
            "#!/bin/sh\n[ \"$1\" = -v ] && exit 0\n{{ pwd; printf '%s\\n' \"$@\"; echo \"$REXON_CONKY_WIDGET\"; }} >> '{}'\n",
            log.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(bin.join("conky"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let conf = w.join("conky.conf").to_string_lossy().into_owned();
    let overlay = d.join("state/o.rexon.conf").to_string_lossy().into_owned();
    let start = theme.join("start.sh").to_string_lossy().into_owned();
    std::fs::write(
        &start,
        format!("exec conky -c '{}/t.conf'\n", theme.display()),
    )
    .unwrap();
    let xw = rexon_core::conky_overlay::xwayland_shell(false, None);
    let not_show = "NotShowIn=sway;Hyprland;niri;river;labwc;Wayfire;wayfire;\n";
    let plain = old_record(
        "My w",
        &w.to_string_lossy(),
        &format!(
            "sleep 1 && {xw}{}",
            rexon_core::de_apply::CONKY_AUTOSTART_SCRIPT
        ),
        &[&conf],
        None,
        &format!("{not_show}{}=1\n", ca::DELAY_KEY),
    );
    let via = old_record(
        "My w",
        &w.to_string_lossy(),
        &format!(
            "{xw}{}",
            rexon_core::de_apply::CONKY_OVERLAY_AUTOSTART_SCRIPT
        ),
        &[&overlay, &conf],
        None,
        "OnlyShowIn=sway;\n",
    );
    // The stand-ins folder first in `PATH` (here: the fake conky's folder, so the
    // real one is never started).
    let shims = bin.to_string_lossy().into_owned();
    let script = old_record(
        "Theme X",
        &theme.to_string_lossy(),
        &format!("{xw}{}", rexon_core::conky_theme::AUTOSTART_SCRIPT),
        &[&start, &theme.to_string_lossy(), "sh"],
        Some(&format!("{shims}:/usr/bin:/bin")),
        not_show,
    );
    let records = [("plain", plain), ("via", via), ("theme", script)];
    for (k, text) in &records {
        std::fs::write(auto.join(format!("rexon-conky-{k}.desktop")), text).unwrap();
    }
    // Someone else's record is not touched.
    std::fs::write(
        auto.join("conky.desktop"),
        "[Desktop Entry]\nExec=sh -c \"x \\\\$1\"\nNotShowIn=sway;\n",
    )
    .unwrap();
    // An existing sway line of the plain widget, the old inline kind.
    let cfg = d.join(".config/sway/config");
    std::fs::create_dir_all(cfg.parent().unwrap()).unwrap();
    std::fs::write(&cfg, "# mine\n").unwrap();
    rexon_core::compositor_autostart::sync_peer(
        &env,
        &ca::compositor_id("plain"),
        Some(&["sh".into(), "-c".into(), "exec conky".into()]),
        rexon_core::compositor_autostart::Scope::Current,
        None,
    );
    assert!(std::fs::read_to_string(&cfg)
        .unwrap()
        .contains("exec conky"));

    let mut changed = ca::migrate_records(&env);
    changed.sort();
    assert_eq!(changed.len(), 3, "{changed:?}");
    assert!(changed.iter().all(|p| ca::key_of_path(p).is_some()));
    assert!(
        ca::migrate_records(&env).is_empty(),
        "второй проход ничего не меняет"
    );
    let foreign = std::fs::read_to_string(auto.join("conky.desktop")).unwrap();
    assert!(foreign.contains("NotShowIn=sway;"));

    let read =
        |k: &str| std::fs::read_to_string(auto.join(format!("rexon-conky-{k}.desktop"))).unwrap();
    for (k, _) in &records {
        let now = read(k);
        let exec = now.lines().find_map(|l| l.strip_prefix("Exec=")).unwrap();
        assert!(!exec.contains("sh -c") && !exec.contains('$'), "{now}");
        assert!(!now.contains("NotShowIn"), "{now}");
        let argv = rexon_core::compositor_autostart::exec_argv(exec).unwrap();
        assert_eq!(
            argv[..2],
            ["sh".to_string(), ca::script_path(&env, k)],
            "{now}"
        );
        assert!(std::path::Path::new(&ca::script_path(&env, k)).exists());
    }
    assert_eq!(ca::options_of(&read("plain")), opts(1, &[]));
    assert!(
        read("via").contains("\nOnlyShowIn=X-sway;\n"),
        "{}",
        read("via")
    );
    assert_eq!(ca::options_of(&read("via")), opts(0, &["sway"]));
    let theme_script = std::fs::read_to_string(ca::script_path(&env, "theme")).unwrap();
    assert_eq!(
        ca::path_dirs_of(&theme_script).as_deref(),
        Some(format!("{shims}:/usr/bin:/bin").as_str())
    );
    // The sway line now runs the record's command.
    let sway = std::fs::read_to_string(&cfg).unwrap();
    assert!(
        sway.contains(&ca::script_path(&env, "plain")) && !sway.contains("exec conky"),
        "{sway}"
    );

    // Started the same way: folder, arguments, the theme's tag.
    for (k, _) in &records {
        let argv = rexon_core::compositor_autostart::desktop_argv(&read(k)).unwrap();
        let st = std::process::Command::new(&argv[0])
            .args(&argv[1..])
            .current_dir("/")
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .env_remove("WAYLAND_DISPLAY")
            .status()
            .unwrap();
        assert!(st.success(), "{k}");
    }
    let got = std::fs::read_to_string(&log).unwrap();
    let td = theme.to_string_lossy();
    assert_eq!(
        got,
        format!(
            "{wd}\n-c\n{conf}\n\n{wd}\n-c\n{overlay}\n\n{td}\n-c\n{td}/t.conf\n{td}\n",
            wd = w.display()
        )
    );
    if std::process::Command::new("desktop-file-validate")
        .arg("--help")
        .output()
        .is_ok()
    {
        for p in &changed {
            let out = std::process::Command::new("desktop-file-validate")
                .arg(p)
                .output()
                .unwrap();
            assert!(
                out.status.success() && out.stdout.is_empty(),
                "{}",
                String::from_utf8_lossy(&out.stdout)
            );
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Removing Rexon takes its own records and lines away; a Conky widget's
/// record, its launch script and its compositor line stay and keep working.
#[test]
fn conky_autostart_survives_rexon_removal() {
    let d = tmp("uninstall");
    let env = sway_env(&d);
    let conf = "/h/.config/conky/W/conky.conf";
    let built = ca::build(&env, "W", "W", conf, None, None, &opts(0, &[]));
    let record = d.join(".config/autostart/rexon-conky-W.desktop");
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(&record, &built.desktop).unwrap();
    std::fs::create_dir_all(std::path::Path::new(&built.script_path).parent().unwrap()).unwrap();
    std::fs::write(&built.script_path, &built.script).unwrap();
    let cfg = d.join(".config/sway/config");
    let before = std::fs::read_to_string(&cfg).unwrap();
    rexon_core::compositor_autostart::remove_rexon_autostart(&env);
    assert_eq!(std::fs::read_to_string(&record).unwrap(), built.desktop);
    assert_eq!(
        std::fs::read_to_string(&built.script_path).unwrap(),
        built.script
    );
    let after = std::fs::read_to_string(&cfg).unwrap();
    assert!(after.contains("rexon:conky-W"), "{before}\n---\n{after}");
    // What the line runs is still there.
    for word in after.split_whitespace().filter(|w| w.starts_with('/')) {
        let w = word.trim_matches('\'');
        if w.starts_with(&*d.to_string_lossy()) {
            assert!(std::path::Path::new(w).exists(), "{w} в\n{after}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Removing a widget extension deletes its record and launch script; the
/// next migration pass removes its compositor line too, and leaves the line
/// of a widget whose record is still there.
#[test]
fn orphan_compositor_lines_are_removed() {
    let d = tmp("orphan");
    let env = sway_env(&d);
    let mut built_all = Vec::new();
    for key in ["A", "B"] {
        let conf = format!("/h/.config/conky/{key}/conky.conf");
        let built = ca::build(&env, key, key, &conf, None, None, &opts(0, &[]));
        let record = d.join(format!(".config/autostart/rexon-conky-{key}.desktop"));
        std::fs::create_dir_all(record.parent().unwrap()).unwrap();
        std::fs::write(&record, &built.desktop).unwrap();
        built_all.push((record, built));
    }
    let cfg = d.join(".config/sway/config");
    let before = std::fs::read_to_string(&cfg).unwrap();
    assert!(
        before.contains("rexon:conky-A") && before.contains("rexon:conky-B"),
        "{before}"
    );
    std::fs::remove_file(&built_all[0].0).unwrap();
    let changed = ca::remove_orphan_lines(&env);
    let after = std::fs::read_to_string(&cfg).unwrap();
    assert!(!after.contains("rexon:conky-A"), "{after}");
    assert!(after.contains("rexon:conky-B"), "{after}");
    assert_eq!(changed.len(), 1, "{changed:?}");
    // A second pass changes nothing.
    assert!(ca::remove_orphan_lines(&env).is_empty());
    let _ = std::fs::remove_dir_all(&d);
}
