//! "Start at login" for a Conky widget: delay, environment, compositors.
//!
//! WHY. A widget started in the very first second after login ends up under
//! the panel or is drawn without a background: the panel and the wallpaper
//! are not up yet (a complaint from users of conky manager programs, which
//! default to a 20 s delay). A person with two desktop environments wants the
//! widget in only one of them. And bare compositors (sway, Hyprland without
//! uwsm, river, labwc, Wayfire, niri without `niri-session`) do not run
//! `~/.config/autostart` entries at all — the checkbox was on, yet the widget
//! did not appear at login.
//!
//! How it works:
//! * the record runs `sh <launch script> <arguments>`; the script is a file
//!   in `<data>/autostart-helpers/rexon-conky-<key>.sh`
//!   ([`crate::ext_manager::ConkyEntry`]): no `sh -c` and no `$` in `Exec=`,
//!   which `systemd-xdg-autostart-generator` mangles. The record passes
//!   `desktop-file-validate` and works without Rexon;
//! * the delay is a `sleep N` in the launch script: not every environment
//!   honors the `X-GNOME-Autostart-Delay` key;
//! * "only in this environment" is `OnlyShowIn=` with names from
//!   `XDG_CURRENT_DESKTOP`; a name the specification does not register
//!   (`sway`, `niri`, `wlroots`…) is written `X-<name>` ([`only_show_in_value`]):
//!   valid, and no XDG runner starts the record there — the compositor line
//!   does, without the start-once helper;
//! * compositors use Rexon's common path ([`crate::compositor_autostart`]):
//!   a managed block in the compositor's native config that runs the SAME
//!   command as the record — through the start-once helper where XDG
//!   autostart may start the record too (uwsm, `niri-session`, sway-systemd),
//!   so the widget starts once. The line is written to a config when "Start
//!   at login" is clicked, and ONLY to the config of the current session's
//!   compositor (Wehrwolfmann's decision, 23.10.2026): no new line appears in
//!   the configs of other installed compositors, and in full desktop
//!   environments (KDE, MATE, Cinnamon…) in none of them. A line left there
//!   by earlier enabling is only refreshed together with the entry.
//!   Disabling and removing take the line and the script out everywhere. If
//!   it could not be placed, the person is told what to insert by hand and
//!   where.
//!
//! The entry's settings are stored in the entry itself ([`options_of`]):
//! rewriting the entry (switching to the overlay, updating the old form) does
//! not lose them.

use crate::compositor_autostart::{self as ca, Compositor, CurrentSession, SessionEnv};
use crate::de_apply::Ctx;
use crate::i18n::{tr, trf};

/// The entry key holding the delay in seconds.
pub const DELAY_KEY: &str = "X-Rexon-Conky-Delay";

/// The delay of a new autostart: the panel and the wallpaper have time to come up.
pub const DEFAULT_DELAY: u32 = 10;

/// The largest delay that can be chosen.
pub const MAX_DELAY: u32 = 600;

/// Autostart entry settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Options {
    /// Seconds before start.
    pub delay: u32,
    /// `OnlyShowIn=`; empty means in all environments.
    pub only_in: Vec<String>,
}

/// The `OnlyShowIn=` value for "only here" `names` (`None` — all desktops):
/// registered names as they are, the others as `X-<name>`.
pub fn only_show_in_value(names: &[String]) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let mut out = String::new();
    for n in names {
        if ca::is_registered_desktop(n) {
            out.push_str(n);
        } else {
            out.push_str("X-");
            out.push_str(n);
        }
        out.push(';');
    }
    Some(out)
}

/// The settings stored in entry `text`. The delay comes from [`DELAY_KEY`], and
/// for an entry without that key, from the `sleep N &&` of the launch line.
/// `X-<name>` in `OnlyShowIn=` is read back as `<name>` when `<name>` itself
/// is not registered (`X-sway` → `sway`; `X-Cinnamon` stays).
pub fn options_of(text: &str) -> Options {
    let value = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)).map(str::trim);
    let delay = value(&format!("{DELAY_KEY}="))
        .and_then(|v| v.parse().ok())
        .or_else(|| {
            let exec = value("Exec=")?;
            let at = exec.find("sleep ")? + 6;
            exec[at..]
                .split(|c: char| !c.is_ascii_digit())
                .next()?
                .parse()
                .ok()
        })
        .unwrap_or(0);
    let only_in = value("OnlyShowIn=")
        .map(|v| {
            v.split(';')
                .filter(|s| !s.is_empty())
                .map(|n| match n.strip_prefix("X-") {
                    Some(bare) if !bare.is_empty() && !ca::is_registered_desktop(bare) => {
                        bare.to_string()
                    }
                    _ => n.to_string(),
                })
                .collect()
        })
        .unwrap_or_default();
    Options {
        delay: delay.min(MAX_DELAY),
        only_in,
    }
}

/// The block tag in compositor configs, derived from part of the autostart
/// file name (`rexon-conky-<key>.desktop`). The tag goes into a comment and
/// into a Wayfire key, so characters outside `[A-Za-z0-9_-]` are replaced by
/// a fingerprint.
pub fn compositor_id(key: &str) -> String {
    if !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return format!("conky-{key}");
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in key.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("conky-{h:016x}")
}

/// The record's file name without `.desktop`: `rexon-conky-<key>`.
pub fn desktop_id(key: &str) -> String {
    format!("rexon-conky-{key}")
}

/// The launch script of entry `key`: `<data>/autostart-helpers/rexon-conky-<key>.sh`.
pub fn script_path(env: &SessionEnv, key: &str) -> String {
    format!("{}/{}.sh", ca::helpers_dir(env), desktop_id(key))
}

/// Whether `arg` can stand in `Exec=` as it is: no character that the
/// Desktop Entry spec makes us escape inside quotes (`"`, `` ` ``, `$`, `\`)
/// and no `%`. Escapes are what `systemd-xdg-autostart-generator` gets wrong.
fn plain_in_exec(arg: &str) -> bool {
    !arg.contains(['"', '`', '$', '\\', '%'])
}

/// The `Exec=` value and the launch script for `body` (a `sh -c` script that
/// sees `args` as `$0`, `$1`…) kept in `script_path`. The arguments go in
/// `Exec=` (readers find the widget's file there); when one of them cannot
/// stand there unescaped, all of them go into the script instead.
pub fn exec_and_script(
    script_path: &str,
    title: &str,
    body: &str,
    args: &[String],
) -> (String, String) {
    use crate::installer::desktop_exec_arg;
    let mut exec = format!("sh {}", desktop_exec_arg(script_path));
    if args.iter().all(|a| plain_in_exec(a)) {
        for a in args {
            exec.push(' ');
            exec.push_str(&desktop_exec_arg(a));
        }
        (exec, launch_script(title, body, &[]))
    } else {
        (exec, launch_script(title, body, args))
    }
}

/// The launch script's text: `body` is a `sh -c` script (it sees the
/// arguments as `$0`, `$1`…, as the inline `Exec=sh -c` did before);
/// `baked` — the arguments written into the script (empty: those of the
/// command line).
pub fn launch_script(title: &str, body: &str, baked: &[String]) -> String {
    let args = if baked.is_empty() {
        "\"$@\"".to_string()
    } else {
        ca::shell_command(baked)
    };
    format!(
        "#!/bin/sh\n\
         # Starts the Conky widget \"{title}\" at login: the autostart record\n\
         # and the window manager's startup line both run this file.\n\
         exec sh -c {} {args}\n",
        ca::shell_quote(body)
    )
}

/// Shell words in the form [`ca::shell_command`] writes them; `None` for
/// anything else.
fn shell_words(line: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_word = false;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            ' ' => {
                if in_word {
                    out.push(std::mem::take(&mut cur));
                    in_word = false;
                }
            }
            '\'' => {
                in_word = true;
                loop {
                    match chars.next()? {
                        '\'' => break,
                        c => cur.push(c),
                    }
                }
            }
            '\\' => {
                in_word = true;
                cur.push(chars.next()?);
            }
            '"' | '$' | '`' => return None,
            c => {
                in_word = true;
                cur.push(c);
            }
        }
    }
    if in_word {
        out.push(cur);
    }
    Some(out)
}

/// The widget arguments of a record (`$0`, `$1`… of its launch script): from
/// `Exec=` after the script, or, if they are written into the script
/// ([`exec_and_script`]), from the script text `script`.
pub fn widget_args(desktop: &str, script: Option<&str>) -> Vec<String> {
    let argv = ca::desktop_argv(desktop).unwrap_or_default();
    if argv.len() > 2 && argv[0] == "sh" && argv[1] != "-c" {
        return argv[2..].to_vec();
    }
    // The old inline kind: `sh -c "<script>" <args>`.
    if let Some((_, _, args)) = inline_form(desktop) {
        return args;
    }
    script
        .and_then(|t| {
            let line = t.lines().rev().find(|l| l.starts_with("exec sh -c "))?;
            if line.ends_with(" \"$@\"") {
                return None;
            }
            let words = shell_words(line)?;
            Some(words.get(4..)?.to_vec())
        })
        .unwrap_or_default()
}

/// The `PATH=` line of a launch script (`None` — none): the folders put
/// first in `PATH` ([`crate::conky_foreign::launch_dirs`]).
const PATH_LINE: &str = "PATH=";

/// `script` with `dirs` first in `PATH` (at login: the session's own `PATH`
/// follows). An existing `PATH=` line is replaced; empty `dirs` removes it.
pub fn with_path_dirs(script: &str, dirs: &str) -> String {
    let mut out = String::with_capacity(script.len() + dirs.len() + 32);
    let mut placed = dirs.is_empty();
    for line in script.split_inclusive('\n') {
        if line.starts_with(PATH_LINE) || line == "export PATH\n" {
            continue;
        }
        if !placed && line.starts_with("exec ") {
            out.push_str(&format!(
                "{PATH_LINE}{}:\"$PATH\"\nexport PATH\n",
                ca::shell_quote(dirs)
            ));
            placed = true;
        }
        out.push_str(line);
    }
    out
}

/// The folders a launch script puts first in `PATH` ([`with_path_dirs`]).
pub fn path_dirs_of(script: &str) -> Option<String> {
    let line = script.lines().find(|l| l.starts_with(PATH_LINE))?;
    let v = line[PATH_LINE.len()..].strip_suffix(":\"$PATH\"")?;
    let v = v
        .strip_prefix('\'')
        .and_then(|x| x.strip_suffix('\''))
        .map(|x| x.replace("'\\''", "'"))
        .unwrap_or_else(|| v.to_string());
    Some(v)
}

/// Environment names for "only here": `XDG_CURRENT_DESKTOP`, or for a
/// compositor without it, its names. Empty means the session was not recognized.
pub fn current_names(env: &SessionEnv) -> Vec<String> {
    if !env.current_desktop.is_empty() {
        return env.current_desktop.clone();
    }
    match ca::current_session(env) {
        CurrentSession::Compositor(c) => c.desktop_names().iter().map(|s| s.to_string()).collect(),
        _ => Vec::new(),
    }
}

/// The environment for editing compositor configs. Only for this process's
/// home directory: a foreign tree (comparison runs) has no compositors, and
/// configs are not touched.
pub fn session_env(ctx: &Ctx) -> SessionEnv {
    let own = std::env::var("HOME")
        .ok()
        .is_some_and(|h| h.trim_end_matches('/') == ctx.home.trim_end_matches('/'));
    if own {
        return SessionEnv::live();
    }
    SessionEnv {
        home: ctx.home.clone(),
        config_home: ctx.config(""),
        ..Default::default()
    }
}

/// The result of building the entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    /// The final entry text.
    pub desktop: String,
    /// Where the launch script goes and its text ([`write`] puts both).
    pub script_path: String,
    pub script: String,
    /// Why the widget will not start at login in the CURRENT session (a compositor
    /// whose config the line could not be written to); `None` means it will start.
    pub refusal: Option<String>,
    /// The compositor configs where the line was written.
    pub configs: Vec<String>,
}

/// Write the launch script, then the record (a record must never name a
/// script that is not there). `false` — a write failed.
pub fn write(io: &dyn crate::animations::LookIo, record_path: &str, built: &Built) -> bool {
    io.write(&built.script_path, &built.script) && io.write(record_path, &built.desktop)
}

/// Builds the autostart entry `key` and places (or removes) the compositor
/// lines. Writing it to disk is up to [`write`]. `xwayland` is the
/// launch file via XWayland ([`crate::conky_overlay::autostart_xwayland`]).
pub fn build(
    env: &SessionEnv,
    key: &str,
    title: &str,
    conf: &str,
    launch: Option<&str>,
    xwayland: Option<&str>,
    opts: &Options,
) -> Built {
    let entry = crate::ext_manager::conky_desktop_entry_with(
        title,
        conf,
        launch,
        xwayland,
        opts,
        &script_path(env, key),
    );
    build_entry(env, key, entry, opts)
}

/// [`build`] for a theme that starts with its own `start.sh`
/// (`conky_theme::ScriptLaunch`): at login the same script runs, from the
/// theme folder and with its process tag. `main_conf` is the main settings
/// file (it decides whether the widget needs X11).
pub fn build_script(
    env: &SessionEnv,
    key: &str,
    title: &str,
    plan: &crate::conky_theme::ScriptLaunch,
    main_conf: Option<&str>,
    opts: &Options,
) -> Built {
    let session = crate::conky_overlay::xwayland_shell(
        main_conf.is_some_and(crate::conky_overlay::widget_needs_x11),
        None,
    );
    let args = [&plan.script, &plan.dir, &plan.argv[0]]
        .map(|a| a.to_string())
        .to_vec();
    let entry = crate::ext_manager::conky_desktop_entry_exec(
        title,
        &plan.dir,
        &format!("{session}{}", crate::conky_theme::AUTOSTART_SCRIPT),
        &args,
        opts,
        &script_path(env, key),
    );
    build_entry(env, key, entry, opts)
}

/// The part shared by [`build`] and [`build_script`]: compositor lines for the
/// finished entry — the same command as its `Exec=`.
fn build_entry(
    env: &SessionEnv,
    key: &str,
    entry: crate::ext_manager::ConkyEntry,
    opts: &Options,
) -> Built {
    let id = compositor_id(key);
    // The line is placed only in the config of the CURRENT session's compositor
    // ([`ca::Scope::Current`]); in the configs of the others, only a line already
    // there from earlier enabling is refreshed, so that it does not call the old one.
    // "Only here": the line has no place in compositors outside the list.
    let wanted = |c: Compositor| {
        opts.only_in.is_empty()
            || c.desktop_names()
                .iter()
                .any(|n| opts.only_in.iter().any(|o| o == n))
    };
    for c in ca::compositors_with_block(env, &id) {
        if !wanted(c) {
            ca::remove_from(env, c, &id);
        }
    }
    let current = match ca::current_session(env) {
        CurrentSession::Compositor(c) => Some(c),
        _ => None,
    };
    // The current session does not need the line — do not add a new one.
    let scope = if current.is_some_and(|c| !wanted(c)) {
        ca::Scope::Present
    } else {
        ca::Scope::Current
    };
    // The record stays plain; where XDG autostart may run it too, the line
    // goes through the start-once helper (`compositor_autostart`, "Start once").
    let m = ca::mirror_desktop_as(env, &id, &desktop_id(key), &entry.desktop, scope);
    let configs = m
        .report
        .outcomes
        .iter()
        .filter(|o| o.result.is_ok() && o.line != ca::LineKind::Skipped)
        .map(|o| o.path.clone())
        .collect();
    Built {
        refusal: m.report.current_refusal(env),
        desktop: m.desktop,
        script_path: entry.script_path,
        script: entry.script,
        configs,
    }
}

/// The old inline form `Exec=[env PATH=…] sh -c "<script>" <args…>`: its
/// `(PATH value, script, args)`.
fn inline_form(desktop: &str) -> Option<(Option<String>, String, Vec<String>)> {
    let argv = ca::desktop_argv(desktop)?;
    let (path, rest) = match argv.first().map(String::as_str) {
        Some("env") => {
            let p = argv.get(1)?.strip_prefix("PATH=")?.to_string();
            (Some(p), &argv[2..])
        }
        _ => (None, &argv[..]),
    };
    if rest.len() < 3 || rest[0] != "sh" || rest[1] != "-c" {
        return None;
    }
    Some((path, rest[2].clone(), rest[3..].to_vec()))
}

/// One record rewritten to today's form ([`migrate_records_live`]):
/// `(record, launch script)` — `None` for the script when the record already
/// runs one. `None` — nothing to change.
pub fn migrated_record(
    env: &SessionEnv,
    key: &str,
    text: &str,
) -> Option<(String, Option<String>)> {
    let mut script = None;
    let mut out = String::with_capacity(text.len());
    let inline = inline_form(text);
    let title = text
        .lines()
        .find_map(|l| l.strip_prefix("Name="))
        .map(|n| n.trim_start_matches("Conky — ").to_string())
        .unwrap_or_else(|| key.to_string());
    let mut in_main = false;
    for line in text.split_inclusive('\n') {
        let t = line.trim_end_matches(['\n', '\r']);
        if t.starts_with('[') {
            in_main = t == "[Desktop Entry]";
        }
        if in_main {
            if let (Some(_), Some((path, body, args))) = (t.strip_prefix("Exec="), &inline) {
                let (exec, mut s) = exec_and_script(&script_path(env, key), &title, body, args);
                if let Some(p) = path {
                    s = with_path_dirs(&s, p);
                }
                script = Some(s);
                out.push_str(&format!("Exec={exec}\n"));
                continue;
            }
            if t.starts_with("OnlyShowIn=") {
                let o = options_of(t);
                if let Some(v) = only_show_in_value(&o.only_in) {
                    out.push_str(&format!("OnlyShowIn={v}\n"));
                }
                continue;
            }
        }
        out.push_str(line);
    }
    let out = ca::without_unregistered_not_show_in(&out);
    (out != text).then_some((out, script))
}

/// Rewrites the Conky autostart records of this home by today's rules (the
/// start-once scheme of 09.12.2026): the inline `sh -c` script moves into the
/// launch script file, `NotShowIn=` with compositor names goes, unregistered
/// "only here" names become `X-<name>`, and the compositor lines already in
/// place are rewritten to run the record's command through the start-once
/// helper. The script's text is kept as it was — no widget context is
/// needed. Returns the records that changed.
pub fn migrate_records_live() -> Vec<String> {
    migrate_records(&SessionEnv::live())
}

/// [`migrate_records_live`] for `env`.
pub fn migrate_records(env: &SessionEnv) -> Vec<String> {
    let dir = format!("{}/autostart", env.config_home);
    let mut changed = Vec::new();
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return changed;
    };
    let mut names: Vec<String> = rd
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    for name in names {
        let path = format!("{dir}/{name}");
        let Some(key) = key_of_path(&path).map(str::to_string) else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Some((record, script)) = migrated_record(env, &key, &text) else {
            continue;
        };
        if let Some(s) = &script {
            let file = script_path(env, &key);
            if let Some(parent) = std::path::Path::new(&file).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if crate::utils::atomic_write(&file, s).is_err() {
                continue;
            }
        }
        if crate::utils::atomic_write(&path, &record).is_err() {
            continue;
        }
        changed.push(path);
        let id = compositor_id(&key);
        if !ca::compositors_with_block(env, &id).is_empty() {
            ca::mirror_desktop_as(env, &id, &desktop_id(&key), &record, ca::Scope::Present);
        }
    }
    changed.extend(remove_orphan_lines(env));
    changed
}

/// Removes the compositor lines of Conky widgets whose autostart record is
/// gone (removing a widget extension deletes the record and the launch script,
/// but not the lines — they would run a missing script at every login).
/// Returns the configs that changed.
pub fn remove_orphan_lines(env: &SessionEnv) -> Vec<String> {
    let dir = format!("{}/autostart", env.config_home);
    let live: std::collections::HashSet<String> = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .filter_map(|n| key_of_path(&n).map(compositor_id))
                .collect()
        })
        .unwrap_or_default();
    let mut out = Vec::new();
    for id in ca::block_ids(env) {
        if id.starts_with("conky-") && !live.contains(&id) {
            for (p, r) in ca::remove_everywhere(env, &id) {
                if r.is_ok() {
                    out.push(p);
                }
            }
        }
    }
    out
}

/// Removes the compositor lines and the launch script of entry `key`.
pub fn remove(env: &SessionEnv, key: &str) {
    ca::remove_everywhere(env, &compositor_id(key));
    let _ = std::fs::remove_file(script_path(env, key));
}

/// Part of the file name from the entry path (`…/rexon-conky-<key>.desktop`).
pub fn key_of_path(path: &str) -> Option<&str> {
    path.rsplit('/')
        .next()?
        .strip_prefix("rexon-conky-")?
        .strip_suffix(".desktop")
}

/// Labels of the autostart settings for the card.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Texts {
    pub delay: String,
    pub delay_tooltip: String,
    pub only_here: String,
    pub only_here_tooltip: String,
}

pub fn texts(names: &[String]) -> Texts {
    let here = names.first().cloned().unwrap_or_default();
    Texts {
        delay: tr("Wait before starting, seconds"),
        delay_tooltip: tr("Gives the panel and the wallpaper time to appear, so the widget doesn't end up under the panel."),
        // TRANSLATORS: %1 is a desktop name (KDE, MATE, sway…).
        only_here: trf("Only in %1", &[&here]),
        only_here_tooltip: tr("Don't start this widget when you log in to other desktops."),
    }
}

/// What the card shows under the "Start at login" switch.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct View {
    pub on: bool,
    pub delay: u32,
    pub only_here: bool,
    /// Whether it can be restricted to an environment (the session is recognized).
    pub can_limit: bool,
    pub max_delay: u32,
    pub t: Texts,
}

pub fn view(text: Option<&str>, env: &SessionEnv) -> View {
    let names = current_names(env);
    let opts = text.map(options_of).unwrap_or(Options {
        delay: DEFAULT_DELAY,
        only_in: Vec::new(),
    });
    View {
        on: text.is_some(),
        delay: opts.delay,
        only_here: !opts.only_in.is_empty(),
        can_limit: !names.is_empty(),
        max_delay: MAX_DELAY,
        t: texts(&names),
    }
}

/// Autostart settings of widget `id` for the card.
pub fn widget_view(io: &dyn crate::animations::LookIo, ctx: &Ctx, id: &str) -> View {
    let text = io.read(&crate::de_apply::conky_autostart_path(ctx, id));
    view(text.as_deref(), &session_env(ctx))
}

/// Changes the delay and "only here" of an enabled autostart.
/// Returns `(succeeded, message)`.
pub fn set_widget(
    io: &dyn crate::animations::LookIo,
    ctx: &Ctx,
    id: &str,
    delay: u32,
    only_here: bool,
) -> (bool, String) {
    let env = session_env(ctx);
    let only_in = if only_here {
        current_names(&env)
    } else {
        Vec::new()
    };
    let opts = Options {
        delay: delay.min(MAX_DELAY),
        only_in,
    };
    crate::de_apply::set_conky_autostart_options(io, ctx, id, &opts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_survive_in_the_entry() {
        let opts = Options {
            delay: 25,
            only_in: vec!["MATE".into()],
        };
        let e = crate::ext_manager::conky_desktop_entry_with(
            "w",
            "/h/w/c.conf",
            None,
            None,
            &opts,
            "/s/x.sh",
        );
        assert_eq!(options_of(&e.desktop), opts);
        let plain = crate::ext_manager::conky_desktop_entry("w", "/h/w/c.conf", "/s/x.sh");
        assert_eq!(options_of(&plain.desktop), Options::default());
        // An entry without the key: the delay comes from the launch line.
        assert_eq!(options_of("Exec=sh -c \"sleep 7 && cd x\" a\n").delay, 7);
        // Unregistered names go as `X-<name>` and come back.
        let here = Options {
            delay: 0,
            only_in: vec!["sway".into(), "wlroots".into()],
        };
        let e = crate::ext_manager::conky_desktop_entry_with(
            "w",
            "/h/w/c.conf",
            None,
            None,
            &here,
            "/s/x.sh",
        );
        assert!(
            e.desktop.contains("\nOnlyShowIn=X-sway;X-wlroots;\n"),
            "{}",
            e.desktop
        );
        assert_eq!(options_of(&e.desktop), here);
        let cin = Options {
            delay: 0,
            only_in: vec!["X-Cinnamon".into()],
        };
        let e = crate::ext_manager::conky_desktop_entry_with(
            "w",
            "/h/w/c.conf",
            None,
            None,
            &cin,
            "/s/x.sh",
        );
        assert!(e.desktop.contains("\nOnlyShowIn=X-Cinnamon;\n"));
        assert_eq!(options_of(&e.desktop), cin);
    }

    #[test]
    fn args_in_exec_or_in_the_script() {
        let s = |v: &str| v.to_string();
        for args in [
            vec![s("/h/w x/c.conf")],
            vec![s("/s/o.conf"), s("/h/it's \"my\" $w/c.conf")],
            vec![s("/h/100%/c.conf"), s("a\\b`c")],
        ] {
            let (exec, script) =
                exec_and_script("/d/rexon-conky-w.sh", "w", "exec conky -c \"$0\"", &args);
            assert!(
                !exec.contains('$') && !exec.contains('\\') && !exec.contains('%'),
                "{exec}"
            );
            let desktop = format!("[Desktop Entry]\nExec={exec}\n");
            assert_eq!(
                widget_args(&desktop, Some(&script)),
                args,
                "{exec}\n{script}"
            );
        }
        // The old inline kind.
        assert_eq!(
            widget_args("[Desktop Entry]\nExec=sh -c \"x\" /a \"/b c\"\n", None),
            [s("/a"), s("/b c")]
        );
    }

    #[test]
    fn path_dirs_round_trip() {
        let s = launch_script("w", "exec conky", &[]);
        let p = with_path_dirs(&s, "/h/it's/shims");
        assert_eq!(path_dirs_of(&p).as_deref(), Some("/h/it's/shims"));
        assert_eq!(with_path_dirs(&p, "/a"), with_path_dirs(&s, "/a"));
        assert_eq!(with_path_dirs(&p, ""), s);
        assert_eq!(path_dirs_of(&s), None);
    }

    #[test]
    fn compositor_ids_are_safe() {
        assert_eq!(compositor_id("Jhalak"), "conky-Jhalak");
        let odd = compositor_id("Мой виджет");
        assert!(
            odd.starts_with("conky-") && odd[6..].chars().all(|c| c.is_ascii_hexdigit()),
            "{odd}"
        );
        assert_eq!(
            key_of_path("/h/.config/autostart/rexon-conky-a b.desktop"),
            Some("a b")
        );
    }
}
