//! Conky widgets that come as an installation package: the widget is a
//! template, and the author's `install.sh` turns it into a working widget.
//!
//! WHY. Some store widgets cannot be started as they are. Their settings and
//! Lua files hold blanks (`lua_load = '@CONFIG_DIR@/panel.lua'`), helper
//! programs lie in `files/bin/` and are expected in `~/.local/bin`, and the
//! author's installer fills the blanks with `sed`, copies the files into
//! place and writes its own autostart entry. Started as is, such a widget
//! fails ("lua script '@CONFIG_DIR@/panel.lua' not found", then
//! "attempt to call a nil value" on every redraw).
//!
//! Rexon never runs third-party install scripts. Instead it reads the
//! script and does the part it understands itself, in a predictable way,
//! inside the widget's OWN folder:
//! * `install`/`cp`/`ln -s` of a package file: nothing is copied anywhere.
//!   The destination is remembered as "this file of the package", and the
//!   destination folder (`~/.config/conky/<name>`, `~/.local/bin`) as "this
//!   folder of the package";
//! * `sed -e "s|@X@|${var}|g" src > dest` (also `sed -i` on a copied file):
//!   the blank is filled in the package file itself, and a path value points
//!   into the package (`${config_dir}` → `<widget>/files/config`);
//! * `install -m 0755`, `chmod +x`: the execute bit on the package file;
//! * paths to the install destinations written into the package's scripts
//!   (`$HOME/.local/bin/tool`, `Path.home() / ".local/bin/tool"`) are pointed
//!   at the package files;
//! * the launcher the installer puts into autostart (`Exec=@LAUNCHER@`) becomes
//!   the widget's start script (`start.sh`, written by Rexon and marked as
//!   such): the widget starts the way its author meant it to, with its helper
//!   processes ([`crate::conky_theme`] starts and stops such themes as a whole).
//!
//! Nothing is written outside the widget folder: `~/.local/bin`, the
//! author's autostart entry and system folders are not touched. Programs the
//! script checks for (`command -v gdbus`, `python3 -c "import Xlib"`) are
//! reported to the widget health check ([`requirements`]) and installed the
//! usual Rexon way (repositories, the password window). What the script does
//! and Rexon does not understand (downloads, services, other scripts) is not
//! done: the start result says so ([`start_notes`]).

use crate::animations::LookIo;
use crate::de_apply::Ctx;
use crate::i18n::{tr, trf};

/// Installer names at the root of the widget folder, in order of preference.
pub const INSTALLER_NAMES: &[&str] = &["install.sh", "setup.sh", "installer.sh", "install"];

/// The first line after `#!` in the start script Rexon writes itself: a
/// script with it is ours and may be rewritten; any other `start.sh` is the
/// author's and is never touched.
pub const LAUNCHER_MARK: &str = "# Written by Rexon from the widget's install script.";

/// Anything larger is not an install script.
const SCRIPT_MAX_BYTES: usize = 256 * 1024;
/// Text files larger than this are not edited.
const TEXT_MAX_BYTES: u64 = 1 << 20;
/// How many entries of the widget folder are looked at, at most.
const MAX_FILES: usize = 4000;

/// The home folder inside evaluated values.
const HOME: char = '\u{1}';
/// The package folder (where the install script lies) inside evaluated values.
const PKG: char = '\u{2}';

// ════════════════════════════════════════════════════════════════════════════
//  Reading the install script
// ════════════════════════════════════════════════════════════════════════════

/// A place named by the script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loc {
    /// Relative to the home folder (`~/.local/bin/x` → `.local/bin/x`).
    Home(String),
    /// Relative to the package folder (`files/bin/x`; empty is the folder itself).
    Pkg(String),
    /// Any other absolute path (`/usr/share/fonts`).
    System(String),
}

/// One action of the script Rexon can repeat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// A package file or folder goes to `dest` (`install`, `cp`, `ln -s`).
    /// `contents`: the folder's contents go into `dest` (`cp -r dir/. dest`).
    Copy { src: Loc, dest: Loc, contents: bool },
    /// Blanks filled in `src` (`sed s|from|to|g`); `dest` is where the result
    /// goes, `None` for `sed -i`. `to` is an evaluated value (paths with the
    /// home and package marks).
    Fill {
        src: Loc,
        dest: Option<Loc>,
        subs: Vec<(String, String)>,
    },
    /// Execute bits for `target` (`install -m 0755`, `chmod +x`).
    Exec { target: Loc },
}

/// What the script does that Rexon does not repeat — for the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Skipped {
    /// Downloads from the Internet (`curl`, `wget`, `git`).
    Download(String),
    /// Installs programs with a package manager Rexon could not match
    /// (`apt install foo`), or Python modules with `pip`.
    Packages(Vec<String>),
    /// A background service or a scheduled task (`systemctl`, `crontab`).
    Service(String),
    /// Builds a program (`make`, `gcc`, `cargo`).
    Build(String),
    /// Runs another script or program of its own (`python3 setup.py`).
    Runs(String),
    /// Changes desktop settings (`gsettings`, `dconf`, `kwriteconfig6`).
    Settings(String),
    /// Copies into system folders (`sudo cp x /usr/share/...`).
    SystemFiles(String),
    /// Fills a blank with a value Rexon cannot work out.
    Blank(String),
    /// Writes a file from the script's own text (`cat > f <<EOF`).
    WritesFile(String),
    /// Asks the person questions (`read`); Rexon takes the default answers.
    Questions,
    /// Any other command.
    Other(String),
}

/// The install script as Rexon understands it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Script {
    pub actions: Vec<Action>,
    /// Programs the script checks for (`command -v X`, `which X`).
    pub programs: Vec<String>,
    /// Python modules it checks for (`python3 -c "import Xlib"`, `pip install`).
    pub modules: Vec<String>,
    /// Packages it installs with a package manager (`apt install …`).
    pub packages: Vec<String>,
    /// What Rexon does not repeat.
    pub skipped: Vec<Skipped>,
}

/// A piece of a shell word.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Lit(String),
    /// `~` at the start of an unquoted word.
    Tilde,
    /// `$NAME`, `${NAME}`, `${NAME:-default}`: the name and the default text.
    Var(String, Option<String>),
    /// `${…}` with an operator Rexon does not evaluate (`${x%/*}`).
    Opaque,
    /// `$(…)` or `` `…` ``: the command text.
    Cmd(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Word(Vec<Part>),
    /// `;`, `&&`, `||`, `|`, `&`, `(`, `)`, `>`, `>>`, `<`, `<<`, `2>`…
    Op(String),
}

/// The `Env` key prefix of a function defined by the script.
const FUNCTION_KEY: char = '\u{0}';

/// Variable values while reading the script: `None` means "set to something
/// Rexon cannot evaluate".
type Env = std::collections::HashMap<String, Option<String>>;

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Splits a logical line into words and operators. Returns the tokens and,
/// for a here-document (`<<EOF`), its end word.
fn tokenize(line: &str) -> (Vec<Tok>, Option<String>) {
    let chars: Vec<char> = line.chars().collect();
    let mut toks: Vec<Tok> = Vec::new();
    let mut parts: Vec<Part> = Vec::new();
    let mut lit = String::new();
    let mut in_word = false;
    let mut heredoc: Option<String> = None;
    let mut want_heredoc = false;
    let mut i = 0;
    fn flush_lit(lit: &mut String, parts: &mut Vec<Part>) {
        if !lit.is_empty() {
            parts.push(Part::Lit(std::mem::take(lit)));
        }
    }
    let end_word = |lit: &mut String,
                    parts: &mut Vec<Part>,
                    toks: &mut Vec<Tok>,
                    in_word: &mut bool,
                    want: &mut bool,
                    heredoc: &mut Option<String>| {
        flush_lit(lit, parts);
        if *in_word {
            let w = std::mem::take(parts);
            if *want {
                let text: String = w
                    .iter()
                    .map(|p| if let Part::Lit(s) = p { s.as_str() } else { "" })
                    .collect();
                *heredoc = Some(text);
                *want = false;
            }
            toks.push(Tok::Word(w));
        }
        *in_word = false;
    };
    // `$…` at position `i` (after the `$`); pushes a part, returns the new position.
    fn dollar(chars: &[char], mut i: usize, parts: &mut Vec<Part>) -> usize {
        match chars.get(i) {
            Some('{') => {
                let start = i + 1;
                let mut depth = 1;
                i += 1;
                while i < chars.len() && depth > 0 {
                    match chars[i] {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        _ => {}
                    }
                    i += 1;
                }
                let inner: String = chars[start..i.saturating_sub(1).max(start)]
                    .iter()
                    .collect();
                let name: String = inner.chars().take_while(|c| is_name_char(*c)).collect();
                let rest = &inner[name.len()..];
                if name.is_empty() {
                    parts.push(Part::Opaque);
                } else if rest.is_empty() {
                    parts.push(Part::Var(name, None));
                } else if let Some(d) = ["-", ":-", "=", ":="]
                    .iter()
                    .find_map(|op| rest.strip_prefix(op))
                {
                    parts.push(Part::Var(name, Some(d.to_string())));
                } else {
                    parts.push(Part::Opaque);
                }
                i
            }
            Some('(') => {
                let start = i + 1;
                let mut depth = 1;
                i += 1;
                let mut quote: Option<char> = None;
                while i < chars.len() && depth > 0 {
                    let c = chars[i];
                    match quote {
                        Some(q) if c == q => quote = None,
                        Some(_) => {}
                        None if c == '\'' || c == '"' => quote = Some(c),
                        None if c == '(' => depth += 1,
                        None if c == ')' => depth -= 1,
                        None => {}
                    }
                    i += 1;
                }
                let inner: String = chars[start..i.saturating_sub(1).max(start)]
                    .iter()
                    .collect();
                parts.push(Part::Cmd(inner));
                i
            }
            Some(c) if c.is_ascii_alphabetic() || *c == '_' => {
                let start = i;
                while i < chars.len() && is_name_char(chars[i]) {
                    i += 1;
                }
                parts.push(Part::Var(chars[start..i].iter().collect(), None));
                i
            }
            Some(c) if c.is_ascii_digit() || "@*#?$!-".contains(*c) => {
                parts.push(Part::Var(c.to_string(), None));
                i + 1
            }
            _ => {
                parts.push(Part::Lit("$".into()));
                i
            }
        }
    }
    while i < chars.len() {
        let c = chars[i];
        match c {
            ' ' | '\t' | '\n' | '\r' => {
                end_word(
                    &mut lit,
                    &mut parts,
                    &mut toks,
                    &mut in_word,
                    &mut want_heredoc,
                    &mut heredoc,
                );
                i += 1;
            }
            '#' if !in_word => break,
            '\'' => {
                in_word = true;
                i += 1;
                while i < chars.len() && chars[i] != '\'' {
                    lit.push(chars[i]);
                    i += 1;
                }
                i += 1;
            }
            '"' => {
                in_word = true;
                i += 1;
                while i < chars.len() && chars[i] != '"' {
                    match chars[i] {
                        '\\' if i + 1 < chars.len() && "\"\\$`".contains(chars[i + 1]) => {
                            lit.push(chars[i + 1]);
                            i += 2;
                        }
                        '$' => {
                            flush_lit(&mut lit, &mut parts);
                            i = dollar(&chars, i + 1, &mut parts);
                        }
                        '`' => {
                            flush_lit(&mut lit, &mut parts);
                            let start = i + 1;
                            i += 1;
                            while i < chars.len() && chars[i] != '`' {
                                i += 1;
                            }
                            parts
                                .push(Part::Cmd(chars[start..i.min(chars.len())].iter().collect()));
                            i += 1;
                        }
                        ch => {
                            lit.push(ch);
                            i += 1;
                        }
                    }
                }
                i += 1;
            }
            '\\' => {
                in_word = true;
                if let Some(n) = chars.get(i + 1) {
                    lit.push(*n);
                }
                i += 2;
            }
            '$' => {
                in_word = true;
                flush_lit(&mut lit, &mut parts);
                i = dollar(&chars, i + 1, &mut parts);
            }
            '`' => {
                in_word = true;
                flush_lit(&mut lit, &mut parts);
                let start = i + 1;
                i += 1;
                while i < chars.len() && chars[i] != '`' {
                    i += 1;
                }
                parts.push(Part::Cmd(chars[start..i.min(chars.len())].iter().collect()));
                i += 1;
            }
            '~' if !in_word
                && matches!(chars.get(i + 1), None | Some('/') | Some(' ') | Some('\t')) =>
            {
                in_word = true;
                parts.push(Part::Tilde);
                i += 1;
            }
            ';' | '&' | '|' | '(' | ')' | '<' | '>' => {
                // `2>`, `2>&1`: a descriptor number glued to the operator.
                let fd = in_word
                    && parts.is_empty()
                    && !lit.is_empty()
                    && lit.chars().all(|d| d.is_ascii_digit())
                    && (c == '>' || c == '<');
                if fd {
                    lit.clear();
                    in_word = false;
                } else {
                    end_word(
                        &mut lit,
                        &mut parts,
                        &mut toks,
                        &mut in_word,
                        &mut want_heredoc,
                        &mut heredoc,
                    );
                }
                let mut op = c.to_string();
                if let Some(n) = chars.get(i + 1) {
                    if (c == '&' && *n == '&')
                        || (c == '|' && *n == '|')
                        || (c == '>' && *n == '>')
                        || (c == '<' && *n == '<')
                        || (c == ';' && *n == ';')
                    {
                        op.push(*n);
                    } else if (c == '>' || c == '<') && *n == '&' {
                        op.push('&');
                    }
                }
                i += op.chars().count();
                if op == "<<" {
                    if chars.get(i) == Some(&'-') {
                        i += 1;
                    }
                    want_heredoc = true;
                }
                if fd {
                    op = format!("{op}fd");
                }
                toks.push(Tok::Op(op));
            }
            _ => {
                in_word = true;
                lit.push(c);
                i += 1;
            }
        }
    }
    end_word(
        &mut lit,
        &mut parts,
        &mut toks,
        &mut in_word,
        &mut want_heredoc,
        &mut heredoc,
    );
    (toks, heredoc)
}

/// The value of a word, with the home folder as [`HOME`] and the package
/// folder as [`PKG`]. `None` means it depends on something Rexon does not know.
fn eval(parts: &[Part], env: &Env) -> Option<String> {
    let mut out = String::new();
    for p in parts {
        match p {
            Part::Lit(s) => out.push_str(s),
            Part::Tilde => out.push(HOME),
            Part::Var(name, default) => match lookup(name, env) {
                Some(v) => out.push_str(&v),
                None => {
                    let d = default.as_ref()?;
                    let (toks, _) = tokenize(&format!("\"{}\"", d.replace('"', "\\\"")));
                    match toks.as_slice() {
                        [Tok::Word(w)] => out.push_str(&eval(w, env)?),
                        [] => {}
                        _ => return None,
                    }
                }
            },
            Part::Opaque => return None,
            Part::Cmd(c) => out.push_str(&package_dir_command(c)?),
        }
    }
    Some(out)
}

fn lookup(name: &str, env: &Env) -> Option<String> {
    if let Some(v) = env.get(name) {
        return v.clone();
    }
    match name {
        "HOME" => Some(HOME.to_string()),
        "XDG_CONFIG_HOME" => Some(format!("{HOME}/.config")),
        "XDG_DATA_HOME" => Some(format!("{HOME}/.local/share")),
        "PWD" => Some(PKG.to_string()),
        _ => None,
    }
}

/// `$(dirname "$0")`, `$(cd "$(dirname "$0")" && pwd)`, `$(pwd)`: the
/// folder of the script. Installers are run from their own folder (that is
/// what their READMEs say), so `$(pwd)` is it too.
fn package_dir_command(cmd: &str) -> Option<String> {
    let c = cmd.trim();
    let script = c.contains("$0") || c.contains("BASH_SOURCE");
    if (c.contains("dirname") && script) || c == "pwd" || c == "pwd -P" || c == "realpath ." {
        return Some(PKG.to_string());
    }
    None
}

/// A path without `.`, empty parts and `..`; `None` if it climbs out.
fn normalize(rel: &str) -> Option<String> {
    let mut out: Vec<&str> = Vec::new();
    for part in rel.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                out.pop()?;
            }
            p => out.push(p),
        }
    }
    Some(out.join("/"))
}

/// The place an evaluated value names. A relative path is in the package
/// (the script is run from its folder).
pub fn loc_of(value: &str) -> Option<Loc> {
    if let Some(rest) = value.strip_prefix(HOME) {
        if !(rest.is_empty() || rest.starts_with('/')) || rest.contains([HOME, PKG]) {
            return None;
        }
        return normalize(rest).map(Loc::Home);
    }
    if let Some(rest) = value.strip_prefix(PKG) {
        if !(rest.is_empty() || rest.starts_with('/')) || rest.contains([HOME, PKG]) {
            return None;
        }
        return normalize(rest).map(Loc::Pkg);
    }
    if value.contains([HOME, PKG]) || value.is_empty() {
        return None;
    }
    if value.starts_with('/') {
        return Some(Loc::System(value.to_string()));
    }
    normalize(value).map(Loc::Pkg)
}

fn join_rel(a: &str, b: &str) -> String {
    match (a.is_empty(), b.is_empty()) {
        (true, _) => b.to_string(),
        (_, true) => a.to_string(),
        _ => format!("{a}/{b}"),
    }
}

fn loc_join(dir: &Loc, name: &str) -> Loc {
    match dir {
        Loc::Home(r) => Loc::Home(join_rel(r, name)),
        Loc::Pkg(r) => Loc::Pkg(join_rel(r, name)),
        Loc::System(r) => Loc::System(format!("{}/{name}", r.trim_end_matches('/'))),
    }
}

fn loc_name(l: &Loc) -> &str {
    let s = match l {
        Loc::Home(r) | Loc::Pkg(r) | Loc::System(r) => r.as_str(),
    };
    s.rsplit('/').next().unwrap_or(s)
}

/// Commands that change nothing Rexon cares about: output, checks, flow,
/// stopping an old copy, restarting caches, starting the widget at the end
/// (Rexon starts it itself), cleaning the destinations.
const QUIET: &[&str] = &[
    "echo",
    "printf",
    "set",
    "exit",
    "return",
    "true",
    "false",
    ":",
    "cd",
    "pushd",
    "popd",
    "sleep",
    "test",
    "[",
    "[[",
    "read",
    "clear",
    "tput",
    "shift",
    "local",
    "unset",
    "readonly",
    "trap",
    "wait",
    "rm",
    "rmdir",
    "pkill",
    "killall",
    "kill",
    "pgrep",
    "fc-cache",
    "update-desktop-database",
    "gtk-update-icon-cache",
    "notify-send",
    "uname",
    "id",
    "whoami",
    "conky",
    "touch",
    "chown",
    "ls",
    "cat",
    "grep",
    "date",
    "basename",
    "dirname",
    "realpath",
    "readlink",
    "logger",
    "tee",
    "stat",
    "getent",
    "xdg-user-dir",
    "break",
    "continue",
    "eval_gettext",
    "say",
    "info",
    "warn",
    "error",
    "die",
    "log",
    "msg",
    "find",
    "fc-list",
    "xdg-desktop-menu",
    "xdg-icon-resource",
    "conky-manager",
    "conky-manager2",
    "sync",
];

/// Words that only start a construct (`if ! command -v x; then`).
const FLOW: &[&str] = &[
    "if", "then", "else", "elif", "fi", "do", "done", "while", "until", "!", "{", "}", "esac",
    "time",
];

/// Wrappers whose next word is the real command.
const WRAPPERS: &[&str] = &[
    "sudo", "doas", "exec", "nohup", "command", "env", "builtin", "pkexec",
];

const PACKAGE_MANAGERS: &[&str] = &[
    "apt",
    "apt-get",
    "aptitude",
    "pacman",
    "yay",
    "paru",
    "dnf",
    "yum",
    "zypper",
    "emerge",
    "xbps-install",
    "eopkg",
    "apk",
    "pamac",
];

/// Python modules the install scripts check for, and the key of their row in
/// [`crate::utils::TOOL_PACKAGES`].
pub const PYTHON_MODULES: &[(&str, &str)] = &[
    ("Xlib", "python3-xlib"),
    ("requests", "python3-requests"),
    ("psutil", "python3-psutil"),
    ("gi", "python3-gi"),
    ("dbus", "python3-dbus"),
];

/// `pip` package names of the same modules.
const PIP_NAMES: &[(&str, &str)] = &[
    ("python-xlib", "Xlib"),
    ("xlib", "Xlib"),
    ("requests", "requests"),
    ("psutil", "psutil"),
    ("pygobject", "gi"),
    ("dbus-python", "dbus"),
];

fn push_unique<T: PartialEq>(v: &mut Vec<T>, x: T) {
    if !v.contains(&x) {
        v.push(x);
    }
}

/// Reads an install script. Pure: no disk.
pub fn parse(text: &str) -> Script {
    let mut s = Script::default();
    let mut env: Env = Env::new();
    // Folders the script has created: `cp x dir` then copies INTO them.
    let mut made: Vec<Loc> = Vec::new();
    // `for x in a b c; do`: loop variables with their literal words.
    let mut loops: Vec<(String, Vec<String>)> = Vec::new();
    // Open `case … in … esac` constructs, innermost last.
    let mut cases: Vec<Case> = Vec::new();
    let raw: Vec<&str> = text.lines().collect();
    let mut i = 0;
    while i < raw.len() {
        // A logical line: `\` at the end continues it, and so does an open
        // quote (`python3 -c "` over several lines).
        let mut line = raw[i].to_string();
        i += 1;
        loop {
            if line.trim_end().ends_with('\\') && i < raw.len() {
                let t = line.trim_end();
                line = format!("{} {}", &t[..t.len() - 1], raw[i]);
                i += 1;
            } else if open_quote(&line) && i < raw.len() {
                line = format!("{line}\n{}", raw[i]);
                i += 1;
            } else {
                break;
            }
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // A function header: `name() {`, `function name {`.
        if is_function_header(trimmed) {
            // Its calls are not commands of their own: the body is read in place.
            let name: String = trimmed
                .strip_prefix("function ")
                .unwrap_or(trimmed)
                .trim()
                .chars()
                .take_while(|c| is_name_char(*c) || *c == '-')
                .collect();
            env.insert(format!("{FUNCTION_KEY}{name}"), None);
            continue;
        }
        // An array: `FILES=(` … `)` — its items are data, and Rexon does not
        // evaluate arrays.
        if let Some(var) = array_assignment(trimmed) {
            let mut depth = paren_depth(trimmed);
            while depth > 0 && i < raw.len() {
                depth += paren_depth(raw[i]);
                i += 1;
            }
            env.insert(var, None);
            continue;
        }
        let mut body = trimmed.to_string();
        // `case WORD in`: only the branch the value picks is read.
        if let Some(word) = body
            .strip_prefix("case ")
            .and_then(|r| r.trim_end().strip_suffix(" in"))
        {
            let dead = cases
                .last()
                .is_some_and(|c| matches!(c.branch, Branch::Skip | Branch::Unknown));
            let value = if dead {
                None
            } else {
                match tokenize(word).0.as_slice() {
                    [Tok::Word(w)] => eval(w, &env),
                    _ => None,
                }
            };
            cases.push(Case {
                value,
                dead,
                matched: false,
                branch: Branch::Between,
            });
            continue;
        }
        if let Some(case) = cases.last_mut() {
            if body == "esac" || body.starts_with("esac ") || body.starts_with("esac;") {
                cases.pop();
                continue;
            }
            if let Some((alts, rest)) = case_pattern(&body) {
                case.branch = if case.dead {
                    Branch::Skip
                } else {
                    match &case.value {
                        Some(v) if !case.matched && alts.iter().any(|a| glob_match(a, v)) => {
                            case.matched = true;
                            Branch::Run
                        }
                        Some(_) => Branch::Skip,
                        None => Branch::Unknown,
                    }
                };
                body = rest;
            }
        }
        let branch = cases.last().map(|c| c.branch).unwrap_or(Branch::Run);
        let (toks, heredoc) = tokenize(&body);
        if let Some(end) = heredoc {
            // The text of a here-document is data, not commands.
            while i < raw.len() && raw[i].trim() != end {
                i += 1;
            }
            i += 1;
        }
        match branch {
            Branch::Run | Branch::Between => {
                for cmd in split_commands(&toks) {
                    command(
                        &cmd,
                        &mut s,
                        &mut env,
                        &mut made,
                        &mut loops,
                        heredoc_target(&cmd),
                    );
                }
            }
            // A branch picked by a value Rexon does not know: what it
            // assigns is unknown, and its commands are not repeated.
            Branch::Unknown => {
                for cmd in split_commands(&toks) {
                    if let Some(Tok::Word(w)) = cmd.first() {
                        if let Some((var, _)) = assignment(w) {
                            env.insert(var, None);
                        }
                    }
                }
            }
            Branch::Skip => {}
        }
        if toks.iter().any(|t| matches!(t, Tok::Op(o) if o == ";;")) {
            if let Some(c) = cases.last_mut() {
                c.branch = Branch::Between;
            }
        }
    }
    s
}

/// One open `case`.
struct Case {
    /// The value of the word; `None` — not known.
    value: Option<String>,
    /// Inside a branch that is not read: every branch is skipped.
    dead: bool,
    /// A branch has already matched (only the first one runs).
    matched: bool,
    branch: Branch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Branch {
    /// Between branches (after `;;` or before the first pattern).
    Between,
    Run,
    Skip,
    /// The value is not known.
    Unknown,
}

/// A `case` pattern at the start of a line: `x86_64|amd64)`, `"")`, `*)`.
/// Returns the alternatives and the rest of the line.
fn case_pattern(line: &str) -> Option<(Vec<String>, String)> {
    let mut quote: Option<char> = None;
    for (i, c) in line.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == ')' => {
                let head = line[..i].trim().trim_start_matches('(');
                if head.is_empty()
                    || head.contains("$(")
                    || head.contains(char::is_whitespace) && !head.contains('"')
                {
                    return None;
                }
                let alts = head
                    .split('|')
                    .map(|a| a.trim().trim_matches(['"', '\'']).to_string())
                    .collect();
                return Some((alts, line[i + 1..].trim().to_string()));
            }
            None if c == '(' || c == '=' || c == '$' => return None,
            None => {}
        }
    }
    None
}

/// A `case` pattern with `*` against a value.
fn glob_match(pattern: &str, value: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == value,
        Some((pre, post)) => {
            if post.contains('*') {
                return value.starts_with(pre);
            }
            value.len() >= pre.len() + post.len() && value.starts_with(pre) && value.ends_with(post)
        }
    }
}

/// Whether a line ends inside a quote.
fn open_quote(line: &str) -> bool {
    let mut quote: Option<char> = None;
    let mut chars = line.chars().peekable();
    let mut word_start = true;
    while let Some(c) = chars.next() {
        match quote {
            Some('"') if c == '\\' => {
                chars.next();
            }
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None => match c {
                '\\' => {
                    chars.next();
                }
                '"' | '\'' => quote = Some(c),
                '#' if word_start => return false,
                _ => {}
            },
        }
        word_start = quote.is_none() && c.is_whitespace();
    }
    quote.is_some()
}

/// `NAME=(` or `NAME+=(`: the array's name.
fn array_assignment(line: &str) -> Option<String> {
    let (head, rest) = line.split_once('=')?;
    let name = head.strip_suffix('+').unwrap_or(head);
    (!name.is_empty() && name.chars().all(is_name_char) && rest.starts_with('('))
        .then(|| name.to_string())
}

fn paren_depth(line: &str) -> i32 {
    line.chars().fold(0, |d, c| match c {
        '(' => d + 1,
        ')' => d - 1,
        _ => d,
    })
}

fn is_function_header(line: &str) -> bool {
    let l = line.strip_prefix("function ").unwrap_or(line).trim();
    let name: String = l
        .chars()
        .take_while(|c| is_name_char(*c) || *c == '-')
        .collect();
    if name.is_empty() {
        return false;
    }
    let rest = l[name.len()..].trim();
    let rest = rest
        .strip_prefix("()")
        .map(str::trim)
        .unwrap_or(if line.starts_with("function ") {
            rest
        } else {
            "x"
        });
    rest.is_empty() || rest == "{"
}

/// A here-document command (`cat > file <<EOF`).
fn heredoc_target(cmd: &[Tok]) -> bool {
    cmd.iter().any(|t| matches!(t, Tok::Op(o) if o == "<<"))
}

/// Splits tokens into simple commands (`a; b && c || d & e`), keeping
/// pipes and redirections inside.
fn split_commands(toks: &[Tok]) -> Vec<Vec<Tok>> {
    let mut out: Vec<Vec<Tok>> = Vec::new();
    let mut cur: Vec<Tok> = Vec::new();
    for t in toks {
        match t {
            Tok::Op(o) if matches!(o.as_str(), ";" | ";;" | "&&" | "||" | "&" | "(" | ")") => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            other => cur.push(other.clone()),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn literal(parts: &[Part]) -> Option<String> {
    let mut s = String::new();
    for p in parts {
        match p {
            Part::Lit(x) => s.push_str(x),
            _ => return None,
        }
    }
    Some(s)
}

/// One simple command.
fn command(
    cmd: &[Tok],
    s: &mut Script,
    env: &mut Env,
    made: &mut Vec<Loc>,
    loops: &mut Vec<(String, Vec<String>)>,
    heredoc: bool,
) {
    // Words and the output file (`> dest`).
    let mut words: Vec<Vec<Part>> = Vec::new();
    let mut out_file: Option<Vec<Part>> = None;
    let mut piped = false;
    let mut it = cmd.iter().peekable();
    while let Some(t) = it.next() {
        match t {
            Tok::Word(w) => words.push(w.clone()),
            Tok::Op(o) if o == ">" || o == ">>" => {
                if let Some(Tok::Word(w)) = it.next() {
                    out_file = Some(w.clone());
                }
            }
            Tok::Op(o) if o == "|" => piped = true,
            // `2>/dev/null`, `>&2`, `< file`, `<<EOF`: the next word belongs to it.
            Tok::Op(o) if o.starts_with('<') || o.starts_with('>') => {
                if !o.ends_with('&') || o.ends_with("fd") {
                    if let Some(Tok::Word(_)) = it.peek() {
                        it.next();
                    }
                } else if let Some(Tok::Word(_)) = it.peek() {
                    it.next();
                }
            }
            Tok::Op(_) => {}
        }
    }
    // Dependency checks hidden in `$(command -v x)` and `[ -x "$(which x)" ]`.
    for w in &words {
        for p in w {
            if let Part::Cmd(c) = p {
                for (prog, _) in checked_programs(c) {
                    push_unique(&mut s.programs, prog);
                }
            }
        }
    }
    // Strip flow words.
    let mut k = 0;
    while k < words.len() {
        match literal(&words[k]) {
            Some(w) if FLOW.contains(&w.as_str()) => k += 1,
            _ => break,
        }
    }
    let words = &words[k..];
    let Some(first) = words.first() else { return };
    // `dir=$(dirname "$0")`: an assignment whose value is not plain text.
    if words.len() == 1 {
        if let Some((var, value)) = assignment(first) {
            env.insert(var, eval(&value, env));
            return;
        }
    }
    let Some(mut name) = literal(first) else {
        // `"$wnpcli" start-daemon`, `$PYTHON x.py`: a program from a variable.
        if words.len() > 1 || out_file.is_some() {
            push_unique(&mut s.skipped, Skipped::Other(display_word(first, env)));
        }
        return;
    };
    // An assignment: `name=value` (also `export name=value`).
    let assign_words: &[Vec<Part>] =
        if name == "export" || name == "readonly" || name == "local" || name == "declare" {
            &words[1..]
        } else {
            words
        };
    if let Some(first) = assign_words.first() {
        if let Some((var, value)) = assignment(first) {
            if assign_words.len() == 1
                || name == "export"
                || name == "local"
                || name == "readonly"
                || name == "declare"
            {
                env.insert(var.clone(), eval(&value, env));
                for w in &assign_words[1..] {
                    if let Some((v, val)) = assignment(w) {
                        env.insert(v, eval(&val, env));
                    }
                }
                return;
            }
        }
    }
    if name == "export" || name == "readonly" || name == "declare" {
        return;
    }
    let mut args: Vec<Vec<Part>> = words[1..].to_vec();
    // `sudo cp …`, `exec conky …`, `command -v x`.
    while WRAPPERS.contains(&name.as_str()) {
        if name == "command"
            && args
                .first()
                .and_then(|a| literal(a))
                .is_some_and(|a| a == "-v" || a == "-V")
        {
            break;
        }
        let Some(next) = args.first().cloned() else {
            return;
        };
        args.remove(0);
        // `env A=b prog`, `sudo -E prog`.
        if literal(&next).is_some_and(|w| w.starts_with('-') || w.contains('=')) {
            continue;
        }
        let Some(n) = literal(&next) else {
            push_unique(&mut s.skipped, Skipped::Other(display_word(&next, env)));
            return;
        };
        name = n;
    }
    let prog = name.rsplit('/').next().unwrap_or(&name).to_string();
    let argv: Vec<Option<String>> = args.iter().map(|a| eval(a, env)).collect();
    let lits: Vec<String> = args
        .iter()
        .map(|a| literal(a).unwrap_or_default())
        .collect();
    // The literal text of each argument, variables left out: blanks are found in it.
    let texts: Vec<String> = args
        .iter()
        .map(|a| {
            a.iter()
                .map(|p| if let Part::Lit(x) = p { x.as_str() } else { "" })
                .collect()
        })
        .collect();
    if env.contains_key(&format!("{FUNCTION_KEY}{prog}")) {
        return;
    }
    if heredoc {
        // `cat > file <<EOF`: the file is written from the script's own text.
        let target = out_file
            .as_ref()
            .map(|w| display_word(w, env))
            .unwrap_or(prog);
        push_unique(&mut s.skipped, Skipped::WritesFile(target));
        return;
    }
    match prog.as_str() {
        "for" => {
            // `for x in a b c` — the literal list for `command -v "$x"`.
            if let (Some(var), Some(inw)) = (lits.first(), lits.get(1)) {
                if inw == "in" {
                    let items: Vec<String> = lits[2..]
                        .iter()
                        .filter(|w| !w.is_empty())
                        .cloned()
                        .collect();
                    loops.retain(|(v, _)| v != var);
                    loops.push((var.clone(), items));
                }
            }
        }
        "read" => {
            // A question to the person: Rexon asks nothing and takes the
            // author's default (`X="${X:-1}"` right after it).
            for w in lits
                .iter()
                .rev()
                .take_while(|w| !w.starts_with('-') && !w.is_empty())
                .take(1)
            {
                env.insert(w.clone(), None);
            }
            push_unique(&mut s.skipped, Skipped::Questions);
        }
        "mv" => copy_cmd(&argv, &lits, s, made, false),
        "command" | "which" | "type" | "hash" => {
            for a in &args {
                match literal(a) {
                    Some(w) if w.starts_with('-') => {}
                    Some(w) if !w.is_empty() => push_unique(&mut s.programs, w),
                    Some(_) => {}
                    None => {
                        // `command -v "$command"` inside `for command in …`.
                        if let [Part::Var(v, None)] = a.as_slice() {
                            if let Some((_, items)) = loops.iter().find(|(lv, _)| lv == v) {
                                for item in items {
                                    push_unique(&mut s.programs, item.clone());
                                }
                            }
                        }
                    }
                }
            }
        }
        "mkdir" => {
            for v in argv.iter().zip(&lits) {
                if v.1.starts_with('-') {
                    continue;
                }
                if let Some(l) = v.0.as_deref().and_then(loc_of) {
                    push_unique(made, l);
                }
            }
        }
        "install" => install_cmd(&argv, &lits, s, made),
        "cp" => copy_cmd(&argv, &lits, s, made, false),
        "ln" => {
            if lits.iter().any(|w| w.starts_with('-') && w.contains('s')) {
                copy_cmd(&argv, &lits, s, made, true);
            } else {
                push_unique(&mut s.skipped, Skipped::Other(prog));
            }
        }
        "sed" => sed_cmd(
            &argv,
            &lits,
            &texts,
            out_file.as_ref().and_then(|w| eval(w, env)),
            out_file.is_some(),
            s,
            piped,
        ),
        "chmod" => {
            // The first word that is not an option (`-R`) is the mode.
            let mode_word = lits
                .iter()
                .find(|l| !l.starts_with('-') || l.starts_with("-x"))
                .cloned()
                .unwrap_or_default();
            let adds_x = mode_word.contains("+x")
                || mode_word.contains("+rx")
                || mode_word.contains("+rwx")
                || octal_has_x(&mode_word);
            if adds_x {
                let mut seen_mode = false;
                for (l, v) in lits.iter().zip(&argv) {
                    if l.starts_with('-') {
                        continue;
                    }
                    if !seen_mode {
                        seen_mode = true;
                        continue;
                    }
                    if let Some(loc) = v.as_deref().and_then(loc_of) {
                        s.actions.push(Action::Exec { target: loc });
                    }
                }
            }
        }
        "python" | "python3" if lits.first().is_some_and(|a| a == "-c") => {
            let code = argv.get(1).cloned().flatten().unwrap_or_default();
            for m in imported_modules(&code) {
                push_unique(&mut s.modules, m);
            }
        }
        "pip" | "pip3" => {
            let names: Vec<String> = lits
                .iter()
                .skip(1)
                .filter(|w| !w.starts_with('-') && !w.is_empty())
                .cloned()
                .collect();
            let mut unknown = Vec::new();
            for n in names {
                match PIP_NAMES.iter().find(|(p, _)| p.eq_ignore_ascii_case(&n)) {
                    Some((_, m)) => push_unique(&mut s.modules, m.to_string()),
                    None => unknown.push(format!("pip: {n}")),
                }
            }
            if !unknown.is_empty() {
                push_unique(&mut s.skipped, Skipped::Packages(unknown));
            }
        }
        p if PACKAGE_MANAGERS.contains(&p) => {
            let mut names: Vec<String> = lits
                .iter()
                .filter(|w| !w.starts_with('-') && !w.is_empty())
                .filter(|w| {
                    !matches!(
                        w.as_str(),
                        "install"
                            | "in"
                            | "add"
                            | "update"
                            | "upgrade"
                            | "-S"
                            | "-Syu"
                            | "refresh"
                            | "makecache"
                            | "sync"
                    )
                })
                .cloned()
                .collect();
            names.retain(|n| !n.starts_with("conky"));
            for n in names {
                push_unique(&mut s.packages, n);
            }
        }
        "curl" | "wget" | "git" | "aria2c" => push_unique(&mut s.skipped, Skipped::Download(prog)),
        "systemctl" | "crontab" | "loginctl" => push_unique(&mut s.skipped, Skipped::Service(prog)),
        "make" | "cmake" | "gcc" | "cc" | "g++" | "cargo" | "meson" | "ninja" | "go" => {
            push_unique(&mut s.skipped, Skipped::Build(prog))
        }
        "gsettings" | "dconf" | "kwriteconfig5" | "kwriteconfig6" | "xfconf-query" | "xdg-mime"
        | "xdg-settings" => push_unique(&mut s.skipped, Skipped::Settings(prog)),
        "python" | "python3" | "sh" | "bash" | "dash" | "zsh" | "perl" | "lua" | "node"
        | "source" | "." => {
            let script = lits
                .iter()
                .find(|w| !w.starts_with('-') && !w.is_empty())
                .cloned()
                .unwrap_or_else(|| prog.clone());
            push_unique(&mut s.skipped, Skipped::Runs(script));
        }
        p if QUIET.contains(&p) => {}
        _ => push_unique(&mut s.skipped, Skipped::Other(prog)),
    }
}

/// `0755`, `755`, `a=rx`: whether an execute bit is set.
fn octal_has_x(mode: &str) -> bool {
    if !mode.is_empty() && mode.chars().all(|c| ('0'..='7').contains(&c)) {
        let v = u32::from_str_radix(mode, 8).unwrap_or(0);
        return v & 0o111 != 0;
    }
    mode.contains('=') && mode.contains('x')
}

fn display_word(w: &[Part], env: &Env) -> String {
    let text = eval(w, env).unwrap_or_default();
    let shown = text.replace(HOME, "~").replace(PKG, ".");
    let name = shown.rsplit('/').next().unwrap_or(&shown).to_string();
    if name.is_empty() {
        "?".to_string()
    } else {
        name
    }
}

fn assignment(w: &[Part]) -> Option<(String, Vec<Part>)> {
    let Some(Part::Lit(head)) = w.first() else {
        return None;
    };
    let (var, rest) = head.split_once('=')?;
    // `x+=y` appends: the result is not tracked.
    if let Some(v) = var.strip_suffix('+') {
        return (!v.is_empty() && v.chars().all(is_name_char))
            .then(|| (v.to_string(), vec![Part::Opaque]));
    }
    if var.is_empty()
        || !var.chars().all(is_name_char)
        || var.chars().next().is_some_and(|c| c.is_ascii_digit())
    {
        return None;
    }
    let mut value = Vec::new();
    if !rest.is_empty() {
        value.push(Part::Lit(rest.to_string()));
    }
    value.extend(w[1..].iter().cloned());
    Some((var.to_string(), value))
}

/// Programs in `command -v x` / `which x` inside a command text.
fn checked_programs(text: &str) -> Vec<(String, ())> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out = Vec::new();
    for (i, w) in words.iter().enumerate() {
        let next = match *w {
            "which" => words.get(i + 1),
            "command" if words.get(i + 1).is_some_and(|f| *f == "-v") => words.get(i + 2),
            _ => None,
        };
        if let Some(p) = next {
            let p = p.trim_matches(|c| c == '"' || c == '\'' || c == ')');
            if !p.is_empty() && p.chars().all(|c| is_name_char(c) || c == '-' || c == '.') {
                out.push((p.to_string(), ()));
            }
        }
    }
    out
}

/// `import Xlib`, `import gi, dbus`, `from Xlib import display`.
fn imported_modules(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    for stmt in code.split([';', '\n']) {
        let stmt = stmt.trim();
        let names = if let Some(r) = stmt.strip_prefix("import ") {
            r.split(',')
                .map(|n| n.split_whitespace().next().unwrap_or(""))
                .collect::<Vec<_>>()
        } else if let Some(r) = stmt.strip_prefix("from ") {
            vec![r.split_whitespace().next().unwrap_or("")]
        } else {
            continue;
        };
        for n in names {
            let top = n.split('.').next().unwrap_or("");
            if !top.is_empty() && top.chars().all(is_name_char) && !out.iter().any(|o| o == top) {
                out.push(top.to_string());
            }
        }
    }
    out
}

/// The operands of `install`/`cp`/`ln`: options skipped, `-t DIR` honored,
/// `-m MODE` read. Returns `(sources, destination, into_dir_forced, mode, dirs_only)`.
fn operands(
    argv: &[Option<String>],
    lits: &[String],
    value_opts: &[&str],
) -> (
    Vec<Option<String>>,
    Option<Option<String>>,
    bool,
    Option<String>,
    bool,
) {
    let mut ops: Vec<Option<String>> = Vec::new();
    let mut target: Option<Option<String>> = None;
    let mut mode: Option<String> = None;
    let mut dirs_only = false;
    let mut end_of_opts = false;
    let mut k = 0;
    while k < argv.len() {
        let l = &lits[k];
        if !end_of_opts && l == "--" {
            end_of_opts = true;
        } else if !end_of_opts && l.starts_with("--") {
            if let Some(v) = l.strip_prefix("--target-directory=") {
                target = Some(Some(v.to_string()).and_then(|_| {
                    argv[k]
                        .as_ref()
                        .map(|a| a["--target-directory=".len()..].to_string())
                }));
            } else if let Some(v) = l.strip_prefix("--mode=") {
                mode = Some(v.to_string());
            } else if l == "--directory" {
                dirs_only = true;
            }
        } else if !end_of_opts && l.starts_with('-') && l.len() > 1 {
            // Clustered short options: `-Dm755`, `-rv`, `-t`.
            let flags: Vec<char> = l[1..].chars().collect();
            let mut f = 0;
            while f < flags.len() {
                let c = flags[f];
                if c == 'd' && value_opts.contains(&"m") {
                    dirs_only = true;
                }
                if value_opts.iter().any(|o| o.starts_with(c)) {
                    let rest: String = flags[f + 1..].iter().collect();
                    let value = if rest.is_empty() {
                        k += 1;
                        argv.get(k).cloned().flatten()
                    } else {
                        Some(rest)
                    };
                    match c {
                        'm' => mode = value,
                        't' => target = Some(value),
                        _ => {}
                    }
                    break;
                }
                f += 1;
            }
        } else {
            ops.push(argv[k].clone());
        }
        k += 1;
    }
    let mut forced = target.is_some();
    let dest = match target {
        Some(t) => Some(t),
        None => {
            if ops.len() >= 2 {
                if ops.len() > 2 {
                    forced = true;
                }
                ops.pop()
            } else {
                None
            }
        }
    };
    (ops, dest, forced, mode, dirs_only)
}

fn install_cmd(argv: &[Option<String>], lits: &[String], s: &mut Script, made: &mut Vec<Loc>) {
    let (srcs, dest, forced, mode, dirs_only) = operands(argv, lits, &["m", "t", "o", "g", "S"]);
    if dirs_only {
        for d in srcs.iter().chain(dest.iter()).flatten() {
            if let Some(l) = loc_of(d) {
                push_unique(made, l);
            }
        }
        return;
    }
    let exec = mode.as_deref().is_some_and(octal_has_x);
    let Some(dest) = dest else { return };
    let dest_raw = dest.clone();
    let Some(dest) = dest.as_deref().and_then(loc_of) else {
        push_unique(&mut s.skipped, Skipped::Other("install".into()));
        return;
    };
    for src in &srcs {
        let Some(src) = src.as_deref().and_then(loc_of) else {
            push_unique(&mut s.skipped, Skipped::Other("install".into()));
            continue;
        };
        let into =
            forced || dest_raw.as_deref().is_some_and(|d| d.ends_with('/')) || made.contains(&dest);
        let target = if into {
            loc_join(&dest, loc_name(&src))
        } else {
            dest.clone()
        };
        copy_action(s, src, target.clone(), false);
        if exec {
            s.actions.push(Action::Exec { target });
        }
    }
}

fn copy_cmd(
    argv: &[Option<String>],
    lits: &[String],
    s: &mut Script,
    made: &mut Vec<Loc>,
    link: bool,
) {
    let (srcs, dest, forced, _, _) = operands(argv, lits, &["t", "S"]);
    let Some(dest) = dest else { return };
    let dest_raw = dest.clone();
    let Some(dest) = dest.as_deref().and_then(loc_of) else {
        push_unique(
            &mut s.skipped,
            Skipped::Other(if link { "ln" } else { "cp" }.into()),
        );
        return;
    };
    let no_target_dir = lits
        .iter()
        .any(|l| l == "-T" || l == "--no-target-directory");
    for raw in &srcs {
        let Some(raw) = raw.as_deref() else {
            push_unique(
                &mut s.skipped,
                Skipped::Other(if link { "ln" } else { "cp" }.into()),
            );
            continue;
        };
        // `dir/*`, `dir/.`, `*`: the folder's contents.
        let (raw, contents) =
            if let Some(d) = raw.strip_suffix("/*").or_else(|| raw.strip_suffix("/.")) {
                (d.to_string(), true)
            } else if raw == "*" || raw == "." || raw == "./*" {
                (".".to_string(), true)
            } else if raw.rsplit('/').next().is_some_and(|n| n.contains('*')) {
                // `files/*.lua`: the files of that folder.
                (
                    raw.rsplit_once('/')
                        .map(|(d, _)| d.to_string())
                        .unwrap_or_else(|| ".".into()),
                    true,
                )
            } else {
                (raw.to_string(), false)
            };
        let Some(src) = loc_of(&raw) else { continue };
        // `cp -r "$PWD" ~/.conky/`: the copy is named after the folder the
        // archive was unpacked into, which Rexon does not know — the generic
        // path repair (`de_apply::conky_repair_paths`) covers it.
        if src == Loc::Pkg(String::new())
            && !contents
            && (forced
                || dest_raw.as_deref().is_some_and(|d| d.ends_with('/'))
                || made.contains(&dest))
        {
            continue;
        }
        let into = !contents
            && !no_target_dir
            && (forced
                || dest_raw.as_deref().is_some_and(|d| d.ends_with('/'))
                || made.contains(&dest));
        let target = if into {
            loc_join(&dest, loc_name(&src))
        } else {
            dest.clone()
        };
        copy_action(s, src, target, contents);
    }
}

fn copy_action(s: &mut Script, src: Loc, dest: Loc, contents: bool) {
    if let Loc::System(p) = &dest {
        // Fonts into a system folder: Rexon installs the widget's fonts itself.
        if !p.contains("/fonts") {
            push_unique(&mut s.skipped, Skipped::SystemFiles(p.clone()));
        }
        return;
    }
    s.actions.push(Action::Copy {
        src,
        dest,
        contents,
    });
}

/// A `sed` command: only `s|from|to|g` with a literal `from` is understood.
fn sed_cmd(
    argv: &[Option<String>],
    lits: &[String],
    texts: &[String],
    out: Option<String>,
    has_out: bool,
    s: &mut Script,
    piped: bool,
) {
    let mut scripts: Vec<Option<String>> = Vec::new();
    let mut files: Vec<Option<String>> = Vec::new();
    let mut in_place = false;
    let mut k = 0;
    while k < argv.len() {
        let l = &lits[k];
        if l == "-e" || l == "--expression" {
            k += 1;
            scripts.push(argv.get(k).cloned().flatten());
        } else if let Some(v) = l.strip_prefix("--expression=") {
            scripts.push(
                argv[k]
                    .as_ref()
                    .map(|_| v.to_string())
                    .or(Some(v.to_string())),
            );
        } else if l.starts_with("-i") || l == "--in-place" {
            in_place = true;
        } else if l == "-E" || l == "-r" || l == "--regexp-extended" {
            // Extended syntax: the literal blanks read the same.
        } else if l.starts_with('-') && !l.is_empty() && literal_ok(l) {
            // Another option Rexon does not know: the result is unpredictable.
            push_unique(&mut s.skipped, Skipped::Other("sed".into()));
            return;
        } else if scripts.is_empty()
            && !lits
                .iter()
                .any(|w| w == "-e" || w.starts_with("--expression"))
        {
            scripts.push(argv[k].clone());
        } else {
            files.push(argv[k].clone());
        }
        k += 1;
    }
    if piped || files.len() != 1 || (!in_place && !has_out) {
        if piped || files.len() != 1 {
            push_unique(&mut s.skipped, Skipped::Other("sed".into()));
        }
        return;
    }
    let mut subs: Vec<(String, String)> = Vec::new();
    for sc in &scripts {
        let Some(sc) = sc else {
            // The value has a variable Rexon does not know: the blank stays.
            let blank = texts
                .iter()
                .find_map(|l| placeholder_tokens(l).into_iter().next())
                .unwrap_or_else(|| "sed".into());
            push_unique(&mut s.skipped, Skipped::Blank(blank));
            continue;
        };
        match parse_substitutions(sc) {
            Some(list) => subs.extend(list),
            None => {
                push_unique(&mut s.skipped, Skipped::Other("sed".into()));
                return;
            }
        }
    }
    let Some(src) = files[0].as_deref().and_then(loc_of) else {
        push_unique(&mut s.skipped, Skipped::Other("sed".into()));
        return;
    };
    let dest = if in_place {
        None
    } else {
        out.as_deref().and_then(loc_of)
    };
    if !in_place && dest.is_none() {
        push_unique(&mut s.skipped, Skipped::Other("sed".into()));
        return;
    }
    if subs.is_empty() {
        return;
    }
    if let Some(Loc::System(p)) = &dest {
        push_unique(&mut s.skipped, Skipped::SystemFiles(p.clone()));
        return;
    }
    s.actions.push(Action::Fill { src, dest, subs });
}

fn literal_ok(l: &str) -> bool {
    !l.contains([HOME, PKG])
}

/// `s|@A@|value|g; s/@B@/x/g` → `[(@A@, value), (@B@, x)]`. `None` for any
/// other sed command or a regular expression in the pattern.
fn parse_substitutions(script: &str) -> Option<Vec<(String, String)>> {
    let mut out = Vec::new();
    let mut rest = script.trim();
    while !rest.is_empty() {
        let body = rest.strip_prefix('s')?;
        let delim = body.chars().next()?;
        if delim.is_alphanumeric() || delim == '\\' || delim == '\n' {
            return None;
        }
        let body = &body[delim.len_utf8()..];
        let (from, after) = sed_field(body, delim)?;
        let (to, after) = sed_field(after, delim)?;
        let flags: String = after
            .chars()
            .take_while(|c| !matches!(c, ';' | '\n'))
            .collect();
        if !flags.trim().chars().all(|c| c == 'g') {
            return None;
        }
        // A literal pattern only: letters, digits and `@ % _ { } / . : -`.
        if from.is_empty()
            || !from
                .chars()
                .all(|c| c.is_alphanumeric() || "@%_{}/.:-#".contains(c))
        {
            return None;
        }
        let to = to
            .replace('&', "\u{3}")
            .replace("\\\u{3}", "&")
            .replace('\u{3}', &from);
        out.push((from, to));
        rest = after[flags.len()..]
            .trim_start_matches([';', '\n', ' '])
            .trim();
    }
    Some(out)
}

/// One `s` field up to an unescaped delimiter; `\<delim>` and `\\` unescaped,
/// `\&` kept escaped for the caller.
fn sed_field(text: &str, delim: char) -> Option<(String, &str)> {
    let mut out = String::new();
    let mut chars = text.char_indices();
    while let Some((i, c)) = chars.next() {
        if c == '\\' {
            let (_, n) = chars.next()?;
            if n == delim || n == '\\' {
                out.push(n);
            } else if n == '&' {
                out.push_str("\\\u{3}");
            } else if n == 'n' {
                out.push('\n');
            } else {
                out.push(n);
            }
        } else if c == delim {
            return Some((out, &text[i + c.len_utf8()..]));
        } else {
            out.push(c);
        }
    }
    None
}

/// Tokens of the same look that are not blanks: PulseAudio/PipeWire names
/// widgets pass to `pactl`/`wpctl`.
const NOT_BLANKS: &[&str] = &[
    "@DEFAULT_SINK@",
    "@DEFAULT_SOURCE@",
    "@DEFAULT_MONITOR@",
    "@DEFAULT_AUDIO_SINK@",
    "@DEFAULT_AUDIO_SOURCE@",
];

/// Blanks of install packages in a text: `@NAME@`, `%NAME%` and `__NAME__`
/// with an upper-case name (`@CONFIG_DIR@`, `%WNPCLI%`, `__CITY__`).
pub fn placeholder_tokens(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for delim in ["@", "%", "__"] {
        let mut rest = text;
        while let Some(start) = rest.find(delim) {
            let after = &rest[start + delim.len()..];
            let name: String = after
                .chars()
                .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
                .collect();
            // `__LBL_FEELS__`: the closing `__` is not part of the name.
            let name = if delim == "__" {
                name.trim_end_matches('_').to_string()
            } else {
                name
            };
            let closed = name.len() >= 2
                && after[name.len()..].starts_with(delim)
                && name.chars().next().is_some_and(|c| c.is_ascii_uppercase());
            if closed {
                let token = format!("{delim}{name}{delim}");
                if !out.contains(&token) && !NOT_BLANKS.contains(&token.as_str()) {
                    out.push(token);
                }
                rest = &after[name.len() + delim.len()..];
            } else {
                rest = after;
            }
        }
    }
    out
}

// ════════════════════════════════════════════════════════════════════════════
//  Where the installed files would be: the package map
// ════════════════════════════════════════════════════════════════════════════

/// Home folders the script fills only with this widget's files: a path into
/// them may be pointed at the package even if the file does not exist yet
/// (a cache the widget writes at runtime). Shared folders (`~/.local/bin`)
/// are pointed only for files the package really has.
const OWN_ROOTS: &[&str] = &[".conky/", ".Conky/", ".config/conky/", ".config/Conky/"];

/// The install destinations of a package, in the package.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageMap {
    /// `(home path, package path)`: a file or a folder.
    pub entries: Vec<(String, String)>,
}

impl PackageMap {
    /// The package path of home path `rel`. `exists` tells whether a package
    /// path is on disk.
    pub fn resolve(&self, rel: &str, exists: &dyn Fn(&str) -> bool) -> Option<String> {
        if let Some((_, p)) = self.entries.iter().find(|(h, _)| h == rel) {
            return Some(p.clone());
        }
        // The longest folder that contains `rel`.
        let mut best: Option<(&str, &str)> = None;
        for (h, p) in &self.entries {
            if rel.starts_with(&format!("{h}/")) && best.is_none_or(|(b, _)| h.len() > b.len()) {
                best = Some((h, p));
            }
        }
        let (h, p) = best?;
        let mapped = join_rel(p, &rel[h.len() + 1..]);
        let own = OWN_ROOTS
            .iter()
            .any(|r| format!("{h}/").starts_with(r) && h.len() + 1 > r.len());
        (own || exists(&mapped)).then_some(mapped)
    }
}

/// The package map of a script: each copied file or folder, and each
/// destination folder whose files all come from one package folder
/// (`~/.config/conky/x` ← `files/config`, `~/.local/bin` ← `files/bin`).
pub fn package_map(script: &Script) -> PackageMap {
    let mut entries: Vec<(String, String)> = Vec::new();
    let add = |entries: &mut Vec<(String, String)>, h: &str, p: &str| {
        if !entries.iter().any(|(eh, _)| eh == h) {
            entries.push((h.to_string(), p.to_string()));
        }
    };
    for a in &script.actions {
        let (src, dest) = match a {
            Action::Copy {
                src: Loc::Pkg(s),
                dest: Loc::Home(d),
                ..
            } => (s, d),
            Action::Fill {
                src: Loc::Pkg(s),
                dest: Some(Loc::Home(d)),
                ..
            } => (s, d),
            _ => continue,
        };
        add(&mut entries, dest, src);
    }
    // Parent folders: all files of one destination folder from one package folder.
    let files = entries.clone();
    let mut parents: Vec<(String, Option<String>)> = Vec::new();
    for (h, p) in &files {
        let (Some((hd, hn)), pd) = (
            h.rsplit_once('/'),
            p.rsplit_once('/')
                .map(|(d, n)| (d.to_string(), n))
                .unwrap_or((String::new(), p.as_str())),
        ) else {
            continue;
        };
        if hn != pd.1 {
            continue;
        }
        match parents.iter_mut().find(|(d, _)| d == hd) {
            Some((_, v)) => {
                if v.as_deref() != Some(pd.0.as_str()) {
                    *v = None;
                }
            }
            None => parents.push((hd.to_string(), Some(pd.0))),
        }
    }
    for (d, p) in parents {
        if let Some(p) = p {
            // The home folder itself is never "the package".
            if !d.is_empty() {
                add(&mut entries, &d, &p);
            }
        }
    }
    PackageMap { entries }
}

// ════════════════════════════════════════════════════════════════════════════
//  The plan for the widget folder
// ════════════════════════════════════════════════════════════════════════════

/// What Rexon does in the widget folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// `(package file, [(blank, text)])`: blanks to fill, in the file itself.
    pub fills: Vec<(String, Vec<(String, String)>)>,
    /// Package files that get the execute bit.
    pub executables: Vec<String>,
    /// The author's launcher (a package file) — Rexon's `start.sh` starts it.
    pub launcher: Option<String>,
    pub map: PackageMap,
    /// What is not done.
    pub skipped: Vec<Skipped>,
}

fn is_autostart(rel: &str) -> bool {
    rel.starts_with(".config/autostart/")
}

/// A value with the home and package marks as text for the widget files:
/// paths into the package are absolute paths in the widget folder.
fn value_text(
    v: &str,
    home: &str,
    dir: &str,
    map: &PackageMap,
    exists: &dyn Fn(&str) -> bool,
) -> Option<String> {
    if !v.contains([HOME, PKG]) {
        return Some(v.to_string());
    }
    let abs = |p: &str| {
        if p.is_empty() {
            dir.to_string()
        } else {
            format!("{dir}/{p}")
        }
    };
    match loc_of(v)? {
        Loc::Pkg(p) => Some(abs(&p)),
        Loc::Home(h) => match map.resolve(&h, exists) {
            Some(p) => Some(abs(&p)),
            None => Some(if h.is_empty() {
                home.to_string()
            } else {
                format!("{home}/{h}")
            }),
        },
        Loc::System(s) => Some(s),
    }
}

/// The plan for package `script` in widget folder `dir`. `read` gives the
/// text of a package file (for the autostart template), `exists` whether a
/// package path is there.
pub fn plan(
    script: &Script,
    home: &str,
    dir: &str,
    read: &dyn Fn(&str) -> Option<String>,
    exists: &dyn Fn(&str) -> bool,
) -> Plan {
    let map = package_map(script);
    let mut p = Plan {
        map: map.clone(),
        skipped: script.skipped.clone(),
        ..Default::default()
    };
    let to_pkg = |l: &Loc| -> Option<String> {
        match l {
            Loc::Pkg(x) => Some(x.clone()),
            Loc::Home(h) => map.resolve(h, exists),
            Loc::System(_) => None,
        }
    };
    for a in &script.actions {
        match a {
            Action::Exec { target } => {
                if let Some(f) = to_pkg(target) {
                    push_unique(&mut p.executables, f);
                }
            }
            Action::Copy {
                src: Loc::Pkg(s),
                dest: Loc::Home(d),
                ..
            } if is_autostart(d) => {
                if let Some(l) = launcher_of(read(s).as_deref(), &[], home, dir, &map, exists) {
                    p.launcher = Some(l);
                }
            }
            Action::Fill { src, dest, subs } => {
                let Some(file) = to_pkg(src) else { continue };
                let mut filled: Vec<(String, String)> = Vec::new();
                for (from, to) in subs {
                    match value_text(to, home, dir, &map, exists) {
                        Some(t) => filled.push((from.clone(), t)),
                        None => push_unique(&mut p.skipped, Skipped::Blank(from.clone())),
                    }
                }
                if matches!(dest, Some(Loc::Home(d)) if is_autostart(d)) {
                    // The author's autostart entry is not written (Rexon has its
                    // own "Start at login"); its launcher becomes the start script.
                    if let Some(l) =
                        launcher_of(read(&file).as_deref(), &filled, home, dir, &map, exists)
                    {
                        p.launcher = Some(l);
                    }
                    continue;
                }
                match p.fills.iter_mut().find(|(f, _)| *f == file) {
                    Some((_, list)) => {
                        for f in filled {
                            if !list.iter().any(|(b, _)| *b == f.0) {
                                list.push(f);
                            }
                        }
                    }
                    None => p.fills.push((file, filled)),
                }
            }
            Action::Copy { .. } => {}
        }
    }
    if let Some(l) = &p.launcher {
        push_unique(&mut p.executables, l.clone());
    }
    p
}

/// The launcher from an autostart template: the program of `Exec=` after the
/// blanks are filled, if it is a package file.
fn launcher_of(
    template: Option<&str>,
    filled: &[(String, String)],
    home: &str,
    dir: &str,
    map: &PackageMap,
    exists: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let text = template?;
    let line = text.lines().find_map(|l| l.trim().strip_prefix("Exec="))?;
    let mut exec = line.trim().to_string();
    for (from, to) in filled {
        exec = exec.replace(from.as_str(), to);
    }
    let prog = exec
        .split_whitespace()
        .next()?
        .trim_matches(['"', '\''])
        .to_string();
    let rel = if let Some(r) = prog.strip_prefix(&format!("{dir}/")) {
        r.to_string()
    } else if let Some(h) = prog
        .strip_prefix("~/")
        .or_else(|| prog.strip_prefix("$HOME/"))
        .or_else(|| prog.strip_prefix(&format!("{home}/")))
    {
        map.resolve(&normalize(h)?, exists)?
    } else {
        return None;
    };
    exists(&rel).then_some(rel)
}

// ════════════════════════════════════════════════════════════════════════════
//  Install paths written in the package's own files
// ════════════════════════════════════════════════════════════════════════════

/// Points paths to the install destinations in `text` at the package:
/// `$HOME/.local/bin/tool` → `$HOME/.config/conky/<id>/files/bin/tool`. The
/// author's way of writing the home folder is kept (`~/`, `$HOME/`,
/// `${HOME}/`, `Path.home() / "…"`). `widget_rel` is the widget folder
/// relative to the home folder. `None` means nothing to change.
pub fn rewrite_install_paths(
    text: &str,
    widget_rel: &str,
    map: &PackageMap,
    exists: &dyn Fn(&str) -> bool,
) -> Option<String> {
    const PREFIXES: &[&str] = &[
        "~/",
        "$HOME/",
        "${HOME}/",
        "\"$HOME\"/",
        "\"${HOME}\"/",
        "Path.home() / \"",
        "Path.home() / '",
    ];
    let end = |c: char| c.is_whitespace() || "'\"`}{)(][,;|<>&$\\=".contains(c);
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    let mut changed = false;
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        let Some(prefix) = PREFIXES.iter().find(|p| rest.starts_with(**p)) else {
            i += rest.chars().next().map_or(1, char::len_utf8);
            continue;
        };
        // `~/` only at the start of a word.
        if *prefix == "~/"
            && text[..i]
                .chars()
                .next_back()
                .is_some_and(|c| !end(c) && c != ':')
        {
            i += 1;
            continue;
        }
        let start = i + prefix.len();
        let path_len = text[start..].find(end).unwrap_or(text.len() - start);
        let raw = &text[start..start + path_len];
        let path = raw.trim_end_matches('/');
        let replaced = normalize(path)
            .filter(|p| !p.is_empty() && !p.starts_with(widget_rel))
            .and_then(|p| map.resolve(&p, exists));
        match replaced {
            Some(pkg) if !widget_rel.contains(|c: char| c.is_whitespace() || "'\"".contains(c)) => {
                out.push_str(&text[last..start]);
                out.push_str(&join_rel(widget_rel, &pkg));
                out.push_str(&raw[path.len()..]);
                last = start + path_len;
                changed = true;
                i = last.max(i + 1);
            }
            _ => i = start.max(i + 1),
        }
    }
    if !changed {
        return None;
    }
    out.push_str(&text[last..]);
    Some(out)
}

// ════════════════════════════════════════════════════════════════════════════
//  Live: preparing the widget folder
// ════════════════════════════════════════════════════════════════════════════

/// The install script of widget folder `dir`, if it has one: a shell script
/// with a known name at the root of the folder.
pub fn installer(io: &dyn LookIo, dir: &str) -> Option<(String, String)> {
    let dir = dir.trim_end_matches('/');
    for name in INSTALLER_NAMES {
        let path = format!("{dir}/{name}");
        let Some(text) = io.read(&path) else { continue };
        if text.len() > SCRIPT_MAX_BYTES || text.trim().is_empty() {
            continue;
        }
        // `install` without an extension must say it is a shell script.
        let shell = name.ends_with(".sh")
            || text.lines().next().is_some_and(|l| {
                l.starts_with("#!") && crate::conky_theme::interpreter(l) != "sh"
                    || l.contains("/sh")
            });
        if shell {
            return Some((path, text));
        }
    }
    None
}

/// Whether widget folder `dir` is an install package: it has an install script
/// that installs or fills files.
pub fn is_package(io: &dyn LookIo, dir: &str) -> bool {
    installer(io, dir).is_some_and(|(_, t)| !parse(&t).actions.is_empty())
}

fn live_exists(dir: &str) -> impl Fn(&str) -> bool + '_ {
    move |rel: &str| {
        std::path::Path::new(&if rel.is_empty() {
            dir.to_string()
        } else {
            format!("{dir}/{rel}")
        })
        .exists()
    }
}

/// The plan for widget folder `dir` on disk; `None` — not an install package.
pub fn live_plan(home: &str, dir: &str) -> Option<(Script, Plan)> {
    let io = crate::animations::SystemIo;
    let dir = dir.trim_end_matches('/');
    let (_, text) = installer(&io, dir)?;
    let script = parse(&text);
    if script.actions.is_empty() {
        return None;
    }
    let exists = live_exists(dir);
    let read = |rel: &str| std::fs::read_to_string(format!("{dir}/{rel}")).ok();
    let p = plan(&script, home, dir, &read, &exists);
    Some((script, p))
}

/// Does in widget folder `dir` what its install script would do, as far as
/// Rexon understands it (see the module description). Returns the changed
/// files. Repeating it changes nothing: filled blanks are gone, bits are set.
pub fn prepare(home: &str, dir: &str) -> Vec<String> {
    let dir = dir.trim_end_matches('/');
    let Some((_, plan)) = live_plan(home, dir) else {
        return Vec::new();
    };
    let mut changed: Vec<String> = Vec::new();
    for (file, subs) in &plan.fills {
        let path = format!("{dir}/{file}");
        let Some(text) = read_text(&path) else {
            continue;
        };
        let mut new = text.clone();
        for (from, to) in subs {
            new = new.replace(from.as_str(), to);
        }
        if new != text && std::fs::write(&path, &new).is_ok() {
            changed.push(path);
        }
    }
    // The install destinations written in the package's own scripts.
    if let Some(widget_rel) = dir.strip_prefix(&format!("{}/", home.trim_end_matches('/'))) {
        let exists = live_exists(dir);
        for path in text_files(dir) {
            let name = path.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
            // The author's scripts describe the install itself, and documents
            // tell the person what the installer does: neither is edited.
            let document = ["readme", "license", "licence", "copying", "changelog"]
                .iter()
                .any(|d| name.starts_with(d))
                || [".md", ".txt", ".html", ".rst"]
                    .iter()
                    .any(|e| name.ends_with(e));
            if name.starts_with("install")
                || name.starts_with("uninstall")
                || name.starts_with("setup")
                || name == crate::de_apply::CONKY_REPAIRS_MARK
                || document
            {
                continue;
            }
            let Some(text) = read_text(&path) else {
                continue;
            };
            if let Some(new) = rewrite_install_paths(&text, widget_rel, &plan.map, &exists) {
                if std::fs::write(&path, new).is_ok() && !changed.contains(&path) {
                    changed.push(path);
                }
            }
        }
    }
    for file in &plan.executables {
        let path = format!("{dir}/{file}");
        set_executable(&path);
    }
    if let Some(launcher) = &plan.launcher {
        let start = format!("{dir}/{}", crate::conky_theme::START_SCRIPT);
        let ours = std::fs::read_to_string(&start)
            .ok()
            .map(|t| is_our_launcher(&t));
        if ours != Some(false) {
            let text = launcher_script(launcher);
            if std::fs::read_to_string(&start).ok().as_deref() != Some(text.as_str())
                && std::fs::write(&start, &text).is_ok()
            {
                set_executable(&start);
                changed.push(start);
            }
        }
    }
    if !changed.is_empty() {
        crate::log_info!(
            "conky",
            "install package prepared without its script: {dir} ({} files)",
            changed.len()
        );
    }
    changed
}

/// Whether a `start.sh` text was written by Rexon ([`LAUNCHER_MARK`]).
pub fn is_our_launcher(text: &str) -> bool {
    text.lines().take(3).any(|l| l.trim() == LAUNCHER_MARK)
}

/// The start script Rexon writes for a package with a launcher.
pub fn launcher_script(launcher: &str) -> String {
    let quoted = format!("'{}'", launcher.replace('\'', "'\\''"));
    format!(
        "#!/bin/sh\n{LAUNCHER_MARK}\n\
         # The author's installer puts this launcher into autostart; Rexon starts\n\
         # the widget with it, from the widget folder.\n\
         exec ./{quoted}\n"
    )
}

fn set_executable(path: &str) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return;
    };
    if !meta.is_file() {
        return;
    }
    let mode = meta.permissions().mode();
    // The execute bit where the read bit is: `install -m 0755` without
    // making anything writable for others.
    let want = mode | ((mode & 0o444) >> 2);
    if want != mode {
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(want));
    }
}

fn read_text(path: &str) -> Option<String> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > TEXT_MAX_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    if bytes.contains(&0) {
        return None;
    }
    String::from_utf8(bytes).ok()
}

/// Regular files of the widget folder (links are not followed).
fn text_files(dir: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![(dir.to_string(), 0usize)];
    let mut seen = 0;
    while let Some((d, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in entries.flatten() {
            seen += 1;
            if seen > MAX_FILES {
                return out;
            }
            let Ok(ft) = e.file_type() else { continue };
            let path = e.path().to_string_lossy().into_owned();
            if ft.is_dir() && depth < 8 {
                stack.push((path, depth + 1));
            } else if ft.is_file() {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

// ════════════════════════════════════════════════════════════════════════════
//  What the widget needs: programs, modules, the session
// ════════════════════════════════════════════════════════════════════════════

/// Programs and Python modules the install script of `dir` checks for or
/// installs, as keys of [`crate::utils::TOOL_PACKAGES`] (`gdbus`,
/// `python3-xlib`) — only those Rexon knows a package for: an unknown name
/// goes into the start notes, not into the start refusal. The Conky
/// program itself is not here (Rexon installs it before any widget).
pub fn requirements(io: &dyn LookIo, dir: &str) -> Vec<String> {
    let Some((_, text)) = installer(io, dir) else {
        return Vec::new();
    };
    known_requirements(&parse(&text)).0
}

/// `(known keys, unknown names)` of a script's requirements.
fn known_requirements(s: &Script) -> (Vec<String>, Vec<String>) {
    let table = crate::utils::TOOL_PACKAGES;
    let mut known: Vec<String> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();
    for p in &s.programs {
        if p == "conky" || p.starts_with("conky") {
            continue;
        }
        if table.iter().any(|(bin, _)| bin == p) {
            push_unique(&mut known, p.clone());
        } else {
            push_unique(&mut unknown, p.clone());
        }
    }
    for m in &s.modules {
        match PYTHON_MODULES.iter().find(|(name, _)| name == m) {
            Some((_, key)) => push_unique(&mut known, key.to_string()),
            None => push_unique(&mut unknown, format!("python3: {m}")),
        }
    }
    for pkg in &s.packages {
        let row = table.iter().find(|(_, pkgs)| {
            pkgs.iter()
                .any(|(_, p)| p.strip_suffix(crate::utils::AUR_ONLY_MARK).unwrap_or(p) == pkg)
        });
        match row {
            Some((bin, _)) => push_unique(&mut known, bin.to_string()),
            None => push_unique(&mut unknown, pkg.clone()),
        }
    }
    (known, unknown)
}

/// Whether requirement `key` ([`requirements`]) is present: a Python module
/// by its folder in the Python library folders, a program in PATH.
pub fn present(io: &dyn LookIo, home: &str, key: &str) -> bool {
    match PYTHON_MODULES.iter().find(|(_, k)| *k == key) {
        Some((module, _)) => python_module_present(io, home, module),
        None => io.have(key),
    }
}

/// A Python module is installed: `<site>/<module>/` or `<site>/<module>.py`
/// in the system or the person's library folders.
pub fn python_module_present(io: &dyn LookIo, home: &str, module: &str) -> bool {
    let mut sites: Vec<String> = vec![
        "/usr/lib/python3/dist-packages".into(),
        "/usr/local/lib/python3/dist-packages".into(),
    ];
    for base in [
        "/usr/lib",
        "/usr/lib64",
        "/usr/local/lib",
        &format!("{home}/.local/lib"),
    ] {
        for d in io.list_dir(base) {
            if d.starts_with("python3") {
                sites.push(format!("{base}/{d}/site-packages"));
                sites.push(format!("{base}/{d}/dist-packages"));
            }
        }
    }
    sites.iter().any(|s| {
        let names = io.list_dir(s);
        names
            .iter()
            .any(|n| n == module || *n == format!("{module}.py"))
    })
}

/// What the README says the widget needs and Rexon can name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Needs {
    /// Made for an X11 session only.
    pub x11_only: bool,
    /// Takes data from a browser extension; the name if the README gives a known one.
    pub browser_extension: Option<Option<String>>,
}

/// Browser extensions widgets name in their READMEs.
const KNOWN_EXTENSIONS: &[&str] = &["WebNowPlaying", "Plasma Browser Integration", "PreMiD"];

/// Reads what a README says the widget needs. Pure.
pub fn readme_needs(text: &str) -> Needs {
    let mut n = Needs::default();
    for line in text.lines() {
        let l = line.to_ascii_lowercase();
        let x11 = l.contains("x11") || l.contains("xorg");
        if x11
            && [
                "session",
                "only",
                "require",
                "needs",
                "need ",
                "uses xlib",
                "x11 desktop",
            ]
            .iter()
            .any(|w| l.contains(w))
        {
            n.x11_only = true;
        }
        if l.contains("wayland")
            && [
                "not supported",
                "doesn't work",
                "does not work",
                "won't work",
                "unsupported",
                "not work",
            ]
            .iter()
            .any(|w| l.contains(w))
        {
            n.x11_only = true;
        }
        if l.contains("browser extension")
            || l.contains("browser add-on")
            || l.contains("browser addon")
            || l.contains("webnowplaying")
        {
            let named = KNOWN_EXTENSIONS
                .iter()
                .find(|e| l.contains(&e.to_ascii_lowercase()))
                .map(|e| e.to_string());
            match &n.browser_extension {
                Some(Some(_)) => {}
                _ => n.browser_extension = Some(named),
            }
        }
    }
    n
}

/// The README of widget folder `dir` (`README.md`, `README`, `readme.txt`…).
fn readme(io: &dyn LookIo, dir: &str) -> Option<String> {
    let mut names = io.list_dir(dir);
    names.sort();
    let name = names
        .into_iter()
        .find(|n| n.to_ascii_lowercase().starts_with("readme"))?;
    io.read(&format!("{dir}/{name}"))
        .filter(|t| t.len() <= SCRIPT_MAX_BYTES)
}

/// The processor of an ELF program file, from its header; `None` — not a
/// program or an unknown processor.
pub fn elf_arch(header: &[u8]) -> Option<&'static str> {
    if header.len() < 20 || &header[..4] != b"\x7fELF" {
        return None;
    }
    let machine = if header[5] == 2 {
        u16::from_be_bytes([header[18], header[19]])
    } else {
        u16::from_le_bytes([header[18], header[19]])
    };
    match machine {
        0x3E => Some("x86_64"),
        0xB7 => Some("aarch64"),
        0x28 => Some("arm"),
        0x03 => Some("x86"),
        0xF3 => Some("riscv64"),
        _ => None,
    }
}

/// Processors of the programs that come with the package (`files/bin/x`).
fn package_programs_arch(dir: &str) -> Vec<&'static str> {
    use std::io::Read;
    let mut out = Vec::new();
    for path in text_files(dir) {
        let Ok(mut f) = std::fs::File::open(&path) else {
            continue;
        };
        let mut head = [0u8; 20];
        if f.read_exact(&mut head).is_ok() {
            if let Some(a) = elf_arch(&head) {
                push_unique(&mut out, a);
            }
        }
    }
    out
}

/// The text for one skipped step.
fn skipped_text(s: &Skipped) -> String {
    match s {
        // TRANSLATORS: %1 is a program name (curl, wget, git).
        Skipped::Download(p) => trf("downloading files from the Internet (%1)", &[p]),
        // TRANSLATORS: %1 is a list of package names.
        Skipped::Packages(list) => trf("installing packages (%1)", &[&list.join(", ")]),
        Skipped::Service(p) => trf("setting up a background service (%1)", &[p]),
        Skipped::Build(p) => trf("building a program (%1)", &[p]),
        Skipped::Runs(p) => trf("running another script (%1)", &[p]),
        Skipped::Settings(p) => trf("changing desktop settings (%1)", &[p]),
        Skipped::SystemFiles(p) => trf("copying files into a system folder (%1)", &[p]),
        Skipped::Blank(b) => trf("filling in %1", &[b]),
        // TRANSLATORS: %1 is a file name.
        Skipped::WritesFile(f) => trf("writing the file %1", &[f]),
        Skipped::Questions => tr("the installer's questions (Rexon took the default answers)"),
        Skipped::Other(p) => trf("the command %1", &[p]),
    }
}

/// Notes for the start result of widget folder `dir`: what of the install
/// script was not done, what the README says the widget needs (an X11
/// session — only in a Wayland session; a browser extension), a program for
/// another processor, a program Rexon could not find. Empty — nothing to say.
pub fn start_notes(io: &dyn LookIo, ctx: &Ctx, dir: &str) -> Vec<String> {
    let dir = dir.trim_end_matches('/');
    let mut notes: Vec<String> = Vec::new();
    let script = installer(io, dir)
        .map(|(_, t)| parse(&t))
        .filter(|s| !s.actions.is_empty() || !s.skipped.is_empty());
    let needs = readme(io, dir)
        .map(|t| readme_needs(&t))
        .unwrap_or_default();
    if let Some(script) = &script {
        let exists = live_exists(dir);
        let read = |rel: &str| io.read(&format!("{dir}/{rel}"));
        let p = plan(script, &ctx.home, dir, &read, &exists);
        let mut items: Vec<String> = p.skipped.iter().map(skipped_text).collect();
        let (_, unknown) = known_requirements(script);
        let missing: Vec<String> = unknown
            .into_iter()
            .filter(|u| {
                if let Some(m) = u.strip_prefix("python3: ") {
                    !python_module_present(io, &ctx.home, m)
                } else {
                    !io.have(u) && !script.packages.contains(u)
                }
            })
            .collect();
        let unknown_packages: Vec<String> = script
            .packages
            .iter()
            .filter(|p| missing.contains(p))
            .cloned()
            .collect();
        if !unknown_packages.is_empty() {
            items.push(skipped_text(&Skipped::Packages(unknown_packages)));
        }
        if !items.is_empty() {
            notes.push(trf(
                // TRANSLATORS: %1 is the installer file name (install.sh), %2 a list of steps.
                "⚠️ Rexon set this widget up by itself, without running the author's installer (%1), and skipped what it doesn't do: %2. If something in the widget doesn't work, this may be why.",
                &[&installer(io, dir).map(|(p, _)| p.rsplit('/').next().unwrap_or("").to_string()).unwrap_or_default(), &items.join("; ")],
            ));
        }
        let programs: Vec<String> = missing
            .into_iter()
            .filter(|m| !script.packages.contains(m))
            .collect();
        if !programs.is_empty() {
            notes.push(trf(
                // TRANSLATORS: %1 is a list of programs or Python modules.
                "⚠️ The widget's installer checks for %1, and Rexon didn't find it on this computer and doesn't know which package has it.",
                &[&programs.join(", ")],
            ));
        }
    }
    if needs.x11_only && ctx.wayland {
        notes.push(tr(
            "⚠️ The author made this widget for an X11 session. In a Wayland session it runs through XWayland, and some of its parts (for example clickable buttons) may not work.",
        ));
    }
    match &needs.browser_extension {
        Some(Some(name)) => notes.push(trf(
            // TRANSLATORS: %1 is the name of a browser extension (WebNowPlaying).
            "ℹ️ The widget takes its data from the %1 browser extension: install it in your browser, otherwise the widget has nothing to show.",
            &[name],
        )),
        Some(None) => notes.push(tr(
            "ℹ️ The widget takes its data from a browser extension (see the widget's description): install it in your browser, otherwise the widget has nothing to show.",
        )),
        None => {}
    }
    if script.is_some() {
        let here = std::env::consts::ARCH;
        let arches = package_programs_arch(dir);
        if !arches.is_empty() && !arches.contains(&here) {
            notes.push(trf(
                // TRANSLATORS: %1 is a processor type (x86_64), %2 this computer's one.
                "⚠️ The widget comes with a program built for %1 processors, and this computer is %2: that part of the widget won't work.",
                &[&arches.join(", "), &here],
            ));
        }
    }
    notes
}

/// A hint for a failed start of widget folder `dir` with conky's reason
/// `reason`, when the failure clearly comes from an install package that is
/// not fully set up: blanks of the installer are still in its files. `None`
/// — not that case.
pub fn failure_hint(io: &dyn LookIo, dir: &str, reason: &str) -> Option<String> {
    let dir = dir.trim_end_matches('/');
    let (name, text) = installer(io, dir)?;
    let script = parse(&text);
    let blanks: Vec<String> = script
        .actions
        .iter()
        .filter_map(|a| {
            if let Action::Fill { subs, .. } = a {
                Some(subs)
            } else {
                None
            }
        })
        .flatten()
        .map(|(b, _)| b.clone())
        .chain(script.skipped.iter().filter_map(|s| {
            if let Skipped::Blank(b) = s {
                Some(b.clone())
            } else {
                None
            }
        }))
        .collect();
    let in_reason = placeholder_tokens(reason);
    let related =
        !in_reason.is_empty() || reason.contains("nil value") || reason.contains("not found");
    if !related {
        return None;
    }
    // Which blanks are still in the package files.
    let mut left: Vec<String> = in_reason.clone();
    for path in text_files(dir) {
        if left.len() >= 3 {
            break;
        }
        if path.rsplit('/').next().is_some_and(|n| {
            n.to_ascii_lowercase().starts_with("install")
                || n.to_ascii_lowercase().starts_with("uninstall")
        }) {
            continue;
        }
        if let Some(t) = read_text(&path) {
            for b in placeholder_tokens(&t) {
                if blanks.contains(&b) || in_reason.contains(&b) {
                    push_unique(&mut left, b);
                }
            }
        }
    }
    if left.is_empty() {
        return None;
    }
    Some(trf(
        // TRANSLATORS: %1 is the installer file name (install.sh), %2 a list of blanks like @CONFIG_DIR@.
        "This widget is an installation package: its files still have blanks (%2) that the author's installer (%1) fills in, and Rexon couldn't fill them in by itself. Tell the widget's author, or look in the widget's description for how to set it up.",
        &[&name.rsplit('/').next().unwrap_or("").to_string(), &left.join(", ")],
    ))
}

/// [`crate::conky_safety::files_note`] for missing files that are really
/// installer blanks (`@CONFIG_DIR@/panel.lua`): `None` when there are none.
pub fn blanks_note(missing: &[String]) -> Option<String> {
    let blanks: Vec<String> =
        missing
            .iter()
            .flat_map(|m| placeholder_tokens(m))
            .fold(Vec::new(), |mut v, b| {
                push_unique(&mut v, b);
                v
            });
    (!blanks.is_empty()).then(|| {
        trf(
            // TRANSLATORS: %1 is a list of blanks like @CONFIG_DIR@.
            "⚠️ The widget isn't fully set up: its files still have blanks (%1) that only the author's installer fills in.",
            &[&blanks.join(", ")],
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The install script of "YouTube Music Conky" 1.0.0 (dshep79, MIT, from
    /// the store), lines as they are.
    const YT_INSTALL: &str = r#"#!/bin/sh

set -eu

package_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
config_dir="${HOME}/.config/conky/youtube-music"
bin_dir="${HOME}/.local/bin"
autostart_dir="${HOME}/.config/autostart"

missing=""
for command in conky python3 gdbus; do
    if ! command -v "$command" >/dev/null 2>&1; then
        missing="${missing} ${command}"
    fi
done

if ! python3 -c "import Xlib" >/dev/null 2>&1; then
    missing="${missing} python3-xlib"
fi

if [ -n "$missing" ]; then
    printf 'Missing dependencies:%s\n' "$missing" >&2
    printf '%s\n' "Install them with your distribution's package manager, then run this installer again." >&2
    exit 1
fi

machine=$(uname -m)
case "$machine" in
    x86_64|amd64) ;;
    *)
        printf '%s\n' "This package includes an x86-64 wnpcli binary; detected architecture: $machine" >&2
        exit 1
        ;;
esac

mkdir -p "$config_dir" "$bin_dir" "$autostart_dir"

install -m 0755 "$package_dir/files/bin/wnpcli" "$bin_dir/wnpcli"
install -m 0755 "$package_dir/files/bin/youtube-music-conky" "$bin_dir/youtube-music-conky"
install -m 0755 "$package_dir/files/config/click-handler.py" "$config_dir/click-handler.py"
install -m 0755 "$package_dir/files/config/now-playing.sh" "$config_dir/now-playing.sh"

sed \
    -e "s|@CONFIG_DIR@|${config_dir}|g" \
    "$package_dir/files/config/conky.conf" > "$config_dir/conky.conf"
chmod 0644 "$config_dir/conky.conf"

sed \
    -e "s|@WNPCLI@|${bin_dir}/wnpcli|g" \
    "$package_dir/files/config/music-panel.lua" > "$config_dir/music-panel.lua"
chmod 0644 "$config_dir/music-panel.lua"

sed \
    -e "s|@LAUNCHER@|${bin_dir}/youtube-music-conky|g" \
    "$package_dir/files/youtube-music-conky.desktop.in" \
    > "$autostart_dir/youtube-music-conky.desktop"
chmod 0644 "$autostart_dir/youtube-music-conky.desktop"

printf '%s\n' "YouTube Music Conky installed."
"#;

    const YT_README: &str = "## Requirements\n\n- Linux on x86-64\n- An X11 desktop session\n- Conky with Cairo and Xlib support\n\
        - Python 3 with `python-xlib`\n- A WebNowPlaying-compatible browser extension connected to YouTube Music\n\n\
        The control buttons\nrequire X11 because the click handler uses Xlib.\n";

    fn pkg(r: &str) -> Loc {
        Loc::Pkg(r.into())
    }
    fn home(r: &str) -> Loc {
        Loc::Home(r.into())
    }

    #[test]
    fn youtube_script_is_understood() {
        let s = parse(YT_INSTALL);
        assert_eq!(s.programs, ["conky", "python3", "gdbus"]);
        assert_eq!(s.modules, ["Xlib"]);
        assert!(s.skipped.is_empty(), "{:?}", s.skipped);
        assert!(s.actions.contains(&Action::Copy {
            src: pkg("files/bin/wnpcli"),
            dest: home(".local/bin/wnpcli"),
            contents: false
        }));
        assert!(s.actions.contains(&Action::Exec {
            target: home(".local/bin/wnpcli")
        }));
        assert!(s.actions.contains(&Action::Fill {
            src: pkg("files/config/conky.conf"),
            dest: Some(home(".config/conky/youtube-music/conky.conf")),
            subs: vec![(
                "@CONFIG_DIR@".into(),
                format!("{HOME}/.config/conky/youtube-music")
            )],
        }));
        assert!(s.actions.contains(&Action::Fill {
            src: pkg("files/youtube-music-conky.desktop.in"),
            dest: Some(home(".config/autostart/youtube-music-conky.desktop")),
            subs: vec![(
                "@LAUNCHER@".into(),
                format!("{HOME}/.local/bin/youtube-music-conky")
            )],
        }));
        // `chmod 0644` adds no execute bit.
        assert!(!s.actions.contains(&Action::Exec {
            target: home(".config/conky/youtube-music/conky.conf")
        }));
    }

    #[test]
    fn youtube_plan_points_into_widget_folder() {
        let s = parse(YT_INSTALL);
        let dir = "/h/.config/conky/yt";
        let files = [
            "files/bin/wnpcli",
            "files/bin/youtube-music-conky",
            "files/config/conky.conf",
            "files/config/music-panel.lua",
            "files/config/click-handler.py",
            "files/config/now-playing.sh",
            "files/youtube-music-conky.desktop.in",
        ];
        let exists = |r: &str| files.contains(&r) || r == "files/bin" || r == "files/config";
        let read = |r: &str| {
            (r == "files/youtube-music-conky.desktop.in")
                .then(|| "[Desktop Entry]\nExec=@LAUNCHER@\n".to_string())
        };
        let p = plan(&s, "/h", dir, &read, &exists);
        assert_eq!(
            p.fills,
            vec![
                (
                    "files/config/conky.conf".to_string(),
                    vec![("@CONFIG_DIR@".to_string(), format!("{dir}/files/config"))]
                ),
                (
                    "files/config/music-panel.lua".to_string(),
                    vec![("@WNPCLI@".to_string(), format!("{dir}/files/bin/wnpcli"))]
                ),
            ]
        );
        assert_eq!(p.launcher.as_deref(), Some("files/bin/youtube-music-conky"));
        for f in [
            "files/bin/wnpcli",
            "files/bin/youtube-music-conky",
            "files/config/click-handler.py",
            "files/config/now-playing.sh",
        ] {
            assert!(
                p.executables.iter().any(|e| e == f),
                "{f}: {:?}",
                p.executables
            );
        }
        assert!(p.skipped.is_empty(), "{:?}", p.skipped);
    }

    /// The launcher and helper scripts name the install destinations; they are
    /// pointed at the package, keeping the author's way of writing home.
    #[test]
    fn install_paths_in_scripts_point_at_package() {
        let map = package_map(&parse(YT_INSTALL));
        let exists = |r: &str| {
            [
                "files/bin/wnpcli",
                "files/config/conky.conf",
                "files/config/click-handler.py",
            ]
            .contains(&r)
        };
        let w = ".config/conky/yt";
        let fix = |t: &str| rewrite_install_paths(t, w, &map, &exists);
        assert_eq!(
            fix("wnpcli=\"${HOME}/.local/bin/wnpcli\"").as_deref(),
            Some("wnpcli=\"${HOME}/.config/conky/yt/files/bin/wnpcli\"")
        );
        assert_eq!(
            fix("config=\"${HOME}/.config/conky/youtube-music/conky.conf\"").as_deref(),
            Some("config=\"${HOME}/.config/conky/yt/files/config/conky.conf\"")
        );
        assert_eq!(
            fix("WNPCLI=\"${WNPCLI:-$HOME/.local/bin/wnpcli}\"").as_deref(),
            Some("WNPCLI=\"${WNPCLI:-$HOME/.config/conky/yt/files/bin/wnpcli}\"")
        );
        assert_eq!(
            fix("WNPCLI = str(Path.home() / \".local/bin/wnpcli\")").as_deref(),
            Some("WNPCLI = str(Path.home() / \".config/conky/yt/files/bin/wnpcli\")")
        );
        // A program in the shared folder that the package does not have stays.
        assert_eq!(fix("x=~/.local/bin/other-tool"), None);
        // A file the widget writes at runtime in its own folder goes along.
        assert_eq!(
            fix("cache=~/.config/conky/youtube-music/cache.txt").as_deref(),
            Some("cache=~/.config/conky/yt/files/config/cache.txt")
        );
        // Repeating changes nothing.
        let once = fix("a=\"$HOME/.local/bin/wnpcli\"").unwrap();
        assert_eq!(fix(&once), None);
    }

    #[test]
    fn other_script_forms() {
        let s = parse(
            "#!/bin/bash\nDIR=\"$(cd \"$(dirname \"${BASH_SOURCE[0]}\")\" && pwd)\"\nDEST=${XDG_CONFIG_HOME:-$HOME/.config}/conky/Neon\n\
             mkdir -p \"$DEST\"\ncp -r \"$DIR\"/scripts \"$DEST\"\ncp \"$DIR/neon.conf\" \"$DEST/\"\n\
             sed -i \"s#%HOME%#$HOME#g\" \"$DEST/neon.conf\"\nchmod +x \"$DEST\"/scripts/*.sh\n\
             cat > \"$DEST/env\" <<EOF\nrm -rf /\nEOF\nsudo apt install -y lm-sensors curl conky-all\npip3 install --user requests weird-mod\n\
             wget -q https://example.org/x.tar.gz\nsystemctl --user enable neon.service\n",
        );
        assert!(s.actions.contains(&Action::Copy {
            src: pkg("scripts"),
            dest: home(".config/conky/Neon/scripts"),
            contents: false
        }));
        assert!(s.actions.contains(&Action::Copy {
            src: pkg("neon.conf"),
            dest: home(".config/conky/Neon/neon.conf"),
            contents: false
        }));
        assert!(s.actions.contains(&Action::Fill {
            src: home(".config/conky/Neon/neon.conf"),
            dest: None,
            subs: vec![("%HOME%".into(), HOME.to_string())],
        }));
        assert_eq!(s.packages, ["lm-sensors", "curl"]);
        assert_eq!(s.modules, ["requests"]);
        assert!(s
            .skipped
            .contains(&Skipped::Packages(vec!["pip: weird-mod".into()])));
        assert!(s.skipped.contains(&Skipped::Download("wget".into())));
        assert!(s.skipped.contains(&Skipped::Service("systemctl".into())));
        // The here-document body is data: `rm -rf /` is not read as a command.
        assert!(
            s.skipped.contains(&Skipped::WritesFile("env".into())),
            "{:?}",
            s.skipped
        );
        let (known, unknown) = known_requirements(&s);
        assert!(
            known.contains(&"sensors".to_string())
                && known.contains(&"curl".to_string())
                && known.contains(&"python3-requests".to_string()),
            "{known:?}"
        );
        assert!(unknown.is_empty(), "{unknown:?}");
        // The in-place fill goes into the package file; `%HOME%` is the home folder.
        let exists = |r: &str| ["neon.conf", "scripts"].contains(&r);
        let p = plan(&s, "/h", "/h/.config/conky/neon-pkg", &|_| None, &exists);
        assert_eq!(
            p.fills,
            vec![(
                "neon.conf".to_string(),
                vec![("%HOME%".to_string(), "/h".to_string())]
            )]
        );
    }

    /// An interactive configurator (lines from "Mike TimeStats Conky"): the
    /// questions are not asked, the default branch of `case` gives the values.
    #[test]
    fn configurator_takes_default_answers() {
        let s = parse(
            "SCRIPT_DIR=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\nDEST=\"$HOME/.conky/Mike\"\n\
             read -p \"  Choice [1-8] (default 1): \" COLOR_CHOICE\nCOLOR_CHOICE=\"${COLOR_CHOICE:-1}\"\n\
             case \"$COLOR_CHOICE\" in\n  2) ACCENT=\"\\${color 4d84f4}\" ;;\n  *) ACCENT=\"\" ;;  # White\nesac\n\
             case \"$LANG_CHOICE\" in\n  2) LOCALE=\"es_MX.UTF-8\"; FEEL=\"Sensación:\" ;;\n  *) LOCALE=\"en_US.UTF-8\"; FEEL=\"Feels:\" ;;\nesac\n\
             mkdir -p \"$DEST\"\ncp \"$SCRIPT_DIR/Mike_TimeStats\" \"$DEST/Mike_TimeStats\"\nCONFIG=\"$DEST/Mike_TimeStats\"\n\
             sed -i \"s|__ACCENT_COLOR__|$ACCENT|g\" \"$CONFIG\"\nsed -i \"s|__LOCALE__|$LOCALE|g\" \"$CONFIG\"\nsed -i \"s|__LBL_FEELS__|$FEEL|g\" \"$CONFIG\"\n",
        );
        assert!(s.skipped.contains(&Skipped::Questions), "{:?}", s.skipped);
        let p = plan(&s, "/h", "/h/.config/conky/mike", &|_| None, &|r| {
            r == "Mike_TimeStats"
        });
        assert_eq!(
            p.fills,
            vec![(
                "Mike_TimeStats".to_string(),
                vec![
                    ("__ACCENT_COLOR__".to_string(), String::new()),
                    // `$LANG_CHOICE` is never read: its branch is unknown, the blank stays.
                ]
            )]
        );
        assert!(
            p.skipped.contains(&Skipped::Blank("__LOCALE__".into()))
                && p.skipped.contains(&Skipped::Blank("__LBL_FEELS__".into())),
            "{:?}",
            p.skipped
        );
    }

    /// A multi-line quoted Python check and an array (lines from "Ardana").
    #[test]
    fn multiline_quote_and_array() {
        let s = parse(
            "if ! python3 -c \"\nimport gi\ngi.require_version('Gtk', '3.0')\nfrom gi.repository import Gtk\n\" >/dev/null 2>&1; then\n  exit 1\nfi\n\
             REQUIRED_FILES=(\n    \"$ARDANA_DIR/x.lua\"\n    \"$ARDANA_DIR/y.sh\"\n)\nREQUIRED_FILES+=(\n  \"z\"\n)\n\
             case \"$(uname -m)\" in\n  x86_64|amd64) ;;\n  *) echo no; exit 1 ;;\nesac\n",
        );
        assert_eq!(s.modules, ["gi"]);
        assert!(s.skipped.is_empty(), "{:?}", s.skipped);
    }

    #[test]
    fn unknown_value_leaves_blank_and_says_so() {
        let s = parse("sed -e \"s|@KEY@|$API_KEY|g\" in.conf > \"$HOME/.conky/x/out.conf\"\n");
        assert!(
            s.skipped.contains(&Skipped::Blank("@KEY@".into())),
            "{:?}",
            s.skipped
        );
        assert!(s.actions.is_empty());
    }

    #[test]
    fn sed_substitutions() {
        assert_eq!(
            parse_substitutions("s|@A@|x|g"),
            Some(vec![("@A@".into(), "x".into())])
        );
        assert_eq!(
            parse_substitutions("s/\\/home\\/me/\\/opt/g"),
            Some(vec![("/home/me".into(), "/opt".into())])
        );
        assert_eq!(
            parse_substitutions("s|@A@|[&]|g; s|@B@|y|"),
            Some(vec![
                ("@A@".into(), "[@A@]".into()),
                ("@B@".into(), "y".into())
            ])
        );
        assert_eq!(
            parse_substitutions("s|^a.*$|x|g"),
            None,
            "a regular expression is not a blank"
        );
        assert_eq!(parse_substitutions("/foo/d"), None);
        assert_eq!(parse_substitutions("s|a|b|2"), None);
    }

    #[test]
    fn placeholders() {
        assert_eq!(
            placeholder_tokens("lua script '@CONFIG_DIR@/music-panel.lua' not found"),
            ["@CONFIG_DIR@"]
        );
        assert_eq!(
            placeholder_tokens("%WNPCLI% and @X1@"),
            ["@X1@", "%WNPCLI%"]
        );
        assert!(placeholder_tokens("mail me@host.org, 50% off 20%").is_empty());
        assert_eq!(
            placeholder_tokens("city = \"__CITY__\" -- __init__ __A_B__"),
            ["__CITY__", "__A_B__"]
        );
        assert!(placeholder_tokens("pactl get-sink-volume @DEFAULT_SINK@").is_empty());
        assert!(blanks_note(&["@CONFIG_DIR@/music-panel.lua".into()])
            .unwrap()
            .contains("@CONFIG_DIR@"));
        assert_eq!(blanks_note(&["./x.lua".into()]), None);
    }

    /// The start note of the health check tells a blank from a lost file.
    #[test]
    fn files_note_names_blanks() {
        let h = crate::conky_safety::Health {
            missing_files: vec!["./rings.lua".into(), "@CONFIG_DIR@/music-panel.lua".into()],
            ..Default::default()
        };
        let note = crate::conky_safety::files_note(&h).unwrap();
        assert!(
            note.contains("./rings.lua") && note.contains("@CONFIG_DIR@"),
            "{note}"
        );
        assert!(
            !note.contains("@CONFIG_DIR@/music-panel.lua"),
            "a blank is not listed as a lost file: {note}"
        );
    }

    #[test]
    fn readme_needs_found() {
        let n = readme_needs(YT_README);
        assert!(n.x11_only);
        assert_eq!(n.browser_extension, Some(Some("WebNowPlaying".to_string())));
        let n = readme_needs("A clock.\nWorks everywhere.\n");
        assert_eq!(n, Needs::default());
        assert!(readme_needs("Note: Wayland is not supported.").x11_only);
    }

    #[test]
    fn elf_header() {
        let mut h = vec![0x7f, b'E', b'L', b'F', 2, 1];
        h.resize(20, 0);
        h[18] = 0x3E;
        assert_eq!(elf_arch(&h), Some("x86_64"));
        h[18] = 0xB7;
        assert_eq!(elf_arch(&h), Some("aarch64"));
        assert_eq!(elf_arch(b"#!/bin/sh\necho hi there"), None);
    }

    #[test]
    fn launcher_script_is_marked() {
        let t = launcher_script("files/bin/it's");
        assert!(is_our_launcher(&t));
        assert!(t.contains("exec ./'files/bin/it'\\''s'"), "{t}");
        assert!(!is_our_launcher("#!/bin/sh\nconky -c x\n"));
    }

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("rexon-conky-package-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn put(root: &std::path::Path, rel: &str, text: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// The whole package on disk: blanks filled, paths pointed, bits set,
    /// `start.sh` written; nothing outside the widget folder; a repeat changes
    /// nothing; an author's `start.sh` is never replaced.
    #[test]
    fn prepare_youtube_package_on_disk() {
        use std::os::unix::fs::PermissionsExt;
        let h = tmp("yt");
        let home = h.to_string_lossy().into_owned();
        let w = h.join(".config/conky/youtube-music-conky-1.0.0");
        put(&w, "install.sh", YT_INSTALL);
        put(
            &w,
            "uninstall.sh",
            "config_dir=\"${HOME}/.config/conky/youtube-music\"\nrm -rf \"$config_dir\"\n",
        );
        put(&w, "README.md", &format!("{YT_README}\nThen start the widget immediately with:\n\n    ~/.local/bin/youtube-music-conky\n"));
        put(&w, "files/bin/wnpcli", "\x7fELF-not-really");
        put(&w, "files/bin/youtube-music-conky", "#!/bin/sh\nwnpcli=\"${HOME}/.local/bin/wnpcli\"\nconfig=\"${HOME}/.config/conky/youtube-music/conky.conf\"\nconky -c \"$config\" &\n");
        put(&w, "files/config/conky.conf", "conky.config = {\n    lua_load = '@CONFIG_DIR@/music-panel.lua',\n};\nconky.text = [[\n]];\n");
        put(
            &w,
            "files/config/music-panel.lua",
            "require(\"cairo\")\nlocal cfg = { cli = \"@WNPCLI@\" }\n",
        );
        put(
            &w,
            "files/config/click-handler.py",
            "#!/usr/bin/env python3\nWNPCLI = str(Path.home() / \".local/bin/wnpcli\")\n",
        );
        put(
            &w,
            "files/config/now-playing.sh",
            "#!/usr/bin/env bash\nWNPCLI=\"${WNPCLI:-$HOME/.local/bin/wnpcli}\"\n",
        );
        put(
            &w,
            "files/youtube-music-conky.desktop.in",
            "[Desktop Entry]\nExec=@LAUNCHER@\n",
        );
        let dir = w.to_string_lossy().into_owned();
        let changed = prepare(&home, &dir);
        let read = |r: &str| std::fs::read_to_string(w.join(r)).unwrap();
        assert!(read("files/config/conky.conf")
            .contains(&format!("lua_load = '{dir}/files/config/music-panel.lua'")));
        assert!(read("files/config/music-panel.lua")
            .contains(&format!("cli = \"{dir}/files/bin/wnpcli\"")));
        assert!(read("files/bin/youtube-music-conky")
            .contains("${HOME}/.config/conky/youtube-music-conky-1.0.0/files/bin/wnpcli"));
        assert!(read("files/bin/youtube-music-conky")
            .contains("${HOME}/.config/conky/youtube-music-conky-1.0.0/files/config/conky.conf"));
        assert!(read("files/config/click-handler.py").contains(
            "Path.home() / \".config/conky/youtube-music-conky-1.0.0/files/bin/wnpcli\""
        ));
        assert!(read("files/config/now-playing.sh")
            .contains("$HOME/.config/conky/youtube-music-conky-1.0.0/files/bin/wnpcli"));
        // The author's scripts are not edited, the autostart template stays a template.
        assert_eq!(read("install.sh"), YT_INSTALL);
        assert!(
            read("README.md").contains("~/.local/bin/youtube-music-conky"),
            "documents are not edited"
        );
        assert!(read("uninstall.sh").contains("${HOME}/.config/conky/youtube-music\""));
        assert!(read("files/youtube-music-conky.desktop.in").contains("@LAUNCHER@"));
        let start = read("start.sh");
        assert!(
            is_our_launcher(&start) && start.contains("exec ./'files/bin/youtube-music-conky'"),
            "{start}"
        );
        for f in [
            "files/bin/wnpcli",
            "files/bin/youtube-music-conky",
            "files/config/click-handler.py",
            "start.sh",
        ] {
            let mode = std::fs::metadata(w.join(f)).unwrap().permissions().mode();
            assert!(mode & 0o100 != 0, "{f}: {mode:o}");
        }
        assert!(
            !h.join(".local/bin").exists()
                && !h.join(".config/autostart").exists()
                && !h.join(".config/conky/youtube-music").exists()
        );
        assert!(changed.len() >= 6, "{changed:?}");
        assert!(prepare(&home, &dir).is_empty(), "a repeat changes nothing");
        // The widget's requirements for the health check.
        let io = crate::animations::SystemIo;
        assert_eq!(
            requirements(&io, &dir),
            ["python3", "gdbus", "python3-xlib"]
        );
        // An author's start.sh is not replaced.
        put(
            &w,
            "start.sh",
            "#!/bin/sh\nexec conky -c files/config/conky.conf\n",
        );
        prepare(&home, &dir);
        assert_eq!(
            read("start.sh"),
            "#!/bin/sh\nexec conky -c files/config/conky.conf\n"
        );
        let _ = std::fs::remove_dir_all(&h);
    }

    /// Notes and the failure hint: the X11 note only in a Wayland session;
    /// the hint only while blanks are left.
    #[test]
    fn notes_and_failure_hint() {
        let h = tmp("notes");
        let w = h.join("w");
        put(&w, "install.sh", "sed -e \"s|@CONFIG_DIR@|$SECRET_DIR|g\" files/conky.conf > \"$HOME/.conky/x/conky.conf\"\ncurl -o x https://e.org\n");
        put(&w, "README", YT_README);
        put(
            &w,
            "files/conky.conf",
            "conky.config = { lua_load = '@CONFIG_DIR@/p.lua' }\n",
        );
        let dir = w.to_string_lossy().into_owned();
        let io = crate::animations::SystemIo;
        let ctx = Ctx {
            home: h.to_string_lossy().into_owned(),
            xdg_config_home: None,
            wayland: true,
            de: String::new(),
        };
        let notes = start_notes(&io, &ctx, &dir).join("\n");
        assert!(
            notes.contains("install.sh")
                && notes.contains("curl")
                && notes.contains("@CONFIG_DIR@"),
            "{notes}"
        );
        assert!(
            notes.contains("X11") && notes.contains("WebNowPlaying"),
            "{notes}"
        );
        let x11 = Ctx {
            wayland: false,
            ..ctx.clone()
        };
        assert!(!start_notes(&io, &x11, &dir)
            .join("\n")
            .contains("X11 session"));
        let hint = failure_hint(&io, &dir, "lua script '@CONFIG_DIR@/p.lua' not found").unwrap();
        assert!(
            hint.contains("@CONFIG_DIR@") && hint.contains("install.sh"),
            "{hint}"
        );
        assert_eq!(failure_hint(&io, &dir, "syntax error near '='"), None);
        // No installer — no hint, even with a nil value.
        assert_eq!(
            failure_hint(&io, &h.to_string_lossy(), "attempt to call a nil value"),
            None
        );
        let _ = std::fs::remove_dir_all(&h);
    }
}
