//! "Stop all" in the "Conky widgets" section: all conky processes on the
//! machine — our own, those found on disk, and those the person started
//! bypassing Rexon.
//!
//! Never use `killall conky` / `pkill conky`: only what Rexon has first found
//! in `/proc` and shown to the person as a list is stopped, by process ID. A
//! process counts as conky only if both the program name in its command line
//! and the kernel process name (`/proc/<pid>/comm`) are `conky`: a script with
//! "conky" in its arguments (`sh start.sh conky`) or another program with that
//! word in its path is not affected. Before `kill` every PID is checked once
//! more: while the question was on screen the process may have exited and its
//! PID may have gone to another program.

use crate::animations::LookIo;
use crate::de_apply::Ctx;
use crate::i18n::{fill, ntr, tr, trc, trf};

/// A running conky process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConkyProc {
    pub pid: String,
    /// The settings file from the command line; `None` means conky without `-c`
    /// (then it reads `~/.config/conky/conky.conf` or `~/.conkyrc`).
    pub conf: Option<String>,
    /// The theme folder, if conky was brought up by the theme's launch script
    /// (the [`crate::conky_theme::MARKER_ENV`] tag in the environment).
    pub widget: Option<String>,
}

// ════════════════════════════════════════════════════════════════════════════
//  Whose process: the session check
// ════════════════════════════════════════════════════════════════════════════
//
// `/proc` shows every process of the machine. A Rexon window in another
// session of the same person — a second login, a nested or test display with
// its own HOME (the accessibility robot's stand) — must not list, count or
// stop the widgets of the desktop it is not on. A process is ours only when
// it runs in the window's session: the same HOME and the same display (X11
// `DISPLAY` or `WAYLAND_DISPLAY`). An environment that cannot be read (a
// process of another user, a process that has just exited) is not ours.

/// What tells one session from another in a process environment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Session {
    /// `HOME` without a trailing slash; empty means not set.
    pub home: String,
    /// `DISPLAY` without the screen number (`:0.0` is `:0`).
    pub display: Option<String>,
    /// `WAYLAND_DISPLAY` as a full socket path (a bare name is under
    /// `XDG_RUNTIME_DIR`).
    pub wayland: Option<String>,
}

impl Session {
    /// The session of an environment in the `/proc/<pid>/environ` form.
    pub fn of_environ(environ: &[u8]) -> Self {
        let mut home = String::new();
        let mut display = None;
        let mut wayland = None;
        let mut runtime = None;
        for entry in environ.split(|b| *b == 0) {
            let Some(eq) = entry.iter().position(|b| *b == b'=') else {
                continue;
            };
            let value = String::from_utf8_lossy(&entry[eq + 1..]).trim().to_string();
            if value.is_empty() {
                continue;
            }
            match &entry[..eq] {
                b"HOME" => home = value,
                b"DISPLAY" => display = Some(value),
                b"WAYLAND_DISPLAY" => wayland = Some(value),
                b"XDG_RUNTIME_DIR" => runtime = Some(value),
                _ => {}
            }
        }
        let home = match home.trim_end_matches('/') {
            "" if !home.is_empty() => "/".to_string(),
            h => h.to_string(),
        };
        Session {
            home,
            display: display.map(|d| display_without_screen(&d)),
            wayland: wayland.map(|w| match runtime.as_deref() {
                Some(rt) if !w.starts_with('/') => format!("{}/{w}", rt.trim_end_matches('/')),
                _ => w,
            }),
        }
    }
}

/// `host:display.screen` → `host:display`: one X server, any screen.
fn display_without_screen(d: &str) -> String {
    if let Some(colon) = d.rfind(':') {
        if let Some((head, screen)) = d[colon..].rsplit_once('.') {
            if !screen.is_empty() && screen.bytes().all(|b| b.is_ascii_digit()) {
                return format!("{}{head}", &d[..colon]);
            }
        }
    }
    d.to_string()
}

/// Whether a process of session `other` belongs to the window of session
/// `own`: the same HOME and the same X11 or Wayland display. Without any
/// display (a check run from a terminal with no desktop) only processes
/// without a display too are its.
pub fn same_session(own: &Session, other: &Session) -> bool {
    if own.home.is_empty() || own.home != other.home {
        return false;
    }
    if own.display.is_none() && own.wayland.is_none() {
        return other.display.is_none() && other.wayland.is_none();
    }
    let x11 = own.display.is_some() && own.display == other.display;
    let wayland = own.wayland.is_some() && own.wayland == other.wayland;
    x11 || wayland
}

/// The session of this process (the window); `None` means it cannot be told,
/// and then no process is ours.
pub fn own_session(io: &dyn LookIo) -> Option<Session> {
    io.own_environ().map(|e| Session::of_environ(&e))
}

/// Whether process `pid` runs in session `own`. An unreadable environment
/// means it does not.
pub fn in_session(io: &dyn LookIo, own: Option<&Session>, pid: &str) -> bool {
    let Some(own) = own else {
        return false;
    };
    io.read_bytes(&format!("/proc/{pid}/environ"))
        .is_some_and(|e| same_session(own, &Session::of_environ(&e)))
}

/// Whether this is conky: the program `conky` in the command line, and `conky`
/// as the kernel's process name.
fn is_conky(cmdline: &str, comm: Option<&str>) -> bool {
    let prog = cmdline.split('\0').next().unwrap_or("");
    prog.rsplit('/').next() == Some("conky") && comm.map(str::trim) == Some("conky")
}

fn proc_of(io: &dyn LookIo, own: Option<&Session>, pid: &str) -> Option<ConkyProc> {
    let cmd = io.read(&format!("/proc/{pid}/cmdline"))?;
    let comm = io.read(&format!("/proc/{pid}/comm"));
    if !is_conky(&cmd, comm.as_deref()) {
        return None;
    }
    // A conky of another session (another display or HOME) is not a widget of
    // this desktop: not listed, not counted, never stopped from here.
    if !in_session(io, own, pid) {
        return None;
    }
    // A copy of a widget on the invisible snapshot screen (`conky_preview`) is
    // not a widget on the desktop: it is not included in "On the desktop now",
    // "Stop all" or "is it running".
    if crate::de_apply::conky_launch_of_cmdline(&cmd)
        .is_some_and(|l| crate::conky_preview::is_preview_launch(&l))
    {
        return None;
    }
    Some(ConkyProc {
        pid: pid.to_string(),
        conf: conf_of_proc(io, pid, &cmd),
        widget: crate::conky_theme::marker_of_pid(io, pid),
    })
}

/// The settings file of conky process `pid` with command line `cmdline`, as
/// an absolute path. A theme's launch script often runs `conky -c ./cpu.rc`
/// from the theme folder (jon-diagnostics): the path is relative to the
/// PROCESS's folder, `/proc/<pid>/cwd`, not to Rexon's, and read as it was
/// the map of widgets found no file and said "no widgets" while five windows
/// ran (LMDE 7, 08.12.2026). An unreadable folder leaves the path as it is.
pub fn conf_of_proc(io: &dyn LookIo, pid: &str, cmdline: &str) -> Option<String> {
    let conf = crate::de_apply::conky_conf_of_cmdline(cmdline)?;
    if conf.starts_with('/') || conf.starts_with('~') {
        return Some(conf);
    }
    let Some(cwd) = io.read_link(&format!("/proc/{pid}/cwd")) else {
        return Some(conf);
    };
    Some(join_normalized(&cwd, &conf))
}

/// `base/rel` without `.` and with `..` taken back, as text (the file may
/// be gone by now).
fn join_normalized(base: &str, rel: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in base.split('/').chain(rel.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    format!("/{}", parts.join("/"))
}

/// All conky processes of this session right now ([`same_session`]), in
/// ascending PID order.
pub fn all(io: &dyn LookIo) -> Vec<ConkyProc> {
    let own = own_session(io);
    let mut pids: Vec<u64> = io
        .list_dir("/proc")
        .iter()
        .filter_map(|p| p.parse().ok())
        .collect();
    pids.sort_unstable();
    pids.into_iter()
        .filter_map(|p| proc_of(io, own.as_ref(), &p.to_string()))
        .collect()
}

/// How to name a process to the person: the Rexon widget name, the name of a
/// found widget marked "not from Rexon", the settings file name, or "conky
/// without a settings file".
pub fn label(ctx: &Ctx, extra: &[String], p: &ConkyProc) -> String {
    // A window of a theme brought up by a script is named after the theme (all its windows are one line).
    if let Some(dir) = p.widget.as_deref() {
        return crate::conky_scan::widget_title(&crate::conky_theme::widget_of_dir(
            ctx, extra, dir,
        ));
    }
    let Some(conf) = p.conf.as_deref() else {
        return tr("conky with its default settings file");
    };
    if let Some(id) = crate::de_apply::conky_widget_of_conf(&crate::animations::SystemIo, ctx, conf)
    {
        return crate::conky_scan::widget_title(&id);
    }
    let owner =
        crate::conky_scan::owner_of_conf(ctx, extra, conf).unwrap_or_else(|| conf.to_string());
    let name = owner.rsplit('/').next().unwrap_or(&owner).to_string();
    // TRANSLATORS: %1 is a Conky widget name.
    trf("%1 (not from Rexon)", &[&name])
}

/// The question before "Stop all": `(title, text)` with a list of what will be
/// stopped. `None` means there is nothing to stop.
pub fn stop_all_question(
    ctx: &Ctx,
    extra: &[String],
    procs: &[ConkyProc],
) -> Option<(String, String)> {
    if procs.is_empty() {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    for p in procs {
        let l = label(ctx, extra, p);
        if !names.contains(&l) {
            names.push(l);
        }
    }
    let list = names
        .iter()
        .map(|n| format!("• {n}"))
        .collect::<Vec<_>>()
        .join("\n");
    Some((
        tr("Stop all Conky widgets?"),
        trf(
            // TRANSLATORS: %1 is a bulleted list of widget names, one per line.
            "Every running Conky widget will be stopped, including the ones not started from Rexon:\n\n%1",
            &[&list],
        ),
    ))
}

/// Stops the processes `pids` — only those that are still conky now (a PID may
/// have moved to another program while the person was reading the question).
/// Returns `(succeeded, message)`.
pub fn stop_all(io: &dyn LookIo, pids: &[String]) -> (bool, String) {
    let own = own_session(io);
    let alive: Vec<String> = pids
        .iter()
        .filter(|p| proc_of(io, own.as_ref(), p).is_some())
        .cloned()
        .collect();
    if alive.is_empty() {
        return (true, tr("⏹️ No Conky widgets are running"));
    }
    // A theme brought up by a script is stopped as a whole: with its loops and its group.
    let (ok, out) = crate::conky_theme::kill_and_wait(
        io,
        &crate::conky_theme::with_companions(io, alive.clone()),
    );
    if !ok {
        return (
            false,
            trf(
                "Couldn't stop the Conky widgets: %1",
                &[&out.trim().to_string()],
            ),
        );
    }
    // The windows of one theme with a script are one widget.
    let mut units: Vec<String> = Vec::new();
    for p in &alive {
        let u = crate::conky_theme::marker_of_pid(io, p).unwrap_or_else(|| p.clone());
        if !units.contains(&u) {
            units.push(u);
        }
    }
    (
        true,
        ntr(
            "⏹️ Stopped %n Conky widget",
            "⏹️ Stopped %n Conky widgets",
            units.len() as u64,
        ),
    )
}

// ════════════════════════════════════════════════════════════════════════════
//  Starting and stopping widget parts
// ════════════════════════════════════════════════════════════════════════════

/// The settings files of all running conky instances; for conky without `-c`,
/// the file it reads by itself ([`crate::conky_scan::default_conf`]).
pub fn running_confs(io: &dyn LookIo, ctx: &Ctx) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in all(io) {
        let conf = p
            .conf
            .unwrap_or_else(|| crate::conky_scan::default_conf(io, ctx));
        if !out.contains(&conf) {
            out.push(conf);
        }
    }
    out
}

/// Running widgets, one file per widget: like [`running_confs`], but all
/// windows of a theme with a launch script are listed under one file, the
/// theme's main file ([`crate::conky_theme::unit_conf`]). For sets: a theme in
/// a set is one line, and the set brings it up once.
pub fn running_widget_confs(io: &dyn LookIo, ctx: &Ctx) -> Vec<String> {
    let extra = crate::conky_scan::extra_dirs_for(ctx);
    let mut out: Vec<String> = Vec::new();
    for p in all(io) {
        let conf = p
            .conf
            .unwrap_or_else(|| crate::conky_scan::default_conf(io, ctx));
        let unit = crate::conky_theme::unit_conf(io, ctx, &extra, &conf, p.widget.as_deref());
        if !out.contains(&unit) {
            out.push(unit);
        }
    }
    out
}

/// The conky PIDs of widgets `units` (files, as in [`running_widget_confs`]):
/// for a theme with a script, all of its windows.
pub fn pids_of_units(io: &dyn LookIo, ctx: &Ctx, units: &[String]) -> Vec<String> {
    let extra = crate::conky_scan::extra_dirs_for(ctx);
    all(io)
        .into_iter()
        .filter(|p| {
            let conf = p
                .conf
                .clone()
                .unwrap_or_else(|| crate::conky_scan::default_conf(io, ctx));
            units.contains(&conf)
                || units.contains(&crate::conky_theme::unit_conf(
                    io,
                    ctx,
                    &extra,
                    &conf,
                    p.widget.as_deref(),
                ))
        })
        .map(|p| p.pid)
        .collect()
}

/// The PIDs of conky processes whose settings file passes `belongs`.
pub fn pids_where(io: &dyn LookIo, ctx: &Ctx, belongs: &dyn Fn(&str) -> bool) -> Vec<String> {
    all(io)
        .into_iter()
        .filter(|p| {
            let conf = p
                .conf
                .clone()
                .unwrap_or_else(|| crate::conky_scan::default_conf(io, ctx));
            belongs(&conf)
        })
        .map(|p| p.pid)
        .collect()
}

/// Stops the processes `pids` of widget `title`. Returns `(succeeded, message)`.
pub fn stop_pids(io: &dyn LookIo, title: &str, pids: Vec<String>) -> (bool, String) {
    if !pids.is_empty() {
        // For a theme with a launch script: all of its processes and its group.
        let (ok, out) =
            crate::conky_theme::kill_and_wait(io, &crate::conky_theme::with_companions(io, pids));
        if !ok {
            return (
                false,
                trf("Couldn't stop “%1”: %2", &[&title, &out.trim().to_string()]),
            );
        }
    }
    (true, trf("⏹️ Stopped: %1", &[&title]))
}

/// Starts conky with the file `conf` (a part of widget `title`): from the
/// file's folder, with errors going to the log ([`crate::conky_log`]). The
/// truth is a process in the system after a second; if there is none, the
/// cause from the log in conky's own words.
pub fn start_conf(io: &dyn LookIo, ctx: &Ctx, title: &str, conf: &str) -> (bool, String) {
    // A theme with a launch script (`start.sh`) is brought up only by it — as a
    // whole, with all its windows and background pollers (`conky_theme`).
    if let Some(name) = crate::conky_theme::script_widget_of_conf(io, ctx, conf) {
        return crate::conky_theme::start_widget_script(io, ctx, &name);
    }
    if !io.have("conky") {
        return (false, crate::de_apply::conky_missing_refusal());
    }
    let log = crate::conky_log::live_log_path(ctx, conf);
    let started = start_with(io, ctx, "conky", title, conf, &log);
    // The first start also takes a snapshot of the widget for the tile (in the background, X11).
    if started.0 {
        crate::conky_preview::capture_later(ctx, conf, &log);
    }
    started
}

/// [`start_conf`] with a given program and log (checks substitute their own
/// program for conky).
///
/// In a Wayland session conky goes through XWayland where its Wayland output
/// is not suitable ([`crate::conky_overlay::via_xwayland`]). If the Wayland
/// output failed at once and XWayland is available, there is a second start
/// through it: a widget on the desktop is better than an honest error.
pub fn start_with(
    io: &dyn LookIo,
    ctx: &Ctx,
    program: &str,
    title: &str,
    conf: &str,
    log: &str,
) -> (bool, String) {
    // The theme names its screen (`theme.json`, `monitor`) and the person has not
    // chosen a screen yet, so it becomes the initial choice.
    crate::conky_theme::seed_monitor(io, ctx, conf);
    // The person changed the widget settings: conky runs with the Rexon overlay,
    // while the working directory stays the folder of the author's file.
    let paths = crate::conky_overlay::live_paths(ctx, conf);
    let launch = crate::conky_overlay::launch_conf(io, ctx, &paths, conf);
    // Through XWayland we use our own file: an X11 window "below all windows"
    // instead of the author's override-redirect, otherwise Muffin/Mutter put the
    // widget above windows ([`crate::conky_overlay::xwayland_path`]).
    let argv_for = |xwayland: bool| {
        let file = if xwayland {
            let env = crate::conky_overlay::Env {
                version: crate::conky_overlay::conky_version(io),
                de: ctx.de.clone(),
            };
            crate::conky_overlay::write_xwayland(io, &paths, conf, &env)
                .unwrap_or_else(|| launch.clone())
        } else {
            launch.clone()
        };
        crate::de_apply::conky_start_command(&file).0
    };
    let dir = crate::de_apply::conky_work_dir(conf).to_string();
    let needs_x11 = ctx.wayland && crate::conky_overlay::widget_needs_x11(conf);
    let mut xwayland = crate::conky_overlay::live_via_xwayland(io, ctx, needs_x11);
    let mut result = start_once(
        io,
        ctx,
        program,
        title,
        conf,
        log,
        &argv_for(xwayland),
        &dir,
        xwayland,
    );
    if result.is_err() && !xwayland && ctx.wayland && crate::conky_overlay::live_display() {
        crate::log_warn!(
            "conky",
            "«{title}»: вывод Wayland не поднялся, второй запуск через XWayland"
        );
        xwayland = true;
        result = start_once(
            io,
            ctx,
            program,
            title,
            conf,
            log,
            &argv_for(true),
            &dir,
            true,
        );
    }
    if let Err(why) = result {
        return (false, why);
    }
    let mut msg = trf("▶️ Started: %1", &[&title]);
    // Through XWayland the widget stays on the desktop as in an X11 session, so
    // the caveat about the Wayland window does not apply to it.
    if !xwayland {
        // The conky version is needed for the caveat only in a Wayland session.
        let version = if ctx.wayland {
            crate::conky_overlay::conky_version(io)
        } else {
            None
        };
        if let Some(note) = crate::de_apply::conky_wayland_note_for(&ctx.de, ctx.wayland, version) {
            msg.push_str(" — ");
            msg.push_str(&note);
        }
    }
    (true, msg)
}

/// How long conky must live after start to count as started: the Wayland
/// output of 1.25.2 crashes after a second and a half (Jhalak, 15.11.2026),
/// and the old check "the process exists after a second" said "Started".
const SURVIVE_MS: u64 = 3000;

/// A single start: `Ok` means a conky process with this file appeared and
/// lived until [`SURVIVE_MS`]; `Err` is a message with the cause from the log.
#[allow(clippy::too_many_arguments)]
fn start_once(
    io: &dyn LookIo,
    ctx: &Ctx,
    program: &str,
    title: &str,
    conf: &str,
    log: &str,
    argv: &[String],
    dir: &str,
    xwayland: bool,
) -> Result<(), String> {
    // Output goes to a file, not a pipe: conky with `-d` goes into the background
    // and keeps the inherited output, so with a pipe the button would wait for it
    // to end.
    let stderr = match crate::conky_log::open_for_start(log) {
        Some(f) => std::process::Stdio::from(f),
        None => std::process::Stdio::null(),
    };
    let mut cmd = std::process::Command::new(program);
    cmd.args(&argv[1..])
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(stderr);
    if xwayland {
        crate::conky_overlay::apply_xwayland(&mut cmd);
    }
    // Programs of another desktop and a script that stops every conky:
    // Rexon's stand-ins come first in `PATH` (`conky_foreign`).
    if let Some(path) = crate::de_apply::conky_widget_of_conf(io, ctx, conf)
        .and_then(|id| crate::conky_foreign::launch_path(io, ctx, &id))
    {
        cmd.env("PATH", path);
    }
    if let Err(e) = cmd.status() {
        return Err(trf("Couldn't start “%1”: %2", &[&title, &e.to_string()]));
    }
    let step = std::time::Duration::from_millis(100);
    let alive = || running_confs(io, ctx).iter().any(|c| c == conf);
    let mut seen = false;
    for i in 0..SURVIVE_MS / 100 {
        std::thread::sleep(step);
        let now = alive();
        // Appeared and disappeared: crashed at startup; did not appear within a
        // second: did not start.
        if seen && !now {
            seen = false;
            break;
        }
        seen |= now;
        if !seen && i >= 9 {
            break;
        }
    }
    if seen {
        return Ok(());
    }
    let text = std::fs::read(log)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let why = match crate::conky_log::failure_reason(&text) {
        Some(reason) => trf("conky closed right after starting: %1", &[&reason]),
        None => tr("conky closed right after starting — the widget's settings file may be broken"),
    };
    Err(trf("Couldn't start “%1”: %2", &[&title, &why]))
}

// ════════════════════════════════════════════════════════════════════════════
//  For the page: widget parts, the log, section labels
// ════════════════════════════════════════════════════════════════════════════

/// A widget part for the sub-list in the card.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Part {
    pub conf: String,
    /// The file path relative to the widget directory (`variants/small.conf`).
    pub label: String,
    /// The part's name for the person ([`part_titles`]): what it shows
    /// ("Time and system"), otherwise by its file (`Shelyak Dark Original` for
    /// `Shelyak-Dark-Original.conf`, "Part 1 (conkyrc1)").
    pub title: String,
    pub running: bool,
}

/// A part's name for the person: the file name without the folder and the
/// settings extension, with `-`/`_` as spaces. Files with no extension
/// (`conkyrc`) and names that would be empty keep the file name. A name that
/// says nothing but a number (`conkyrc1` … `conkyrc4` in Future Blue Conky)
/// becomes "Part 1 (conkyrc1)"; `conkyexaile` loses the `conky` in front and
/// is "exaile".
pub fn part_title(label: &str) -> String {
    let file = label.rsplit('/').next().unwrap_or(label);
    let stem = ["conf", "conkyrc", "rc", "lua", "cfg"]
        .iter()
        .find_map(|e| file.strip_suffix(&format!(".{e}")))
        .unwrap_or(file);
    let stem = if stem.is_empty() {
        file.trim_start_matches('.')
    } else {
        stem
    };
    let lower = stem.to_lowercase();
    let generic = ["conkyrc", "conky", "config", "conf", "rc", "part", "widget"]
        .iter()
        .find_map(|g| lower.strip_prefix(g));
    if let Some(rest) = generic {
        let number = rest.trim_start_matches(['-', '_', ' ', '.']);
        if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) {
            // TRANSLATORS: %1 is the number of a widget part, %2 its file name.
            return trf("Part %1 (%2)", &[&number, &file]);
        }
    }
    let stem = match lower.strip_prefix("conky") {
        Some(rest)
            if !lower.starts_with("conkyrc")
                && rest.chars().next().is_some_and(|c| c.is_alphabetic()) =>
        {
            &stem["conky".len()..]
        }
        _ => stem,
    };
    let words: Vec<&str> = stem
        .split(['-', '_', '.'])
        .filter(|w| !w.is_empty())
        .collect();
    if words.is_empty() {
        return file.to_string();
    }
    words.join(" ")
}

/// The main file of widget `name` given the running files `running`: the
/// first of its files that conky runs now, otherwise the main file on disk
/// ([`crate::conky_theme::main_conf`]: for a theme with a script, the file the
/// script starts). A theme folder may hold several files (ShelyakDark_Modified:
/// `ShelyakDark_Modified.conf` and `Shelyak-Dark-Original.conf`); when one of
/// them runs, the card's settings, map and autostart are about that one, not
/// about the first file by name (the owner's check of 29.11.2026).
fn primary_conf(io: &dyn LookIo, ctx: &Ctx, name: &str, running: &[String]) -> Option<String> {
    let on_disk = crate::conky_theme::main_conf(io, ctx, name);
    crate::conky_scan::widget_confs(io, ctx, name, on_disk.clone())
        .into_iter()
        .find(|c| running.contains(c))
        .or(on_disk)
}

/// The file the card of widget `name` works with: the running one if any of
/// its files runs, otherwise the main file ([`primary_conf`]).
pub fn card_conf(io: &dyn LookIo, ctx: &Ctx, name: &str) -> Option<String> {
    primary_conf(io, ctx, name, &running_confs(io, ctx))
}

/// The name of file `conf` of widget `name` for the person: the widget's name,
/// and for a widget of several files also the part
/// (“ShelyakDark_Modified — Shelyak Dark Original”), so that two windows of one
/// theme on the screen map and in its warnings can be told apart.
pub fn conf_title(io: &dyn LookIo, ctx: &Ctx, name: &str, conf: &str) -> String {
    let title = crate::conky_scan::widget_display_title(io, ctx, name);
    let confs = crate::conky_scan::widget_confs(io, ctx, name, primary_conf(io, ctx, name, &[]));
    if confs.len() < 2 || !confs.iter().any(|c| c == conf) {
        return title;
    }
    let base = crate::conky_scan::widget_path(ctx, name);
    let titles = part_titles(io, ctx, &base, &confs);
    let part = confs
        .iter()
        .position(|c| c == conf)
        .and_then(|i| titles.get(i).cloned())
        .unwrap_or_default();
    format!("{title} — {part}")
}

/// The file label of `conf` inside the widget folder `base`
/// (`config/conkyrc1`); a file outside it — by its own name.
fn conf_label(base: &str, conf: &str) -> String {
    conf.strip_prefix(&format!("{base}/"))
        .map(str::to_string)
        .unwrap_or_else(|| crate::conky_scan::widget_title(conf))
}

/// Whether a file name says nothing of its own: `conky.conf`, `conkyrc`.
fn generic_name(title: &str) -> bool {
    ["conkyrc", "conky", "config", "conf", "rc"].contains(&title.to_lowercase().as_str())
}

/// The names of the parts `confs` of the widget in `base`, in the same order.
/// A part is named by what it shows ([`crate::conky_topics`]: "Time and
/// system", "Player Exaile"); one with nothing recognizable — by its file
/// ([`part_title`]); a file whose name says nothing (`conky.conf`) — by its
/// folder (`Skyrim-Conky/conky.conf` is "Skyrim Conky"), or "Part N (file)".
/// Two parts that would read the same (two variants of one widget) get their
/// file name added: "System overview (Skyrim Conky)".
pub fn part_titles(io: &dyn LookIo, ctx: &Ctx, base: &str, confs: &[String]) -> Vec<String> {
    let by_file: Vec<String> = confs
        .iter()
        .enumerate()
        .map(|(i, conf)| {
            let label = conf_label(base, conf);
            let title = part_title(&label);
            if !generic_name(&title) {
                return title;
            }
            let folder = label
                .rsplit_once('/')
                .map(|(dir, _)| part_title(dir.rsplit('/').next().unwrap_or(dir)));
            match folder {
                Some(f) if !generic_name(&f) => f,
                _ => {
                    let file = label.rsplit('/').next().unwrap_or(&label);
                    trf("Part %1 (%2)", &[&(i + 1), &file])
                }
            }
        })
        .collect();
    let by_meaning: Vec<Option<String>> = confs
        .iter()
        .map(|conf| crate::conky_topics::part_label(io, conf, base, &ctx.home))
        .collect();
    // Two files of one name in different folders (`com_fundo/conkyrc-i3wm`,
    // `sem_fundo/conkyrc-i3wm`) are told apart by their path.
    let by_file: Vec<String> = by_file
        .iter()
        .zip(confs)
        .map(|(t, conf)| {
            if by_file.iter().filter(|x| *x == t).count() > 1 {
                conf_label(base, conf)
            } else {
                t.clone()
            }
        })
        .collect();
    by_meaning
        .iter()
        .zip(&by_file)
        .map(|(meaning, file)| match meaning {
            Some(m) if by_meaning.iter().filter(|x| x.as_ref() == Some(m)).count() > 1 => {
                // TRANSLATORS: a Conky widget part named by what it shows (%1)
                // and, to tell it from a twin, by its file (%2):
                // "System overview (Skyrim Conky)".
                fill(&trc("conky part label", "%1 (%2)"), &[m, file])
            }
            Some(m) => m.clone(),
            None => file.clone(),
        })
        .collect()
}

/// The parts of widget `name` (the tile name): the main one first — the
/// running one, if any ([`primary_conf`]).
pub fn parts(io: &dyn LookIo, ctx: &Ctx, name: &str) -> Vec<Part> {
    let base = crate::conky_scan::widget_path(ctx, name);
    let running = running_confs(io, ctx);
    let primary = primary_conf(io, ctx, name, &running);
    let confs = crate::conky_scan::widget_confs(io, ctx, name, primary);
    let titles = part_titles(io, ctx, &base, &confs);
    confs
        .into_iter()
        .zip(titles)
        .map(|(conf, title)| Part {
            title,
            label: conf_label(&base, &conf),
            running: running.contains(&conf),
            conf,
        })
        .collect()
}

/// The part button: if running, stop its processes; if not, start it. A
/// foreign file (not a part of this widget) is refused without any action.
pub fn press_part(io: &dyn LookIo, ctx: &Ctx, name: &str, conf: &str) -> (bool, String) {
    let Some(part) = parts(io, ctx, name).into_iter().find(|p| p.conf == conf) else {
        return (false, tr("This file isn't part of the widget."));
    };
    let title = format!("{} — {}", crate::conky_scan::widget_title(name), part.title);
    if part.running {
        stop_pids(io, &title, pids_where(io, ctx, &|c| c == conf))
    } else if let Some(why) = crate::conky_safety::start_refusal(io, ctx, name) {
        // A part of a widget is the same widget: it does not start without permission.
        (false, why)
    } else {
        start_conf(io, ctx, &title, conf)
    }
}

/// The last lines of the widget log for the card; empty means Rexon has not
/// started it yet.
pub fn log_tail(io: &dyn LookIo, ctx: &Ctx, name: &str) -> String {
    let confs: Vec<String> = parts(io, ctx, name).into_iter().map(|p| p.conf).collect();
    crate::conky_log::widget_log(ctx, &confs)
        .map(|(_, text)| text)
        .unwrap_or_default()
}

/// The folder of widget `name` for "Open folder": the theme directory, or for
/// a single-file widget (`~/.conkyrc`, a found standalone file) the folder
/// where that file lives. `None` means the widget is no longer on disk.
pub fn widget_folder(io: &dyn LookIo, ctx: &Ctx, name: &str) -> Option<String> {
    let path = crate::conky_scan::widget_path(ctx, name);
    if !io.list_dir(&path).is_empty() {
        return Some(path);
    }
    io.read(&path)?;
    let parent = path
        .rsplit_once('/')
        .map(|(dir, _)| dir)
        .filter(|d| !d.is_empty())?;
    Some(parent.to_string())
}

/// The settings file `conf` for "Open settings file", only if it is one of the
/// parts of widget `name`: the page cannot ask to open an arbitrary path.
pub fn part_file(io: &dyn LookIo, ctx: &Ctx, name: &str, conf: &str) -> Option<String> {
    parts(io, ctx, name)
        .into_iter()
        .map(|p| p.conf)
        .find(|c| c == conf)
}

/// Labels of the "Conky widgets" section for the page.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SectionTexts {
    pub running_chip: String,
    pub running_chip_tooltip: String,
    pub stop_all: String,
    pub stop_all_tooltip: String,
    pub parts_title: String,
    pub part_start: String,
    pub part_stop: String,
    /// The mark of a running part next to its name.
    pub part_running: String,
    /// The label of the choice which part "Widget settings" are for.
    pub settings_part: String,
    pub log_title: String,
    pub ribbon_title: String,
    pub ribbon_open_tooltip: String,
    pub ribbon_stop_tooltip: String,
    pub open_folder: String,
    pub open_folder_tooltip: String,
    pub open_file: String,
    pub open_file_tooltip: String,
    /// The button for a theme made in Conky Studio (`conky_theme::studio_editable`).
    pub edit_in_studio: String,
    pub edit_in_studio_tooltip: String,
}

pub fn section_texts() -> SectionTexts {
    SectionTexts {
        running_chip: tr("▶️ Running"),
        running_chip_tooltip: tr("Show only the widgets that are running now"),
        stop_all: tr("⏹️ Stop all"),
        stop_all_tooltip: tr("Stop every running Conky widget, including the ones not started from Rexon"),
        parts_title: tr("Parts of the widget"),
        // The same words as on the tile button (`appearance_page::card_local_button_for`).
        part_start: tr("▶️ Start"),
        part_stop: tr("⏹️ Stop"),
        part_running: tr("● running"),
        settings_part: tr("Settings below are for the part:"),
        log_title: tr("What Conky reported at the last start"),
        ribbon_title: tr("On the desktop now"),
        ribbon_open_tooltip: tr("Open the widget's card: settings, parts, log"),
        ribbon_stop_tooltip: tr("Remove from the desktop (the widget stays installed)"),
        open_folder: tr("📂 Open folder"),
        open_folder_tooltip: tr("Open the widget's folder in the file manager"),
        open_file: tr("📝 Open settings file"),
        open_file_tooltip: tr(
            "Open the widget's settings file in your text editor. Restart the widget to see your changes."
        ),
        edit_in_studio: tr("✏️ Edit in Conky Studio"),
        edit_in_studio_tooltip: tr(
            // TRANSLATORS: arrows ← → point the way they should in your language: in right-to-left languages swap them.
            "Open this theme's project in Conky Studio, a visual editor for Conky widgets; restart the widget to see your changes. Conky Studio older than 1.1.3 opens empty: open the project there with Project → Open Project…"
        ),
    }
}

// ════════════════════════════════════════════════════════════════════════════
//  The "On the desktop now" strip
// ════════════════════════════════════════════════════════════════════════════

/// A running widget in the strip above the grid, like gadgets on the Windows
/// desktop: you see at once what is there, a click opens the card, the cross
/// removes it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct RibbonItem {
    /// The tile id in the section (`local:conky:<name or path>`).
    pub item_id: String,
    pub title: String,
    /// The picture: the widget's own or a Rexon snapshot; empty means the 📊 sign.
    pub picture: String,
    /// The running settings files of this widget.
    pub confs: Vec<String>,
}

/// Running widgets, one per widget (parts together), in start order. A conky
/// process without a settings file is a widget too (the file conky reads by
/// itself).
pub fn ribbon(io: &dyn LookIo, ctx: &Ctx, extra: &[String]) -> Vec<RibbonItem> {
    let mut out: Vec<RibbonItem> = Vec::new();
    for p in all(io) {
        let conf = p
            .conf
            .unwrap_or_else(|| crate::conky_scan::default_conf(io, ctx));
        // The windows of a theme with a script belong to its tile, even if a window
        // file lies outside its folder (a copy for a particular screen).
        let name = match p.widget.as_deref() {
            Some(dir) => crate::conky_theme::widget_of_dir(ctx, extra, dir),
            None => crate::conky_sets::widget_name_of(ctx, extra, &conf),
        };
        let id = format!("local:conky:{name}");
        if let Some(it) = out.iter_mut().find(|i| i.item_id == id) {
            if !it.confs.contains(&conf) {
                it.confs.push(conf);
            }
            continue;
        }
        out.push(RibbonItem {
            item_id: id,
            title: crate::conky_scan::widget_title(&name),
            picture: String::new(),
            confs: vec![conf],
        });
    }
    for it in &mut out {
        let name = it.item_id.trim_start_matches("local:conky:").to_string();
        let path = crate::conky_scan::widget_path(ctx, &name);
        let mut confs = it.confs.clone();
        for c in crate::conky_scan::widget_confs(io, ctx, &name, None) {
            if !confs.contains(&c) {
                confs.push(c);
            }
        }
        it.picture = crate::conky_scan::widget_picture(io, &path, &confs)
            .or_else(|| crate::conky_preview::cached(ctx, &confs))
            .unwrap_or_default();
    }
    out
}

/// The strip's cross: stops exactly these settings files (by PID; others are
/// not affected).
pub fn stop_confs(io: &dyn LookIo, ctx: &Ctx, title: &str, confs: &[String]) -> (bool, String) {
    stop_pids(
        io,
        title,
        pids_where(io, ctx, &|c| confs.iter().any(|x| x == c)),
    )
}

/// The environment of the window and of its processes in the checks of the
/// conky modules: one session (HOME `/h`, display `:0`).
#[cfg(test)]
pub(crate) const TEST_ENVIRON: &str = "HOME=/h\0DISPLAY=:0\0LANG=C\0";

#[cfg(test)]
mod tests {
    use super::*;

    /// A part is called by its name, not by its file (the owner's check of
    /// 28.11.2026: "Shelyak-Dark-Original.conf" and "ShelyakDark_Modified.conf").
    #[test]
    fn parts_have_names_for_the_person() {
        assert_eq!(
            part_title("Shelyak-Dark-Original.conf"),
            "Shelyak Dark Original"
        );
        assert_eq!(
            part_title("ShelyakDark_Modified.conf"),
            "ShelyakDark Modified"
        );
        assert_eq!(part_title("variants/small.conf"), "small");
        assert_eq!(part_title("conkyrc"), "conkyrc");
        assert_eq!(part_title(".conkyrc"), "conkyrc");
        assert_eq!(part_title("---.conf"), "---.conf");
        // Future Blue Conky (updated): `config/conkyrc1` … `conkyrc4`, `conkyexaile`.
        crate::i18n::set_language(Some("en"));
        assert_eq!(part_title("config/conkyrc1"), "Part 1 (conkyrc1)");
        assert_eq!(part_title("config/conkyrc4"), "Part 4 (conkyrc4)");
        assert_eq!(part_title("conky_2.conf"), "Part 2 (conky_2.conf)");
        assert_eq!(part_title("config/conkyexaile"), "exaile");
        assert_eq!(part_title("conky.conf"), "conky");
        assert_eq!(part_title("conky_weather.conf"), "conky weather");
        assert_eq!(part_title("rings2.conf"), "rings2");
    }
    use std::cell::RefCell;
    use std::collections::HashMap;

    struct FakeProc {
        files: HashMap<String, String>,
        ran: RefCell<Vec<Vec<String>>>,
    }

    impl LookIo for FakeProc {
        fn run(&self, argv: &[String]) -> (bool, String) {
            self.ran.borrow_mut().push(argv.to_vec());
            (true, String::new())
        }
        fn have(&self, _: &str) -> bool {
            true
        }
        fn read(&self, path: &str) -> Option<String> {
            self.files.get(path).cloned()
        }
        fn own_environ(&self) -> Option<Vec<u8>> {
            Some(TEST_ENVIRON.as_bytes().to_vec())
        }
        fn read_link(&self, path: &str) -> Option<String> {
            self.files.get(&format!("link:{path}")).cloned()
        }
        fn write(&self, _: &str, _: &str) -> bool {
            false
        }
        fn list_dir(&self, path: &str) -> Vec<String> {
            if path != "/proc" {
                return Vec::new();
            }
            let mut v: Vec<String> = self
                .files
                .keys()
                .filter_map(|k| {
                    k.strip_prefix("/proc/")?
                        .split_once('/')
                        .map(|(p, _)| p.to_string())
                })
                .collect();
            v.push("self".into());
            v.sort();
            v.dedup();
            v
        }
    }

    /// A launch script's `conky -c ./cpu.rc` is the file in the PROCESS's
    /// folder (jon-diagnostics, LMDE 7, 08.12.2026): the widgets map, the
    /// running state and "Stop all" see an absolute path.
    #[test]
    fn a_relative_config_is_read_from_the_process_folder() {
        let mut f = HashMap::new();
        proc(&mut f, 300, &["conky", "-c", "./cpu.rc"], "conky");
        proc(&mut f, 301, &["conky", "-c", "../jon/net.rc"], "conky");
        proc(&mut f, 302, &["conky", "-c", "drive.rc"], "conky");
        f.insert("link:/proc/300/cwd".into(), "/h/.conky/jon".into());
        f.insert("link:/proc/301/cwd".into(), "/h/.conky/jon/".into());
        let io = FakeProc {
            files: f,
            ran: RefCell::new(Vec::new()),
        };
        let confs: Vec<Option<String>> = all(&io).into_iter().map(|p| p.conf).collect();
        assert_eq!(
            confs,
            vec![
                Some("/h/.conky/jon/cpu.rc".to_string()),
                Some("/h/.conky/jon/net.rc".to_string()),
                // The folder cannot be read: the path stays as written.
                Some("drive.rc".to_string()),
            ]
        );
        assert_eq!(
            crate::de_apply::conky_processes(&io)
                .into_iter()
                .map(|(_, c)| c)
                .collect::<Vec<_>>(),
            vec!["/h/.conky/jon/cpu.rc", "/h/.conky/jon/net.rc", "drive.rc"]
        );
    }

    fn proc(files: &mut HashMap<String, String>, pid: u32, cmd: &[&str], comm: &str) {
        files.insert(format!("/proc/{pid}/cmdline"), cmd.join("\0") + "\0");
        files.insert(format!("/proc/{pid}/comm"), format!("{comm}\n"));
        files.insert(format!("/proc/{pid}/environ"), TEST_ENVIRON.into());
    }

    /// A part with nothing recognizable keeps a name by its file: its own
    /// name, the folder for `conky.conf`, otherwise "Part N (file)"; a part
    /// that shows something is named by that.
    #[test]
    fn part_titles_fall_back_to_the_file() {
        let mut files = HashMap::new();
        let w = "/h/.config/conky/W";
        for (f, text) in [
            ("conkyrc", "TEXT\nHello\n"),
            (
                "Shelyak-Dark-Original.conf",
                "conky.config = {}\nconky.text = [[Hi]]",
            ),
            ("dark/conky.conf", "conky.config = {}\nconky.text = [[Hi]]"),
            (
                "clock.conf",
                "conky.config = {}\nconky.text = [[${time %H:%M}]]",
            ),
        ] {
            files.insert(format!("{w}/{f}"), text.to_string());
        }
        let io = FakeProc {
            files,
            ran: RefCell::new(Vec::new()),
        };
        let confs: Vec<String> = [
            "conkyrc",
            "Shelyak-Dark-Original.conf",
            "dark/conky.conf",
            "clock.conf",
        ]
        .iter()
        .map(|f| format!("{w}/{f}"))
        .collect();
        assert_eq!(
            part_titles(&io, &ctx(), w, &confs),
            vec!["Part 1 (conkyrc)", "Shelyak Dark Original", "dark", "Time",]
        );
    }

    fn ctx() -> Ctx {
        Ctx {
            home: "/h".into(),
            xdg_config_home: None,
            wayland: false,
            de: String::new(),
        }
    }

    fn fixture() -> FakeProc {
        let mut f = HashMap::new();
        proc(
            &mut f,
            120,
            &["conky", "-d", "-c", "/h/.config/conky/Jhalak/Jhalak.conf"],
            "conky",
        );
        proc(
            &mut f,
            99,
            &["/usr/bin/conky", "-c", "/h/.conky/Gotham/Gotham"],
            "conky",
        );
        proc(&mut f, 300, &["conky"], "conky");
        // A Jhalak copy on the invisible snapshot screen is not a widget on the desktop.
        proc(
            &mut f,
            130,
            &["conky", "-c", "/run/user/1000/rexon/conky-preview/h+s.config+sconky+sJhalak+sJhalak.conf.preview.conf"],
            "conky",
        );
        // Not conky: a launch script with "conky" in its arguments, a file editor.
        proc(&mut f, 400, &["sh", "start.sh", "conky"], "sh");
        proc(
            &mut f,
            401,
            &["/usr/bin/vim", "/h/.config/conky/x/conky.conf"],
            "vim",
        );
        // The program name is spoofed, and the kernel knows it as something else.
        proc(&mut f, 402, &["conky"], "python3");
        FakeProc {
            files: f,
            ran: RefCell::new(Vec::new()),
        }
    }

    #[test]
    fn only_real_conky_processes_are_listed() {
        let io = fixture();
        let got = all(&io);
        let pids: Vec<&str> = got.iter().map(|p| p.pid.as_str()).collect();
        assert_eq!(pids, ["99", "120", "300"]);
        assert_eq!(got[2].conf, None);
    }

    #[test]
    fn question_lists_own_and_foreign_widgets() {
        crate::i18n::set_language(Some("en"));
        let io = fixture();
        let (_, text) = stop_all_question(&ctx(), &[], &all(&io)).unwrap();
        assert!(text.contains("• Gotham (not from Rexon)"), "{text}");
        assert!(text.contains("• Jhalak\n"), "{text}");
        assert!(
            text.contains("• conky with its default settings file"),
            "{text}"
        );
        assert!(stop_all_question(&ctx(), &[], &[]).is_none());
    }

    /// conky crashed at once: the message names the cause from its output.
    #[test]
    fn failed_start_tells_the_reason_from_log() {
        use std::os::unix::fs::PermissionsExt;
        crate::i18n::set_language(Some("en"));
        let dir = std::env::temp_dir().join(format!("rexon-conky-start-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("w")).unwrap();
        let fake = dir.join("conky");
        std::fs::write(
            &fake,
            "#!/bin/sh\necho \"[2026-10-19 00:21:46.200] [error] [src/lua/llua.cc:339] lua script './x.lua' not found\" >&2\npwd >&2\nexit 1\n",
        )
        .unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let conf = dir.join("w/conky.conf").to_string_lossy().into_owned();
        std::fs::write(&conf, "conky.text = [[x]]").unwrap();
        let log = dir.join("log/w.log").to_string_lossy().into_owned();
        let io = FakeProc {
            files: HashMap::new(),
            ran: RefCell::new(Vec::new()),
        };
        let (ok, msg) = start_with(&io, &ctx(), &fake.to_string_lossy(), "w", &conf, &log);
        assert!(!ok);
        assert!(msg.contains("lua script './x.lua' not found"), "{msg}");
        // Started from the widget folder, output goes to the log.
        let text = std::fs::read_to_string(&log).unwrap();
        assert!(
            text.contains(&dir.join("w").to_string_lossy().into_owned()),
            "{text}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The session rule itself: the same HOME and the same display; screens of
    /// one X server and a bare Wayland name are the same; anything else, or
    /// an unreadable environment, is another session.
    #[test]
    fn session_needs_same_home_and_display() {
        let s = |e: &str| Session::of_environ(e.replace(';', "\0").as_bytes());
        let own =
            s("HOME=/home/a;DISPLAY=:0;XDG_RUNTIME_DIR=/run/user/1000;WAYLAND_DISPLAY=wayland-0");
        assert_eq!(own.wayland.as_deref(), Some("/run/user/1000/wayland-0"));
        // The live desktop: the same session in other spellings.
        assert!(same_session(&own, &s("HOME=/home/a/;DISPLAY=:0.0")));
        assert!(same_session(
            &own,
            &s("HOME=/home/a;WAYLAND_DISPLAY=/run/user/1000/wayland-0")
        ));
        // A test stand: own HOME and own X server.
        assert!(!same_session(&own, &s("HOME=/tmp/stand/home;DISPLAY=:99")));
        // The same HOME on another display, another HOME on the same display.
        assert!(!same_session(&own, &s("HOME=/home/a;DISPLAY=:1")));
        assert!(!same_session(&own, &s("HOME=/tmp/stand/home;DISPLAY=:0")));
        assert!(!same_session(&own, &s("DISPLAY=:0")));
        assert!(!same_session(&own, &s("")));
        // A Wayland window and an X11-only process of another compositor.
        let wl = s("HOME=/home/a;WAYLAND_DISPLAY=wayland-1;XDG_RUNTIME_DIR=/run/user/1000");
        assert!(!same_session(&wl, &s("HOME=/home/a;DISPLAY=:0")));
        assert_eq!(display_without_screen("host:10.2"), "host:10");
        assert_eq!(display_without_screen(":1"), ":1");
        // No display at all: only processes without one either.
        let tty = s("HOME=/home/a");
        assert!(same_session(&tty, &s("HOME=/home/a")));
        assert!(!same_session(&tty, &s("HOME=/home/a;DISPLAY=:0")));
        // A window with no HOME owns nothing.
        assert!(!same_session(&s("DISPLAY=:0"), &s("DISPLAY=:0")));
    }

    /// The stand case (29.11.2026): conky of the live desktop (another HOME and
    /// display) and a conky whose environment cannot be read are not listed,
    /// not in the strip and not stopped by "Stop all" — every path that
    /// enumerates conky drops them.
    #[test]
    fn other_session_conky_is_never_ours() {
        let mut io = fixture();
        let live = "HOME=/home/owner\0DISPLAY=:0\0";
        proc(
            &mut io.files,
            500,
            &["conky", "-c", "/h/.config/conky/Live/live.conf"],
            "conky",
        );
        io.files.insert("/proc/500/environ".into(), live.into());
        proc(
            &mut io.files,
            501,
            &["conky", "-c", "/h/.config/conky/Hidden/x.conf"],
            "conky",
        );
        io.files.remove("/proc/501/environ");
        let pids: Vec<String> = all(&io).into_iter().map(|p| p.pid).collect();
        assert_eq!(pids, ["99", "120", "300"]);
        let strip: Vec<String> = ribbon(&io, &ctx(), &[])
            .into_iter()
            .map(|r| r.item_id)
            .collect();
        assert!(
            !strip
                .iter()
                .any(|i| i.contains("Live") || i.contains("Hidden")),
            "{strip:?}"
        );
        assert!(!running_confs(&io, &ctx())
            .iter()
            .any(|c| c.contains("Live")));
        assert!(pids_where(&io, &ctx(), &|_| true)
            .iter()
            .all(|p| p != "500" && p != "501"));
        assert!(!crate::de_apply::conky_processes(&io)
            .iter()
            .any(|(p, _)| p == "500" || p == "501"));
        assert!(!crate::de_apply::conky_running_ids(&io, &ctx()).contains(&"Live".to_string()));
        assert!(
            crate::conky_overlay::processes_of(&io, "/h/.config/conky/Live/live.conf").is_empty()
        );
        // "Stop all" with a stale list that has the foreign PIDs: they are not killed.
        let (ok, _) = stop_all(&io, &["500".into(), "501".into(), "120".into()]);
        assert!(ok);
        let ran = io.ran.borrow();
        assert_eq!(ran.len(), 1);
        assert!(!ran[0].iter().any(|a| a == "500" || a == "501"), "{ran:?}");
        // The window's own environment cannot be read: nothing is ours.
        struct Blind(FakeProc);
        impl LookIo for Blind {
            fn run(&self, a: &[String]) -> (bool, String) {
                self.0.run(a)
            }
            fn have(&self, t: &str) -> bool {
                self.0.have(t)
            }
            fn read(&self, p: &str) -> Option<String> {
                self.0.read(p)
            }
            fn own_environ(&self) -> Option<Vec<u8>> {
                None
            }
            fn write(&self, p: &str, t: &str) -> bool {
                self.0.write(p, t)
            }
            fn list_dir(&self, p: &str) -> Vec<String> {
                self.0.list_dir(p)
            }
        }
        assert!(all(&Blind(fixture())).is_empty());
    }

    #[test]
    fn running_confs_cover_default_config() {
        let io = fixture();
        let confs = running_confs(&io, &ctx());
        assert!(confs.contains(&"/h/.conkyrc".to_string()), "{confs:?}");
        assert!(confs.contains(&"/h/.conky/Gotham/Gotham".to_string()));
        let pids = pids_where(&io, &ctx(), &|c| c.starts_with("/h/.conky/"));
        assert_eq!(pids, ["99"]);
    }

    /// Only the shown processes that are still conky are stopped by PID: PID 401
    /// went to an editor while the question was on screen, so it is left alone.
    #[test]
    fn stop_all_kills_by_pid_and_rechecks() {
        let io = fixture();
        let (ok, _) = stop_all(
            &io,
            &["99".into(), "120".into(), "401".into(), "777".into()],
        );
        assert!(ok);
        assert_eq!(
            *io.ran.borrow(),
            vec![vec![
                "kill".to_string(),
                "--".into(),
                "99".into(),
                "120".into()
            ]]
        );
        let io2 = fixture();
        assert!(stop_all(&io2, &["401".into()]).0);
        assert!(
            io2.ran.borrow().is_empty(),
            "некого гасить — kill не зовётся"
        );
    }

    /// Directories and files for "Open folder" without /proc.
    struct DirIo(HashMap<String, String>);

    impl LookIo for DirIo {
        fn run(&self, _: &[String]) -> (bool, String) {
            (false, String::new())
        }
        fn have(&self, _: &str) -> bool {
            false
        }
        fn read(&self, path: &str) -> Option<String> {
            self.0.get(path).cloned()
        }
        fn write(&self, _: &str, _: &str) -> bool {
            false
        }
        fn list_dir(&self, path: &str) -> Vec<String> {
            let pre = format!("{path}/");
            let mut v: Vec<String> = self
                .0
                .keys()
                .filter_map(|k| k.strip_prefix(&pre)?.split('/').next().map(str::to_string))
                .collect();
            v.sort();
            v.dedup();
            v
        }
    }

    /// "Open folder": for a theme, its directory; for a single-file widget, the
    /// file's folder; for a vanished widget, nothing. "Open file": only a widget part.
    #[test]
    fn folder_and_file_to_open() {
        let mut f = HashMap::new();
        f.insert(
            "/h/.config/conky/Jhalak/Jhalak.conf".to_string(),
            "conky.text = [[x]]".to_string(),
        );
        f.insert("/h/.conkyrc".to_string(), "conky.text = [[y]]".to_string());
        let io = DirIo(f);
        assert_eq!(
            widget_folder(&io, &ctx(), "Jhalak").as_deref(),
            Some("/h/.config/conky/Jhalak")
        );
        assert_eq!(
            widget_folder(&io, &ctx(), "/h/.conkyrc").as_deref(),
            Some("/h")
        );
        assert_eq!(widget_folder(&io, &ctx(), "Gone"), None);
        assert_eq!(widget_folder(&io, &ctx(), "/h/.conky/Gone"), None);
        assert_eq!(
            part_file(&io, &ctx(), "Jhalak", "/h/.config/conky/Jhalak/Jhalak.conf").as_deref(),
            Some("/h/.config/conky/Jhalak/Jhalak.conf")
        );
        assert_eq!(part_file(&io, &ctx(), "Jhalak", "/etc/passwd"), None);
        assert_eq!(
            part_file(&io, &ctx(), "/h/.conkyrc", "/h/.conkyrc").as_deref(),
            Some("/h/.conkyrc")
        );
    }

    /// The strip: one item per widget, in start order; the cross stops only the
    /// processes of its own widget.
    #[test]
    fn ribbon_lists_running_widgets_and_stops_only_theirs() {
        let f = fixture();
        let r = ribbon(&f, &ctx(), &[]);
        let ids: Vec<&str> = r.iter().map(|i| i.item_id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "local:conky:/h/.conky/Gotham",
                "local:conky:Jhalak",
                "local:conky:/h/.conkyrc"
            ]
        );
        assert_eq!(r[1].title, "Jhalak");
        assert_eq!(r[1].confs, ["/h/.config/conky/Jhalak/Jhalak.conf"]);
        let (ok, _) = stop_confs(&f, &ctx(), "Jhalak", &r[1].confs);
        assert!(ok);
        assert_eq!(
            *f.ran.borrow(),
            [vec![
                "kill".to_string(),
                "--".to_string(),
                "120".to_string()
            ]]
        );
    }

    /// A file tree: a directory lists the first names under it.
    struct FakeFs(HashMap<String, String>);

    impl LookIo for FakeFs {
        fn run(&self, _: &[String]) -> (bool, String) {
            (false, String::new())
        }
        fn have(&self, _: &str) -> bool {
            true
        }
        fn read(&self, path: &str) -> Option<String> {
            self.0.get(path).cloned()
        }
        fn own_environ(&self) -> Option<Vec<u8>> {
            Some(TEST_ENVIRON.as_bytes().to_vec())
        }
        fn write(&self, _: &str, _: &str) -> bool {
            false
        }
        fn list_dir(&self, path: &str) -> Vec<String> {
            let prefix = format!("{}/", path.trim_end_matches('/'));
            let mut v: Vec<String> = self
                .0
                .keys()
                .filter_map(|k| k.strip_prefix(&prefix)?.split('/').next().map(String::from))
                .collect();
            v.sort();
            v.dedup();
            v
        }
    }

    const SHELYAK: &str = "/h/.config/conky/ShelyakDark_Modified";
    const MODIFIED: &str = "/h/.config/conky/ShelyakDark_Modified/ShelyakDark_Modified.conf";
    const ORIGINAL: &str = "/h/.config/conky/ShelyakDark_Modified/Shelyak-Dark-Original.conf";

    /// The ShelyakDark_Modified theme (OCS 2347645): two settings files in one
    /// folder, both made for a bigger screen; `running` are the files conky runs.
    fn shelyak(running: &[&str]) -> FakeFs {
        let far = "conky.config = {\n  alignment = 'top_left',\n  gap_x = 5000,\n  gap_y = 10,\n  \
                   minimum_width = 300,\n  minimum_height = 200,\n}\nconky.text = [[x]]\n";
        let mut f = HashMap::new();
        f.insert(MODIFIED.to_string(), far.to_string());
        f.insert(ORIGINAL.to_string(), far.to_string());
        f.insert(format!("{SHELYAK}/fonts/x.ttf"), String::new());
        f.insert(
            "/h/.config/conky/Jhalak/Jhalak.conf".to_string(),
            far.to_string(),
        );
        for (i, conf) in running.iter().enumerate() {
            proc(&mut f, 200 + i as u32, &["conky", "-c", conf], "conky");
        }
        FakeFs(f)
    }

    fn screen() -> Vec<crate::conky_layout::Area> {
        vec![crate::conky_layout::Area {
            head: Some(0),
            name: "A".into(),
            rect: crate::conky_layout::Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1080,
            },
            primary: true,
        }]
    }

    fn map(io: &FakeFs, focus: &str) -> crate::conky_layout::MapView {
        let ctx = ctx();
        let (running, focus) =
            crate::conky_layout::map_entries(io, &ctx, "ShelyakDark_Modified", focus);
        crate::conky_layout::map_view(io, &ctx, screen(), 1.0, &running, focus, &|_, _| None)
    }

    /// The owner's check of 29.11.2026: `ShelyakDark_Modified.conf` runs, and the
    /// card opened `Shelyak-Dark-Original.conf`, the first file by name; the map
    /// showed two widgets under one name with two identical warnings.
    #[test]
    fn the_card_of_a_running_theme_is_about_the_running_file() {
        crate::i18n::set_language(Some("en"));
        let io = shelyak(&[MODIFIED]);
        let c = ctx();
        assert_eq!(
            card_conf(&io, &c, "ShelyakDark_Modified").as_deref(),
            Some(MODIFIED)
        );
        let ps = parts(&io, &c, "ShelyakDark_Modified");
        assert_eq!(
            ps.iter().map(|p| p.conf.as_str()).collect::<Vec<_>>(),
            [MODIFIED, ORIGINAL]
        );
        assert!(ps[0].running && !ps[1].running);
        // The card's map: one window, the running one, named with its part.
        let v = map(&io, &card_conf(&io, &c, "ShelyakDark_Modified").unwrap());
        assert_eq!(v.widgets.len(), 1, "{:?}", v.widgets);
        let w = &v.widgets[0];
        assert_eq!(w.conf, MODIFIED);
        assert!(w.running && w.focus);
        assert_eq!(w.title, "ShelyakDark_Modified — ShelyakDark Modified");
        assert!(
            w.fit.as_ref().is_some_and(|n| n
                .text
                .contains("“ShelyakDark_Modified — ShelyakDark Modified”")),
            "{:?}",
            w.fit
        );
        // Autostart enabled now starts the file on the desktop; an existing entry keeps its file.
        assert_eq!(
            crate::de_apply::conky_autostart_conf(&io, &c, "ShelyakDark_Modified", None).as_deref(),
            Some(MODIFIED)
        );
        let entry =
            crate::ext_manager::conky_desktop_entry("ShelyakDark_Modified", ORIGINAL, "/s/x.sh")
                .desktop;
        assert_eq!(
            crate::de_apply::conky_autostart_conf(&io, &c, "ShelyakDark_Modified", Some(&entry))
                .as_deref(),
            Some(ORIGINAL)
        );
    }

    /// Nothing runs: the card is about the main file on disk, as before.
    #[test]
    fn the_card_of_a_stopped_theme_keeps_the_main_file() {
        let io = shelyak(&[]);
        let c = ctx();
        let main = crate::de_apply::conky_conf(&io, &c, "ShelyakDark_Modified");
        assert_eq!(main.as_deref(), Some(ORIGINAL));
        assert_eq!(card_conf(&io, &c, "ShelyakDark_Modified"), main);
        assert_eq!(parts(&io, &c, "ShelyakDark_Modified")[0].conf, ORIGINAL);
        assert_eq!(
            crate::de_apply::conky_autostart_conf(&io, &c, "ShelyakDark_Modified", None),
            main
        );
        // Another widget runs: it does not change this card.
        let mut io = shelyak(&[]);
        proc(
            &mut io.0,
            300,
            &["conky", "-c", "/h/.config/conky/Jhalak/Jhalak.conf"],
            "conky",
        );
        assert_eq!(card_conf(&io, &c, "ShelyakDark_Modified"), main);
    }

    /// The theme's own `start.sh` (as in ShelyakDark_Modified) starts
    /// `ShelyakDark_Modified.conf`: that is the main file even when nothing runs,
    /// and the theme's windows are listed under it.
    #[test]
    fn the_main_file_of_a_script_theme_is_the_one_it_starts() {
        let mut io = shelyak(&[]);
        io.0.insert(
            format!("{SHELYAK}/start.sh"),
            "#!/bin/bash\n# conky -c Shelyak-Dark-Original.conf\nkillall conky\n\
             conky -c $HOME/.config/conky/ShelyakDark_Modified/ShelyakDark_Modified.conf &> /dev/null &\n"
                .to_string(),
        );
        let c = ctx();
        assert_eq!(
            crate::conky_theme::main_conf(&io, &c, "ShelyakDark_Modified").as_deref(),
            Some(MODIFIED)
        );
        assert_eq!(
            card_conf(&io, &c, "ShelyakDark_Modified").as_deref(),
            Some(MODIFIED)
        );
        assert_eq!(parts(&io, &c, "ShelyakDark_Modified")[0].conf, MODIFIED);
        assert_eq!(
            crate::conky_theme::unit_conf(&io, &c, &[], ORIGINAL, Some(SHELYAK)),
            MODIFIED
        );
        // A script that names no settings file keeps the first file.
        io.0.insert(
            format!("{SHELYAK}/start.sh"),
            "#!/bin/sh\nconky -c \"$1\"\n".into(),
        );
        assert_eq!(
            crate::conky_theme::main_conf(&io, &c, "ShelyakDark_Modified").as_deref(),
            Some(ORIGINAL)
        );
    }

    /// Both windows of the theme on the map (one runs, the card shows the other,
    /// or both run): two widgets with names that differ; no window twice; a
    /// single-file widget keeps its plain name.
    #[test]
    fn two_files_of_one_theme_have_names_that_differ() {
        crate::i18n::set_language(Some("en"));
        let io = shelyak(&[MODIFIED]);
        let v = map(&io, ORIGINAL);
        let titles: Vec<&str> = v.widgets.iter().map(|w| w.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "ShelyakDark_Modified — ShelyakDark Modified",
                "ShelyakDark_Modified — Shelyak Dark Original"
            ]
        );
        let notes: Vec<&str> = v
            .widgets
            .iter()
            .filter_map(|w| w.fit.as_ref().map(|n| n.text.as_str()))
            .collect();
        assert_eq!(notes.len(), 2);
        assert_ne!(notes[0], notes[1]);
        // Both run, the card shows one of them: two windows, not three.
        let io = shelyak(&[MODIFIED, ORIGINAL]);
        let v = map(&io, MODIFIED);
        assert_eq!(
            v.widgets
                .iter()
                .map(|w| w.conf.as_str())
                .collect::<Vec<_>>(),
            [MODIFIED, ORIGINAL]
        );
        assert!(v.widgets[0].focus && !v.widgets[1].focus);
        let c = ctx();
        assert_eq!(
            conf_title(&io, &c, "Jhalak", "/h/.config/conky/Jhalak/Jhalak.conf"),
            "Jhalak"
        );
    }
}
