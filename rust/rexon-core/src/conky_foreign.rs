//! Programs of another desktop in a Conky widget: what to do with them.
//!
//! WHY. Widgets are drawn for one desktop, and their buttons start that
//! desktop's programs: "Ridge V2" (made for GNOME) opens folders in
//! `nautilus`, mail in `geary` and powers off with `gnome-session-quit`. On
//! MATE these programs are missing, and installing GNOME's file manager and
//! mail client just for a widget is rarely what the person wants. The owner's
//! decision of 28.11.2026: the widget starts in any case, and the person
//! chooses once per widget:
//! 1. "Use my desktop's programs" (the default, recommended): the commands are
//!    replaced by this desktop's counterparts — the folder opens in Caja, mail
//!    in the default mail program, "power off" asks MATE. The author's files
//!    are not touched: Rexon puts small stand-in scripts named after the
//!    foreign programs into its own folder ([`shim_dir`]) and starts the
//!    widget with that folder first in `PATH`. Only a whole command is
//!    replaced (the program name the widget runs), never a part of a line.
//! 2. "Install the GNOME programs": their packages are installed the usual
//!    Rexon way (the password window), and the widget runs as is.
//! 3. Neither: the widget runs as is, and the result names the buttons that
//!    will not work.
//!
//! The table [`DESKTOP_PROGRAMS`] says whose program it is and what it does;
//! [`counterpart`] gives the program for the same job on each desktop. The
//! stand-in decides by `XDG_CURRENT_DESKTOP` at run time, so one set of
//! stand-ins serves every desktop (also at login, when Rexon is not running).

use crate::animations::LookIo;
use crate::de_apply::Ctx;
use crate::i18n::{tr, trf};

/// What a desktop program is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// A file manager: opens a folder or `trash:///`.
    Files,
    /// A mail program.
    Mail,
    /// Log out, power off, restart.
    Session,
    /// The desktop's settings.
    Settings,
    /// The system monitor.
    Monitor,
    /// A terminal.
    Terminal,
}

/// Desktop programs: the command, the desktops it belongs to (desktop ids of
/// [`crate::de_customization::de_from_id`]) and its job. Extend here: a new
/// row is enough for detection, the stand-in and the warning text.
pub const DESKTOP_PROGRAMS: &[(&str, &[&str], Role)] = &[
    ("nautilus", &["gnome"], Role::Files),
    ("geary", &["gnome"], Role::Mail),
    ("evolution", &["gnome"], Role::Mail),
    ("gnome-session-quit", &["gnome", "budgie"], Role::Session),
    ("gnome-control-center", &["gnome"], Role::Settings),
    (
        "gnome-system-monitor",
        &["gnome", "cinnamon", "budgie"],
        Role::Monitor,
    ),
    (
        "gnome-terminal",
        &["gnome", "cinnamon", "budgie"],
        Role::Terminal,
    ),
    ("kgx", &["gnome"], Role::Terminal),
    ("caja", &["mate"], Role::Files),
    ("mate-session-save", &["mate"], Role::Session),
    ("mate-control-center", &["mate"], Role::Settings),
    ("mate-system-monitor", &["mate"], Role::Monitor),
    ("mate-terminal", &["mate"], Role::Terminal),
    ("nemo", &["cinnamon", "budgie"], Role::Files),
    ("cinnamon-session-quit", &["cinnamon"], Role::Session),
    ("cinnamon-settings", &["cinnamon"], Role::Settings),
    ("dolphin", &["kde"], Role::Files),
    ("kmail", &["kde"], Role::Mail),
    ("systemsettings", &["kde"], Role::Settings),
    ("plasma-systemmonitor", &["kde"], Role::Monitor),
    ("konsole", &["kde"], Role::Terminal),
    ("thunar", &["xfce"], Role::Files),
    ("xfce4-session-logout", &["xfce"], Role::Session),
    ("xfce4-settings-manager", &["xfce"], Role::Settings),
    ("xfce4-taskmanager", &["xfce"], Role::Monitor),
    ("xfce4-terminal", &["xfce"], Role::Terminal),
    ("pcmanfm-qt", &["lxqt"], Role::Files),
    ("lxqt-leave", &["lxqt"], Role::Session),
    ("lxqt-config", &["lxqt"], Role::Settings),
    ("qterminal", &["lxqt"], Role::Terminal),
];

/// `XDG_CURRENT_DESKTOP` words of each desktop id, for the stand-in scripts.
const SESSION_NAMES: &[(&str, &[&str])] = &[
    ("kde", &["KDE"]),
    ("gnome", &["GNOME"]),
    ("cinnamon", &["X-Cinnamon", "Cinnamon"]),
    ("mate", &["MATE"]),
    ("xfce", &["XFCE"]),
    ("lxqt", &["LXQt"]),
    ("budgie", &["Budgie"]),
];

/// The name of a desktop for the person.
pub fn desktop_name(id: &str) -> &'static str {
    match id {
        "kde" => "KDE Plasma",
        "gnome" => "GNOME",
        "cinnamon" => "Cinnamon",
        "mate" => "MATE",
        "xfce" => "Xfce",
        "lxqt" => "LXQt",
        "budgie" => "Budgie",
        _ => "?",
    }
}

fn row(program: &str) -> Option<&'static (&'static str, &'static [&'static str], Role)> {
    DESKTOP_PROGRAMS.iter().find(|(p, _, _)| *p == program)
}

/// The desktop id of `ctx.de` as the table writes it (`cinnamon-mint` → `cinnamon`).
pub fn desktop_id(de: &str) -> String {
    match de {
        "cinnamon-mint" => "cinnamon".into(),
        other => other.to_string(),
    }
}

/// Whether `program` belongs to another desktop than `de`. `None` — not a
/// desktop program at all.
pub fn foreign_desktop(program: &str, de: &str) -> Option<&'static str> {
    let (_, desktops, _) = row(program)?;
    let de = desktop_id(de);
    (!desktops.contains(&de.as_str())).then_some(desktops[0])
}

/// The command for `role` on desktop `de`: `(program, arguments before the
/// widget's own ones)`. `None` — the desktop has no own program for it, the
/// stand-in uses the common fallback ([`fallback`]).
pub fn counterpart(
    role: Role,
    de: &str,
    action: Option<SessionAction>,
) -> Option<Vec<&'static str>> {
    use SessionAction::*;
    let de = desktop_id(de);
    Some(match (role, de.as_str()) {
        (Role::Files, "kde") => vec!["dolphin"],
        (Role::Files, "gnome") => vec!["nautilus"],
        (Role::Files, "cinnamon" | "budgie") => vec!["nemo"],
        (Role::Files, "mate") => vec!["caja"],
        (Role::Files, "xfce") => vec!["thunar"],
        (Role::Files, "lxqt") => vec!["pcmanfm-qt"],
        (Role::Settings, "kde") => vec!["systemsettings"],
        (Role::Settings, "gnome") => vec!["gnome-control-center"],
        (Role::Settings, "cinnamon") => vec!["cinnamon-settings"],
        (Role::Settings, "mate") => vec!["mate-control-center"],
        (Role::Settings, "xfce") => vec!["xfce4-settings-manager"],
        (Role::Settings, "lxqt") => vec!["lxqt-config"],
        (Role::Settings, "budgie") => vec!["budgie-control-center"],
        (Role::Monitor, "kde") => vec!["plasma-systemmonitor"],
        (Role::Monitor, "gnome" | "cinnamon" | "budgie") => vec!["gnome-system-monitor"],
        (Role::Monitor, "mate") => vec!["mate-system-monitor"],
        (Role::Monitor, "xfce") => vec!["xfce4-taskmanager"],
        (Role::Monitor, "lxqt") => vec!["qps"],
        (Role::Terminal, "kde") => vec!["konsole"],
        (Role::Terminal, "gnome" | "cinnamon" | "budgie") => vec!["gnome-terminal"],
        (Role::Terminal, "mate") => vec!["mate-terminal"],
        (Role::Terminal, "xfce") => vec!["xfce4-terminal"],
        (Role::Terminal, "lxqt") => vec!["qterminal"],
        (Role::Session, d) => {
            let a = action.unwrap_or(Logout);
            match (d, a) {
                ("gnome" | "budgie", Logout) => vec!["gnome-session-quit", "--logout"],
                ("gnome" | "budgie", PowerOff) => vec!["gnome-session-quit", "--power-off"],
                ("gnome" | "budgie", Reboot) => vec!["gnome-session-quit", "--reboot"],
                ("mate", Logout) => vec!["mate-session-save", "--logout-dialog"],
                // MATE asks power off or restart in one dialog.
                ("mate", PowerOff | Reboot) => vec!["mate-session-save", "--shutdown-dialog"],
                ("cinnamon", Logout) => vec!["cinnamon-session-quit", "--logout"],
                ("cinnamon", PowerOff) => vec!["cinnamon-session-quit", "--power-off"],
                ("cinnamon", Reboot) => vec!["cinnamon-session-quit", "--reboot"],
                ("kde", Logout) => vec![
                    "qdbus6",
                    "org.kde.LogoutPrompt",
                    "/LogoutPrompt",
                    "promptLogout",
                ],
                ("kde", PowerOff) => vec![
                    "qdbus6",
                    "org.kde.LogoutPrompt",
                    "/LogoutPrompt",
                    "promptShutDown",
                ],
                ("kde", Reboot) => vec![
                    "qdbus6",
                    "org.kde.LogoutPrompt",
                    "/LogoutPrompt",
                    "promptReboot",
                ],
                ("xfce", Logout) => vec!["xfce4-session-logout", "--logout"],
                ("xfce", PowerOff) => vec!["xfce4-session-logout", "--halt"],
                ("xfce", Reboot) => vec!["xfce4-session-logout", "--reboot"],
                ("lxqt", Logout) => vec!["lxqt-leave", "--logout"],
                ("lxqt", PowerOff) => vec!["lxqt-leave", "--shutdown"],
                ("lxqt", Reboot) => vec!["lxqt-leave", "--reboot"],
                _ => return None,
            }
        }
        // Mail: the default mail program of any desktop.
        (Role::Mail, _) => return None,
        _ => return None,
    })
}

/// What a session command asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionAction {
    Logout,
    PowerOff,
    Reboot,
}

/// The session action of a foreign session command's arguments.
pub fn session_action(program: &str, args: &[&str]) -> SessionAction {
    let has = |w: &[&str]| args.iter().any(|a| w.contains(a));
    match program {
        "mate-session-save" if has(&["--shutdown-dialog"]) => SessionAction::PowerOff,
        "qdbus6" | "qdbus" if has(&["promptShutDown"]) => SessionAction::PowerOff,
        "qdbus6" | "qdbus" if has(&["promptReboot"]) => SessionAction::Reboot,
        _ if has(&["--power-off", "--poweroff", "--shutdown", "--halt"]) => SessionAction::PowerOff,
        _ if has(&["--reboot", "--restart"]) => SessionAction::Reboot,
        _ => SessionAction::Logout,
    }
}

/// The command on a desktop without its own program for the job: the
/// default file manager or mail program, the session through logind.
pub fn fallback(role: Role, action: Option<SessionAction>) -> Vec<&'static str> {
    match role {
        Role::Files => vec!["xdg-open"],
        Role::Mail => vec!["xdg-open", "mailto:"],
        Role::Session => match action.unwrap_or(SessionAction::Logout) {
            SessionAction::Logout => vec!["loginctl", "terminate-session", "$XDG_SESSION_ID"],
            SessionAction::PowerOff => vec!["systemctl", "poweroff"],
            SessionAction::Reboot => vec!["systemctl", "reboot"],
        },
        Role::Settings | Role::Monitor => vec!["xdg-open", "settings://"],
        Role::Terminal => vec!["xdg-terminal-exec"],
    }
}

/// The command a widget's `program args…` becomes on desktop `de` — the
/// same decision the stand-in script makes (it is generated from this
/// table). `None` — not a foreign desktop program, nothing to replace.
pub fn replace_command(program: &str, args: &[&str], de: &str) -> Option<Vec<String>> {
    let (_, desktops, role) = row(program)?;
    let de_id = desktop_id(de);
    if desktops.contains(&de_id.as_str()) {
        return None;
    }
    let action = (*role == Role::Session).then(|| session_action(program, args));
    let base = counterpart(*role, &de_id, action).unwrap_or_else(|| fallback(*role, action));
    let mut out: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    match role {
        // A folder or a file: passed on as is (no argument — the home folder).
        Role::Files => {
            let target = args.iter().find(|a| !a.starts_with('-'));
            out.push(
                target
                    .map(|t| t.to_string())
                    .unwrap_or_else(|| "$HOME".into()),
            );
        }
        // The terminal's own command after `--`, `-e` or `-x`.
        Role::Terminal => {
            if let Some(pos) = args
                .iter()
                .position(|a| matches!(*a, "--" | "-e" | "-x" | "--command"))
            {
                let rest = &args[pos + 1..];
                if !rest.is_empty() {
                    out.push(terminal_exec_flag(out[0].as_str()).to_string());
                    out.extend(rest.iter().map(|s| s.to_string()));
                }
            }
        }
        _ => {}
    }
    Some(out)
}

fn terminal_exec_flag(terminal: &str) -> &'static str {
    match terminal {
        "gnome-terminal" | "xdg-terminal-exec" => "--",
        "mate-terminal" | "xfce4-terminal" => "-x",
        _ => "-e",
    }
}

// ════════════════════════════════════════════════════════════════════════════
//  The stand-in scripts
// ════════════════════════════════════════════════════════════════════════════

/// The first line after `#!` of a stand-in: a file with it is Rexon's.
pub const SHIM_MARK: &str = "# Rexon stand-in for a program of another desktop (Conky widgets).";

/// The folder of the stand-ins: `~/.local/share/rexon/conky-shims`.
pub fn shim_dir(ctx: &Ctx) -> String {
    format!(
        "{}/.local/share/rexon/conky-shims",
        ctx.home.trim_end_matches('/')
    )
}

fn sh_quote(s: &str) -> String {
    if s.starts_with('$')
        && s[1..]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return format!("\"{s}\"");
    }
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// The stand-in script for `program`: on the program's own desktop it runs
/// the real program (found in `PATH` after the stand-ins), on any other one
/// the counterpart ([`replace_command`]) for the job and the arguments.
pub fn shim_script(program: &str) -> Option<String> {
    let (_, desktops, role) = row(program)?;
    let mut s = format!("#!/bin/sh\n{SHIM_MARK}\n");
    s.push_str("here=$(dirname \"$0\")\n");
    // Its own desktop: the real program.
    let own: Vec<String> = desktops
        .iter()
        .flat_map(|d| {
            SESSION_NAMES
                .iter()
                .find(|(id, _)| id == d)
                .map(|(_, n)| n.to_vec())
                .unwrap_or_default()
        })
        .map(|n| format!("*{n}*"))
        .collect();
    s.push_str("real() {\n  p=$(printf '%s' \"$PATH\" | tr ':' '\\n' | grep -vxF \"$here\" | paste -sd: -)\n");
    s.push_str(&format!("  PATH=\"$p\" exec {program} \"$@\"\n}}\n"));
    s.push_str("case \"${XDG_CURRENT_DESKTOP:-}\" in\n");
    if !own.is_empty() {
        s.push_str(&format!("  {}) real \"$@\" ;;\n", own.join("|")));
    }
    // The other desktops: the counterpart by the arguments.
    for (id, names) in SESSION_NAMES {
        if desktops.contains(id) {
            continue;
        }
        let pattern: Vec<String> = names.iter().map(|n| format!("*{n}*")).collect();
        s.push_str(&format!("  {})\n", pattern.join("|")));
        s.push_str(&branch(program, *role, id));
        s.push_str("    ;;\n");
    }
    s.push_str("esac\n");
    s.push_str(&branch(program, *role, ""));
    Some(s)
}

/// The shell lines of one desktop's branch (`de` empty — the fallback).
fn branch(program: &str, role: Role, de: &str) -> String {
    let cmd = |args: &[&str]| -> String {
        let r = replace_command(program, args, if de.is_empty() { "none" } else { de })
            .unwrap_or_default();
        r.iter().map(|a| sh_quote(a)).collect::<Vec<_>>().join(" ")
    };
    match role {
        Role::Session => {
            let p = cmd(&["--power-off"]);
            let r = cmd(&["--reboot"]);
            let l = cmd(&[]);
            format!(
                "    case \" $* \" in\n      *\" --power-off \"*|*\" --poweroff \"*|*\" --shutdown\"*|*\" --halt \"*|*promptShutDown*) exec {p} ;;\n      *\" --reboot \"*|*\" --restart \"*|*promptReboot*) exec {r} ;;\n      *) exec {l} ;;\n    esac\n"
            )
        }
        Role::Files => {
            let base = replace_command(program, &[], if de.is_empty() { "none" } else { de })
                .unwrap_or_default();
            let head: Vec<String> = base[..base.len() - 1].iter().map(|a| sh_quote(a)).collect();
            format!(
                "    for a in \"$@\"; do case \"$a\" in -*) ;; *) exec {h} \"$a\" ;; esac; done\n    exec {h} \"$HOME\"\n",
                h = head.join(" ")
            )
        }
        Role::Terminal => {
            let base = replace_command(program, &[], if de.is_empty() { "none" } else { de })
                .unwrap_or_default();
            let t = sh_quote(&base[0]);
            let flag = terminal_exec_flag(&base[0]);
            format!(
                "    while [ $# -gt 0 ]; do case \"$1\" in --|-e|-x|--command) shift; exec {t} {flag} \"$@\" ;; esac; shift; done\n    exec {t}\n"
            )
        }
        _ => format!("    exec {}\n", cmd(&[])),
    }
}

/// Writes the stand-ins (all programs of the table). Returns the folder, or
/// `None` if it could not be written.
pub fn ensure_shims(ctx: &Ctx) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let dir = shim_dir(ctx);
    std::fs::create_dir_all(&dir).ok()?;
    for (program, _, _) in DESKTOP_PROGRAMS {
        let Some(text) = shim_script(program) else {
            continue;
        };
        let path = format!("{dir}/{program}");
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            // Someone else's file with this name is not overwritten.
            if std::fs::read_to_string(&path).is_ok_and(|t| !t.contains(SHIM_MARK)) {
                continue;
            }
            std::fs::write(&path, &text).ok()?;
        }
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    }
    Some(dir)
}

// ════════════════════════════════════════════════════════════════════════════
//  The person's choice, per widget
// ════════════════════════════════════════════════════════════════════════════

/// What to do with the programs of another desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// Replace them with this desktop's programs (the default).
    Native,
    /// Install them.
    Install,
    /// Run the widget as is.
    AsIs,
}

impl Choice {
    fn key(self) -> &'static str {
        match self {
            Choice::Native => "native",
            Choice::Install => "install",
            Choice::AsIs => "as-is",
        }
    }
    fn from_key(k: &str) -> Option<Self> {
        Some(match k {
            "native" => Choice::Native,
            "install" => Choice::Install,
            "as-is" => Choice::AsIs,
            _ => return None,
        })
    }
}

/// The file of the answers: `~/.config/rexon/conky-foreign.json`.
pub fn choices_path(ctx: &Ctx) -> String {
    ctx.config("rexon/conky-foreign.json")
}

/// The answer given for widget `id` (by its path, like the command check's
/// permission). `None` — not asked yet.
pub fn choice(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Option<Choice> {
    let key = crate::conky_scan::widget_path(ctx, id);
    let v: serde_json::Value = serde_json::from_str(&io.read(&choices_path(ctx))?).ok()?;
    v.get("widgets")?
        .get(&key)?
        .as_str()
        .and_then(Choice::from_key)
}

/// The choice in effect: the answer, otherwise the recommended one.
pub fn effective(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Choice {
    choice(io, ctx, id).unwrap_or(Choice::Native)
}

/// Remembers the answer for widget `id`; `None` forgets it (the question
/// comes again at the next start).
pub fn set_choice(io: &dyn LookIo, ctx: &Ctx, id: &str, c: Option<Choice>) -> bool {
    let key = crate::conky_scan::widget_path(ctx, id);
    let path = choices_path(ctx);
    let mut v: serde_json::Value = io
        .read(&path)
        .and_then(|t| serde_json::from_str(&t).ok())
        .filter(serde_json::Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    v["version"] = serde_json::json!(1);
    if !v.get("widgets").is_some_and(serde_json::Value::is_object) {
        v["widgets"] = serde_json::json!({});
    }
    match c {
        Some(c) => v["widgets"][&key] = serde_json::json!(c.key()),
        None => {
            if let Some(m) = v["widgets"].as_object_mut() {
                m.remove(&key);
            }
        }
    }
    if let Some(dir) = std::path::Path::new(&path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    io.write(&path, &serde_json::to_string_pretty(&v).unwrap_or_default())
}

/// Programs of another desktop the widget `id` runs and this machine does not
/// have, with their desktop. Empty — nothing to ask about.
pub fn missing_foreign(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Vec<(String, &'static str)> {
    crate::conky_safety::widget_programs(io, ctx, id)
        .into_iter()
        .filter(|p| !io.have(p))
        .filter_map(|p| foreign_desktop(&p, &ctx.de).map(|d| (p, d)))
        .fold(Vec::new(), |mut v, x| {
            if !v.contains(&x) {
                v.push(x);
            }
            v
        })
}

// ════════════════════════════════════════════════════════════════════════════
//  The guard: a theme's script must not stop every conky
// ════════════════════════════════════════════════════════════════════════════
//
// Theme launch scripts often begin with `killall conky` ("Adhara" of the
// "Ouranos [ III ]" set: "This command will close all active conky"). Run as
// is, starting one theme stops all the person's other widgets and Rexon's
// widget sets. Rexon itself stops the previous copy of THIS theme before
// starting it (`conky_theme::start_widget_script`, by its processes, not by
// name), so the theme's own `killall conky` has nothing left to do: a
// stand-in `killall`/`pkill` first in `PATH` skips calls aimed at every
// conky and passes any other call to the real program.
//
// `sudo killall conky` does not look `killall` up in our `PATH` (sudo uses its
// own `secure_path`, pkexec and doas reset the environment), so the guard also
// stands in for `sudo`, `pkexec` and `doas`: a call whose command is a
// `killall`/`pkill` of every conky is skipped, any other goes to the real one.

/// The first line after `#!` of a guard script.
pub const GUARD_MARK: &str = "# Rexon guard: a Conky theme's script must not stop every conky.";

/// The folder of the guard scripts: `~/.local/share/rexon/conky-guard`.
pub fn guard_dir(ctx: &Ctx) -> String {
    format!(
        "{}/.local/share/rexon/conky-guard",
        ctx.home.trim_end_matches('/')
    )
}

/// Arguments that aim at every conky process (`conky`, `^conky$`).
const ALL_CONKY: &[&str] = &["conky", "^conky$", "conky$", "^conky"];

/// Programs that run a command with administrator rights: the guard stands in
/// for them too.
const ADMIN_RUNNERS: &[&str] = &["sudo", "pkexec", "doas"];

/// Options of `sudo`/`pkexec`/`doas` followed by a value (`sudo -u root …`).
const ADMIN_VALUE_OPTIONS: &[&str] = &[
    "-u",
    "-g",
    "-C",
    "-D",
    "-p",
    "-r",
    "-t",
    "-U",
    "-T",
    "--user",
    "--group",
    "--chdir",
    "--host",
    "--prompt",
    "--role",
    "--type",
    "--other-user",
    "--command-timeout",
];

/// Whether a shell script stops every conky: `killall conky`, `pkill conky`,
/// `pkill -x conky`, `pkill -f conky`, also after `sudo`. `pkill -f "conky -c
/// <file>"` stops one widget and is not counted.
pub fn kills_all_conky(script: &str) -> bool {
    script.lines().any(|line| {
        let line = line.split('#').next().unwrap_or("");
        line.split([';', '&', '|']).any(|cmd| {
            // A word that opens a quote without closing it is the start of a
            // longer argument (`"conky -c $config"`), not `conky` itself.
            let whole = |w: &str| {
                let open = w.starts_with(['"', '\'']);
                !open || (w.len() > 1 && w.ends_with(&w[..1]))
            };
            let words: Vec<&str> = cmd
                .split_whitespace()
                .map(|w| {
                    if whole(w) {
                        w.trim_matches(['"', '\''])
                    } else {
                        "\u{1}"
                    }
                })
                .collect();
            // `sudo -u root`, `pkexec --user x`, `doas -n`, `exec`, `command`, `VAR=x`.
            let mut start = 0;
            while let Some(w) = words.get(start) {
                let name = w.rsplit('/').next().unwrap_or(w);
                if ADMIN_VALUE_OPTIONS.contains(w) {
                    start += 2;
                } else if ADMIN_RUNNERS.contains(&name)
                    || ["exec", "command", "--"].contains(w)
                    || (start > 0 && (w.starts_with('-') || w.contains('=')))
                {
                    start += 1;
                } else {
                    break;
                }
            }
            let Some(prog) = words.get(start).map(|w| w.rsplit('/').next().unwrap_or(w)) else {
                return false;
            };
            (prog == "killall" || prog == "pkill")
                && words
                    .get(start + 1..)
                    .unwrap_or_default()
                    .iter()
                    .any(|a| ALL_CONKY.contains(a))
        })
    })
}

/// The guard script for `program` (`killall`, `pkill` or one of
/// [`ADMIN_RUNNERS`]).
pub fn guard_script(program: &str) -> String {
    let patterns = ALL_CONKY
        .iter()
        .map(|a| format!("'{a}'"))
        .collect::<Vec<_>>()
        .join("|");
    if ADMIN_RUNNERS.contains(&program) {
        // The options before the command are skipped (with their values); the
        // command is checked as the guard of `killall`/`pkill` checks its arguments.
        let values = ADMIN_VALUE_OPTIONS.join("|");
        return format!(
            "#!/bin/sh\n{GUARD_MARK}\n\
             here=$(dirname \"$0\")\n\
             skip=0\nprog=\n\
             for a in \"$@\"; do\n  \
             if [ -z \"$prog\" ]; then\n    \
             if [ \"$skip\" = 1 ]; then skip=0; continue; fi\n    \
             case \"$a\" in\n      {values}) skip=1; continue ;;\n      -*|*=*) continue ;;\n    esac\n    \
             prog=${{a##*/}}\n    \
             case \"$prog\" in killall|pkill) continue ;; *) break ;; esac\n  \
             fi\n  \
             case \"$a\" in\n    {patterns})\n      \
             echo \"{program} $*: skipped by Rexon, other Conky widgets keep running\" >&2\n      exit 0 ;;\n  esac\ndone\n\
             p=$(printf '%s' \"$PATH\" | tr ':' '\\n' | grep -vxF \"$here\" | paste -sd: -)\n\
             PATH=\"$p\" exec {program} \"$@\"\n"
        );
    }
    format!(
        "#!/bin/sh\n{GUARD_MARK}\n\
         here=$(dirname \"$0\")\n\
         for a in \"$@\"; do\n  case \"$a\" in\n    {patterns})\n      \
         echo \"{program} $*: skipped by Rexon, other Conky widgets keep running\" >&2\n      exit 0 ;;\n  esac\ndone\n\
         p=$(printf '%s' \"$PATH\" | tr ':' '\\n' | grep -vxF \"$here\" | paste -sd: -)\n\
         PATH=\"$p\" exec {program} \"$@\"\n"
    )
}

/// Writes the guard scripts; returns their folder.
pub fn ensure_guard(ctx: &Ctx) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let dir = guard_dir(ctx);
    std::fs::create_dir_all(&dir).ok()?;
    for program in ["killall", "pkill"].iter().chain(ADMIN_RUNNERS) {
        let path = format!("{dir}/{program}");
        let text = guard_script(program);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            if std::fs::read_to_string(&path).is_ok_and(|t| !t.contains(GUARD_MARK)) {
                continue;
            }
            std::fs::write(&path, &text).ok()?;
        }
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    }
    Some(dir)
}

/// Whether the launch scripts of widget `id` (`start.sh`, `scripts/*.sh`)
/// stop every conky.
pub fn theme_kills_all(io: &dyn LookIo, ctx: &Ctx, id: &str) -> bool {
    let dir = crate::conky_scan::widget_path(ctx, id);
    crate::conky_theme::shell_scripts(io, &dir)
        .iter()
        .filter_map(|p| io.read(p))
        .any(|t| kills_all_conky(&t))
}

/// The folders put first in `PATH` when widget `id` starts: the guard (its
/// script stops every conky) and the stand-ins (it runs programs of another
/// desktop and the choice is [`Choice::Native`]). Written on the way.
pub fn launch_dirs(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Vec<String> {
    let mut dirs = Vec::new();
    if theme_kills_all(io, ctx, id) {
        dirs.extend(ensure_guard(ctx));
    }
    if effective(io, ctx, id) == Choice::Native && !missing_foreign(io, ctx, id).is_empty() {
        dirs.extend(ensure_shims(ctx));
    }
    dirs
}

/// The `PATH` for starting widget `id` ([`launch_dirs`] first). `None` —
/// start with the usual `PATH`.
pub fn launch_path(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Option<String> {
    let dirs = launch_dirs(io, ctx, id);
    if dirs.is_empty() {
        return None;
    }
    let rest = std::env::var("PATH").unwrap_or_else(|_| "/usr/local/bin:/usr/bin:/bin".into());
    Some(format!("{}:{rest}", dirs.join(":")))
}

// ════════════════════════════════════════════════════════════════════════════
//  Texts
// ════════════════════════════════════════════════════════════════════════════

/// The desktops and programs of a foreign list: "GNOME (nautilus, geary)".
fn grouped(foreign: &[(String, &'static str)]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut desktops: Vec<&str> = Vec::new();
    for (_, d) in foreign {
        if !desktops.contains(d) {
            desktops.push(d);
        }
    }
    for d in desktops {
        let progs: Vec<&str> = foreign
            .iter()
            .filter(|(_, fd)| fd == &d)
            .map(|(p, _)| p.as_str())
            .collect();
        out.push(format!("{} ({})", desktop_name(d), progs.join(", ")));
    }
    out.join(", ")
}

/// The question before the first start: `(title, text, [native, install, as is])`.
pub fn question(
    title: &str,
    foreign: &[(String, &'static str)],
    de: &str,
) -> (String, String, [String; 3]) {
    let desktops = grouped(foreign);
    let here = desktop_name(&desktop_id(de));
    let here = if here == "?" {
        crate::i18n::trc("conky widget buttons", "this desktop")
    } else {
        here.to_string()
    };
    (
        tr("Programs of another desktop"),
        trf(
            // TRANSLATORS: %1 is the widget name, %2 desktops with programs ("GNOME (nautilus, geary)"), %3 this desktop.
            "The widget “%1” was made for another desktop: its buttons start %2, and this computer doesn't have them. What should its buttons do on %3?",
            &[&title, &desktops, &here],
        ),
        [
            trf("Use the programs of %1 (recommended)", &[&here]),
            tr("Install the widget's programs"),
            tr("Run the widget as it is"),
        ],
    )
}

/// The control on the widget page for an answer given before: what is in
/// effect and a button to choose again (the answer is asked once, and without
/// this there was no way to change it).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ChoiceView {
    /// "Programs of another desktop: this desktop's programs are used."
    pub note: String,
    pub button: String,
    pub tooltip: String,
}

/// The control for widget `id`; `None` — the question was not answered yet
/// (it comes at the start by itself).
pub fn choice_view(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Option<ChoiceView> {
    let now = match choice(io, ctx, id)? {
        Choice::Native => tr("this desktop's programs are used instead"),
        Choice::Install => tr("the widget's own programs are installed"),
        Choice::AsIs => tr("the widget runs as it is"),
    };
    Some(ChoiceView {
        // TRANSLATORS: %1 is what is in effect, e.g. "this desktop's programs are used instead".
        note: trf("Programs of another desktop: %1.", &[&now]),
        button: tr("🔄 Change the choice of programs"),
        tooltip: tr(
            "Ask again what the widget's buttons should do with the programs of another desktop.",
        ),
    })
}

/// The result after the choice was made again.
pub fn changed_text(title: &str) -> String {
    trf(
        // TRANSLATORS: %1 is the widget name.
        "✅ “%1”: the new choice of programs applies at the widget's next start.",
        &[&title],
    )
}

/// The note for the start result when the widget runs as is.
pub fn as_is_note(foreign: &[(String, &'static str)]) -> Option<String> {
    (!foreign.is_empty()).then(|| {
        trf(
            // TRANSLATORS: %1 is a list of desktops with programs ("GNOME (nautilus, geary)").
            "⚠️ The widget's buttons that start %1 won't work here.",
            &[&grouped(foreign)],
        )
    })
}

/// The note for the start result when the stand-ins are used.
pub fn native_note(foreign: &[(String, &'static str)], de: &str) -> Option<String> {
    (!foreign.is_empty()).then(|| {
        let here = desktop_name(&desktop_id(de));
        let here = if here == "?" {
            crate::i18n::trc("conky widget buttons", "this desktop")
        } else {
            here.to_string()
        };
        trf(
            // TRANSLATORS: %1 is a list of desktops with programs, %2 this desktop.
            "ℹ️ The widget's buttons for %1 open the programs of %2 instead.",
            &[&grouped(foreign), &here],
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Files in memory, nothing runs.
    #[derive(Default)]
    struct MemIo(std::cell::RefCell<std::collections::HashMap<String, String>>);

    impl LookIo for MemIo {
        fn run(&self, _: &[String]) -> (bool, String) {
            (false, String::new())
        }
        fn have(&self, _: &str) -> bool {
            true
        }
        fn read(&self, p: &str) -> Option<String> {
            self.0.borrow().get(p).cloned()
        }
        fn write(&self, p: &str, t: &str) -> bool {
            self.0.borrow_mut().insert(p.into(), t.into());
            true
        }
        fn list_dir(&self, _: &str) -> Vec<String> {
            Vec::new()
        }
    }

    /// The answer can be changed from the widget page (item 17 of 28.11.2026):
    /// the control is there once the question was answered, and forgetting the
    /// answer brings the question back.
    #[test]
    fn the_answer_can_be_changed_from_the_page() {
        crate::i18n::set_language(Some("en"));
        let io = MemIo::default();
        let dir = std::env::temp_dir().join(format!("rexon-foreign-choice-{}", std::process::id()));
        let home = dir.to_string_lossy().into_owned();
        let ctx = Ctx {
            home: home.clone(),
            xdg_config_home: None,
            wayland: false,
            de: "mate".into(),
        };
        let id = format!("{home}/.config/conky/RidgeV2");
        let id = id.as_str();
        assert_eq!(
            choice_view(&io, &ctx, id),
            None,
            "not asked yet — nothing to change"
        );
        assert!(set_choice(&io, &ctx, id, Some(Choice::AsIs)));
        let v = choice_view(&io, &ctx, id).expect("answered — the control is there");
        assert_eq!(
            v.note,
            "Programs of another desktop: the widget runs as it is."
        );
        assert_eq!(v.button, "🔄 Change the choice of programs");
        assert!(set_choice(&io, &ctx, id, None));
        assert_eq!(
            choice(&io, &ctx, id),
            None,
            "forgotten — the question comes again"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn v(x: &[&str]) -> Vec<String> {
        x.iter().map(|s| s.to_string()).collect()
    }

    /// The commands of "Ridge V2" (made for GNOME) on MATE, Cinnamon and KDE.
    #[test]
    fn ridge_commands_on_other_desktops() {
        assert_eq!(
            replace_command("nautilus", &["~/.config/conky/RidgeV2/"], "mate"),
            Some(v(&["caja", "~/.config/conky/RidgeV2/"]))
        );
        assert_eq!(
            replace_command("nautilus", &["trash:///"], "cinnamon"),
            Some(v(&["nemo", "trash:///"]))
        );
        assert_eq!(
            replace_command("nautilus", &[], "kde"),
            Some(v(&["dolphin", "$HOME"]))
        );
        assert_eq!(
            replace_command("geary", &[], "mate"),
            Some(v(&["xdg-open", "mailto:"]))
        );
        assert_eq!(
            replace_command("gnome-session-quit", &["--power-off"], "mate"),
            Some(v(&["mate-session-save", "--shutdown-dialog"]))
        );
        assert_eq!(
            replace_command("gnome-session-quit", &["--reboot"], "cinnamon"),
            Some(v(&["cinnamon-session-quit", "--reboot"]))
        );
        assert_eq!(
            replace_command("gnome-session-quit", &["--power-off"], "kde"),
            Some(v(&[
                "qdbus6",
                "org.kde.LogoutPrompt",
                "/LogoutPrompt",
                "promptShutDown"
            ]))
        );
        assert_eq!(
            replace_command("gnome-session-quit", &[], "xfce"),
            Some(v(&["xfce4-session-logout", "--logout"]))
        );
        // On its own desktop nothing is replaced; nor is a program of no desktop.
        assert_eq!(replace_command("nautilus", &["~"], "gnome"), None);
        assert_eq!(
            replace_command("gnome-terminal", &[], "cinnamon"),
            None,
            "Cinnamon uses GNOME's terminal itself"
        );
        assert_eq!(replace_command("playerctl", &["next"], "mate"), None);
        // Another desktop's programs the other way round.
        assert_eq!(
            replace_command("caja", &["/tmp"], "gnome"),
            Some(v(&["nautilus", "/tmp"]))
        );
        assert_eq!(
            replace_command("konsole", &["-e", "htop"], "mate"),
            Some(v(&["mate-terminal", "-x", "htop"]))
        );
        assert_eq!(
            replace_command("dolphin", &[], "sway"),
            Some(v(&["xdg-open", "$HOME"])),
            "a desktop without its own: the default"
        );
    }

    #[test]
    fn foreign_detection() {
        assert_eq!(foreign_desktop("nautilus", "mate"), Some("gnome"));
        assert_eq!(foreign_desktop("nautilus", "gnome"), None);
        assert_eq!(foreign_desktop("nemo", "cinnamon-mint"), None);
        assert_eq!(foreign_desktop("jq", "mate"), None);
    }

    /// The stand-in really runs the counterpart: started with stub programs
    /// that print their arguments.
    #[test]
    fn shim_runs_counterpart() {
        let d = std::env::temp_dir().join(format!("rexon-conky-foreign-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let shims = d.join("shims");
        let bin = d.join("bin");
        std::fs::create_dir_all(&shims).unwrap();
        std::fs::create_dir_all(&bin).unwrap();
        use std::os::unix::fs::PermissionsExt;
        let exe = |p: &std::path::Path, t: &str| {
            std::fs::write(p, t).unwrap();
            std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        for prog in ["nautilus", "gnome-session-quit", "geary"] {
            exe(&shims.join(prog), &shim_script(prog).unwrap());
        }
        for stub in ["caja", "mate-session-save", "xdg-open", "nemo", "nautilus"] {
            exe(&bin.join(stub), &format!("#!/bin/sh\necho {stub} \"$@\"\n"));
        }
        let path = format!("{}:{}:/usr/bin:/bin", shims.display(), bin.display());
        let run = |prog: &str, args: &[&str], desktop: &str| -> String {
            let out = std::process::Command::new(shims.join(prog))
                .args(args)
                .env("PATH", &path)
                .env("XDG_CURRENT_DESKTOP", desktop)
                .env("HOME", "/h")
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        assert_eq!(
            run("nautilus", &["/h/Downloads"], "MATE"),
            "caja /h/Downloads"
        );
        assert_eq!(
            run("nautilus", &["trash:///"], "X-Cinnamon"),
            "nemo trash:///"
        );
        assert_eq!(run("nautilus", &[], "MATE"), "caja /h");
        assert_eq!(
            run("gnome-session-quit", &["--power-off"], "MATE"),
            "mate-session-save --shutdown-dialog"
        );
        assert_eq!(
            run("gnome-session-quit", &["--reboot"], "MATE"),
            "mate-session-save --shutdown-dialog"
        );
        assert_eq!(run("geary", &[], "MATE"), "xdg-open mailto:");
        // On GNOME the real program (after the stand-ins in PATH) runs.
        assert_eq!(run("nautilus", &["/x"], "GNOME"), "nautilus /x");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The start script of "Adhara" ("Ouranos [ III ]", closebox73x), lines as they are.
    const ADHARA_START: &str = "#!/bin/bash\n\n# This command will close all active conky\nkillall conky\nsleep 2s\n\t\t\n\
        # Only the config listed below will be avtivated\n# if you want to combine with another theme, write the command here\n\
        conky -c $HOME/.config/conky/Adhara/Adhara.conf &> /dev/null &\n\nexit\n";

    #[test]
    fn theme_script_that_stops_every_conky() {
        assert!(kills_all_conky(ADHARA_START));
        for s in [
            "pkill conky",
            "sudo killall -9 conky",
            "pkill -x conky &",
            "pkill -f 'conky'",
            "x; killall \"conky\"",
            "sudo -u root killall conky",
            "pkexec killall conky",
            "/usr/bin/pkexec --user root pkill -x conky",
            "doas -n pkill conky",
            "sudo -- killall conky",
        ] {
            assert!(kills_all_conky(s), "{s}");
        }
        for s in [
            "pkill -f \"conky -c $config\"",
            "# killall conky",
            "killall cava",
            "echo killall",
            "sudo -u conky true",
            "pkexec cp conky /usr/bin",
        ] {
            assert!(!kills_all_conky(s), "{s}");
        }
    }

    /// The guard really skips `killall conky` and passes other calls on.
    #[test]
    fn guard_skips_stopping_every_conky() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("rexon-conky-guard-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (guard, bin) = (d.join("guard"), d.join("bin"));
        std::fs::create_dir_all(&guard).unwrap();
        std::fs::create_dir_all(&bin).unwrap();
        let exe = |p: &std::path::Path, t: &str| {
            std::fs::write(p, t).unwrap();
            std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        for prog in ["killall", "pkill"] {
            exe(&guard.join(prog), &guard_script(prog));
            exe(
                &bin.join(prog),
                &format!("#!/bin/sh\necho real-{prog} \"$@\"\n"),
            );
        }
        let path = format!("{}:{}:/usr/bin:/bin", guard.display(), bin.display());
        let run = |prog: &str, args: &[&str]| {
            let out = std::process::Command::new(guard.join(prog))
                .args(args)
                .env("PATH", &path)
                .output()
                .unwrap();
            (
                out.status.success(),
                String::from_utf8_lossy(&out.stdout).trim().to_string(),
            )
        };
        assert_eq!(run("killall", &["conky"]), (true, String::new()));
        assert_eq!(run("pkill", &["-f", "conky"]), (true, String::new()));
        assert_eq!(
            run("pkill", &["-f", "conky -c /w/a.conf"]),
            (true, "real-pkill -f conky -c /w/a.conf".to_string())
        );
        assert_eq!(
            run("killall", &["cava"]),
            (true, "real-killall cava".to_string())
        );
        // `sudo killall conky` does not reach the `killall` guard (sudo has its
        // own PATH): the guard of `sudo`/`pkexec`/`doas` skips it.
        for prog in ["sudo", "pkexec", "doas"] {
            exe(&guard.join(prog), &guard_script(prog));
            exe(
                &bin.join(prog),
                &format!("#!/bin/sh\necho real-{prog} \"$@\"\n"),
            );
        }
        assert_eq!(run("sudo", &["killall", "conky"]), (true, String::new()));
        assert_eq!(
            run("sudo", &["-u", "root", "-n", "pkill", "-x", "conky"]),
            (true, String::new())
        );
        assert_eq!(
            run("pkexec", &["--user", "root", "/usr/bin/killall", "conky"]),
            (true, String::new())
        );
        assert_eq!(run("doas", &["pkill", "conky"]), (true, String::new()));
        assert_eq!(
            run("sudo", &["-u", "conky", "systemctl", "restart", "x"]),
            (true, "real-sudo -u conky systemctl restart x".to_string())
        );
        assert_eq!(
            run("sudo", &["killall", "cava"]),
            (true, "real-sudo killall cava".to_string())
        );
        assert_eq!(
            run("pkexec", &["pkill", "-f", "conky -c /w/a.conf"]),
            (true, "real-pkexec pkill -f conky -c /w/a.conf".to_string())
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn texts_name_desktops_and_programs() {
        let f = vec![
            ("nautilus".to_string(), "gnome"),
            ("geary".to_string(), "gnome"),
            ("dolphin".to_string(), "kde"),
        ];
        assert_eq!(grouped(&f), "GNOME (nautilus, geary), KDE Plasma (dolphin)");
        let (_, text, buttons) = question("Ridge", &f, "mate");
        assert!(
            text.contains("Ridge")
                && text.contains("GNOME (nautilus, geary)")
                && text.contains("MATE"),
            "{text}"
        );
        assert!(buttons[0].contains("MATE"));
        assert!(as_is_note(&f).unwrap().contains("GNOME (nautilus, geary)"));
        assert_eq!(as_is_note(&[]), None);
    }
}
