//! The Plymouth frame run (`plymouth_shot::Bench::shoot`) against a fake
//! daemon and client: the real namespace (`unshare`), the real invisible
//! screen (Xvfb), the real pseudo terminal — only `plymouthd` and `plymouth`
//! are small scripts. Checks the protocol (ready line, settle, stop by pid
//! and group) and the text screen path without Plymouth installed.
//!
//! Skipped, with a line saying why, where Xvfb, `unshare`, user namespaces or
//! `/run/plymouth` (the fake theme lies outside the system directory and is
//! linked there) are missing.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use rexon_core::plymouth_shot as ps;

fn script(path: &Path, body: &str) {
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

struct Fake {
    root: PathBuf,
    setup: ps::ShotSetup,
    theme: PathBuf,
}

/// A fake daemon writing the "text" module's screen to its `--tty`, a client
/// answering every command, and a text theme `fakesplash`.
fn fake(tag: &str, client_body: &str) -> Option<Fake> {
    let path = std::env::var("PATH").unwrap_or_default();
    let have = |c: &str| rexon_core::utils::which(c, Some(&path));
    let Some(unshare) = have("unshare") else {
        eprintln!("skipped: no unshare");
        return None;
    };
    if have("Xvfb").is_none() {
        eprintln!("skipped: no Xvfb");
        return None;
    }
    if !Path::new("/run/plymouth").is_dir() {
        eprintln!("skipped: no /run/plymouth to link the fake theme into");
        return None;
    }
    let userns = std::process::Command::new(&unshare)
        .args(["--map-root-user", "--net", "--mount", "--", "true"])
        .status()
        .is_ok_and(|s| s.success());
    if !userns {
        eprintln!("skipped: unprivileged user namespaces are disabled here");
        return None;
    }
    let root = std::env::temp_dir().join(format!("rexon-ply-fake-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let daemon = root.join("plymouthd");
    script(
        &daemon,
        r#"#!/bin/sh
for a in "$@"; do case "$a" in --tty=*) tty="${a#--tty=}" ;; esac; done
printf '\033[2J\033[0;0f\033[40m\033[2J\033[13;38f\033[37m\342\226\252 \033[33m\342\226\252 \033[33m\342\226\252 \033[39m' >"$tty"
sleep 60
"#,
    );
    let client = root.join("plymouth");
    script(&client, client_body);
    let theme = root.join("fakesplash");
    std::fs::create_dir_all(&theme).unwrap();
    std::fs::write(
        theme.join("fakesplash.plymouth"),
        "[Plymouth Theme]\nName=Fake\nModuleName=text\n",
    )
    .unwrap();
    Some(Fake {
        setup: ps::ShotSetup {
            daemon: daemon.to_string_lossy().into_owned(),
            client: client.to_string_lossy().into_owned(),
            unshare,
        },
        theme,
        root,
    })
}

fn daemons_left(root: &Path) -> Vec<String> {
    let needle = root.join("plymouthd").to_string_lossy().into_owned();
    std::fs::read_dir("/proc")
        .unwrap()
        .flatten()
        .filter_map(|e| {
            let cmd = std::fs::read(e.path().join("cmdline")).ok()?;
            let cmd = String::from_utf8_lossy(&cmd).replace('\0', " ");
            cmd.contains(&needle).then_some(cmd)
        })
        .collect()
}

#[test]
fn a_text_theme_frame_comes_from_the_pseudo_terminal() {
    let Some(f) = fake("text", "#!/bin/sh\nexit 0\n") else {
        return;
    };
    let bench = ps::Bench::start().expect("invisible screen");
    let png = f.root.join("frame.png");
    let started = std::time::Instant::now();
    let shot = bench
        .shoot(&f.setup, &f.theme.to_string_lossy(), &png.to_string_lossy())
        .expect("frame");
    assert!(started.elapsed() >= std::time::Duration::from_millis(ps::SETTLE_MS));
    let ps::Shot::Text(screen) = shot else {
        panic!("a text theme gives a text screen");
    };
    assert_eq!(screen.at(12, 37).ch, '\u{25aa}');
    assert_eq!(screen.at(12, 39).fg, Some(3));
    assert!(ps::text_picture(&screen).is_some());
    drop(bench);
    assert!(
        daemons_left(&f.root).is_empty(),
        "{:?}",
        daemons_left(&f.root)
    );
    let _ = std::fs::remove_dir_all(&f.root);
}

#[test]
fn a_splash_that_does_not_show_is_an_error_not_a_hang() {
    // The client refuses `show-splash`: the script stops at step 15.
    let client = "#!/bin/sh\n[ \"$1\" = show-splash ] && exit 1\nexit 0\n";
    let Some(f) = fake("fail", client) else {
        return;
    };
    let bench = ps::Bench::start().expect("invisible screen");
    let png = f.root.join("frame.png");
    let started = std::time::Instant::now();
    let err = bench
        .shoot(&f.setup, &f.theme.to_string_lossy(), &png.to_string_lossy())
        .expect_err("no frame");
    assert!(err.contains("did not start"), "{err}");
    assert!(started.elapsed() < std::time::Duration::from_secs(8));
    drop(bench);
    assert!(
        daemons_left(&f.root).is_empty(),
        "{:?}",
        daemons_left(&f.root)
    );
    let _ = std::fs::remove_dir_all(&f.root);
}

#[test]
fn no_daemon_outlives_a_run_whose_owner_died() {
    // Rexon stopped in the middle of a frame (the window closed, a robot stand
    // torn down): only `unshare` gets killed — its parent-death signal. The
    // daemon must go with it, not stay adopted by the session manager.
    let Some(f) = fake("orphan", "#!/bin/sh\nexit 0\n") else {
        return;
    };
    let pty = f.root.join("tty");
    std::fs::write(&pty, "").unwrap();
    let argv = f.setup.sandbox_command(
        "fakesplash",
        &f.theme.to_string_lossy(),
        true,
        &pty.to_string_lossy(),
        false,
    );
    let mut child = std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("unshare");
    let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    std::io::BufRead::read_line(&mut out, &mut line).unwrap();
    assert!(line.starts_with("ready "), "{line:?}");
    assert!(!daemons_left(&f.root).is_empty(), "the fake daemon runs");
    // SAFETY: a signal to the child this test started.
    unsafe {
        libc::kill(child.id() as i32, libc::SIGKILL);
    }
    let _ = child.wait();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while !daemons_left(&f.root).is_empty() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(
        daemons_left(&f.root).is_empty(),
        "{:?}",
        daemons_left(&f.root)
    );
    let _ = std::fs::remove_dir_all(&f.root);
}
