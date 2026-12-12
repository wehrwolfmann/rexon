//! Dangerous directives and the health of a Conky widget (the Conky
//! Manager parity plan, items 42 and 40).
//!
//! A Conky widget is not a picture: a settings file can run commands
//! (`${exec…}`, `${execi…}`, `${texeci…}`), load Lua scripts
//! (`lua_load`, and in them `os.execute`, `io.popen`) and go online
//! (`${curl}`, `${rss}`, `${weather}`). A theme downloaded from the store does this
//! with the person's rights. So before the FIRST launch of such a widget Rexon
//! shows what exactly it runs, and starts it only with permission.
//!
//! The permission is remembered by the fingerprint (SHA-256) of the widget's code files: the settings
//! files, Lua and shell scripts, files its commands
//! reference. Editing any of them means the question again, with the explanation "the files
//! have changed". Data the widget writes into its own directory (a weather cache,
//! pictures) does not touch the fingerprint — otherwise the question would come at every launch.
//!
//! Permissions live in `~/.config/rexon/conky-trust.json`.
//!
//! The same parsing also answers "what the widget is missing" ([`health`]):
//! scripts it references and programs from its commands — with a package
//! for the distribution family, to install it before the launch (without a question:
//! the protection is the polkit password window; if it did not install, the widget does not start, see
//! [`start_plan`]).
//!
//! Parsing — without running Lua: comments are cut out, strings stay as
//! they are, directives are searched for in the remaining text. The goal is to honestly show
//! the person the commands, not to prove safety: a command assembled by
//! a script from strings (`local cmd = 'cava -p ' .. CONF` → `io.popen(cmd)`)
//! is shown as text, where the parts unknown at parse time are "…"; with no strings at all
//! — as a call `os.execute(…)` with an expression.

use sha2::{Digest, Sha256};

use crate::animations::LookIo;
use crate::de_apply::Ctx;
use crate::i18n::{ntr, tr, trf};

/// What the widget does besides drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiskKind {
    /// Runs a shell command.
    Command,
    /// Loads a Lua script.
    LuaScript,
    /// Downloads from the internet.
    Network,
}

/// One dangerous directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Risk {
    pub kind: RiskKind,
    /// A command, script or address — as written in the file.
    pub what: String,
    /// The file where the directive is: relative to the widget directory (outside it —
    /// the full path).
    pub file: String,
}

/// Directives with a command: `(name, the first argument is an interval)`.
const COMMAND_DIRECTIVES: &[(&str, bool)] = &[
    ("exec", false),
    ("execp", false),
    ("execbar", false),
    ("execgauge", false),
    ("execgraph", false),
    ("execi", true),
    ("execpi", true),
    ("execibar", true),
    ("execigauge", true),
    ("execigraph", true),
    ("texeci", true),
    ("texecpi", true),
];

/// Directives that download: the first argument is an address.
const NETWORK_DIRECTIVES: &[&str] = &["curl", "rss", "weather", "weather_forecast"];

/// Code file extensions: editing them changes the widget's behavior.
const CODE_EXTS: &[&str] = &[
    "lua", "sh", "bash", "zsh", "py", "pl", "rb", "js", "php", "tcl", "awk", "sed",
];

/// The traversal depth of the widget directory.
const MAX_DEPTH: usize = 6;

/// We do not look at more code files than this (a widget archive with thousands of files is no longer
/// a widget; the fingerprint changes anyway when the first ones are edited).
const MAX_FILES: usize = 400;

// ============================================================================
// Widget files
// ============================================================================

/// The widget directory and its settings files.
struct Widget {
    /// The full path of the widget (a directory or a single file) — the permission key.
    path: String,
    /// The directory paths in messages are written relative to.
    base: String,
    confs: Vec<String>,
}

fn widget(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Widget {
    let path = crate::conky_scan::widget_path(ctx, id);
    let is_dir = !io.list_dir(&path).is_empty();
    let base = if is_dir {
        path.clone()
    } else {
        crate::de_apply::conky_work_dir(&path).to_string()
    };
    let primary = if crate::conky_scan::is_found_name(id) {
        None
    } else {
        crate::de_apply::conky_conf(io, ctx, id)
    };
    let confs = crate::conky_scan::widget_confs(io, ctx, id, primary);
    Widget { path, base, confs }
}

fn rel(base: &str, path: &str) -> String {
    path.strip_prefix(&format!("{}/", base.trim_end_matches('/')))
        .map(str::to_string)
        .unwrap_or_else(|| path.to_string())
}

fn ext_of(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default()
}

/// All text files of the widget directory (without `.git`).
fn walk(io: &dyn LookIo, dir: &str, depth: usize, out: &mut Vec<String>) {
    for name in io.list_dir(dir) {
        if out.len() >= MAX_FILES {
            return;
        }
        let path = format!("{dir}/{name}");
        if !io.list_dir(&path).is_empty() {
            if depth < MAX_DEPTH && name != ".git" {
                walk(io, &path, depth + 1, out);
            }
        } else {
            out.push(path);
        }
    }
}

/// A path from a directive — to a file on disk. conky and its commands work from
/// the settings file's folder (`de_apply::conky_work_dir`), `~` is the home
/// directory. A bare name without a slash is a program from PATH, not a file.
fn resolve(ctx: &Ctx, work_dir: &str, token: &str) -> Option<String> {
    let t = token.trim_matches(|c| c == '"' || c == '\'');
    if let Some(rest) = t.strip_prefix("~/") {
        return Some(format!("{}/{rest}", ctx.home.trim_end_matches('/')));
    }
    if let Some(rest) = t
        .strip_prefix("$HOME/")
        .or_else(|| t.strip_prefix("${HOME}/"))
    {
        return Some(format!("{}/{rest}", ctx.home.trim_end_matches('/')));
    }
    if t.starts_with('/') {
        return Some(t.to_string());
    }
    if t.contains('/') && !t.contains("://") {
        let t = t.strip_prefix("./").unwrap_or(t);
        return Some(format!("{}/{t}", work_dir.trim_end_matches('/')));
    }
    None
}

// ============================================================================
// Parsing
// ============================================================================

/// The `=` level of a Lua long bracket at position `i` (`[[` — 0, `[==[` — 2).
fn long_bracket(b: &[u8], i: usize) -> Option<usize> {
    if b.get(i) != Some(&b'[') {
        return None;
    }
    let mut j = i + 1;
    while b.get(j) == Some(&b'=') {
        j += 1;
    }
    (b.get(j) == Some(&b'[')).then_some(j - i - 1)
}

/// The end of a long bracket of level `level` started at `i`: the position after `]=*]`.
fn long_end(b: &[u8], i: usize, level: usize) -> usize {
    let close: Vec<u8> = std::iter::once(b']')
        .chain(std::iter::repeat_n(b'=', level))
        .chain(std::iter::once(b']'))
        .collect();
    let start = i + level + 2;
    b[start.min(b.len())..]
        .windows(close.len())
        .position(|w| w == close.as_slice())
        .map(|p| start + p + close.len())
        .unwrap_or(b.len())
}

/// Lua text without comments: comments are replaced with spaces (newlines
/// stay), strings — as they were.
fn strip_lua_comments(text: &str) -> String {
    let b = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    let blank = |out: &mut Vec<u8>, part: &[u8]| {
        out.extend(part.iter().map(|&c| if c == b'\n' { b'\n' } else { b' ' }));
    };
    while i < b.len() {
        let c = b[i];
        if c == b'-' && b.get(i + 1) == Some(&b'-') {
            let end = match long_bracket(b, i + 2) {
                Some(level) => long_end(b, i + 2, level),
                None => b[i..]
                    .iter()
                    .position(|&c| c == b'\n')
                    .map(|p| i + p)
                    .unwrap_or(b.len()),
            };
            blank(&mut out, &b[i..end]);
            i = end;
        } else if let Some(level) = long_bracket(b, i) {
            let end = long_end(b, i, level);
            out.extend_from_slice(&b[i..end]);
            i = end;
        } else if c == b'"' || c == b'\'' {
            let mut j = i + 1;
            while j < b.len() && b[j] != c && b[j] != b'\n' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            let end = (j + 1).min(b.len());
            out.extend_from_slice(&b[i..end]);
            i = end;
        } else {
            out.push(c);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

/// A Lua string literal from position `i` (spaces before it are skipped):
/// `(contents, position after)`.
fn lua_string_at(s: &str, i: usize) -> Option<(String, usize)> {
    let b = s.as_bytes();
    let mut i = i;
    while b.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
        i += 1;
    }
    let q = *b.get(i)?;
    if q == b'"' || q == b'\'' {
        let mut j = i + 1;
        let mut val: Vec<u8> = Vec::new();
        while j < b.len() && b[j] != q && b[j] != b'\n' {
            if b[j] == b'\\' && j + 1 < b.len() {
                val.push(b[j + 1]);
                j += 2;
            } else {
                val.push(b[j]);
                j += 1;
            }
        }
        return Some((
            String::from_utf8_lossy(&val).into_owned(),
            (j + 1).min(b.len()),
        ));
    }
    let level = long_bracket(b, i)?;
    let end = long_end(b, i, level);
    let inner_start = (i + level + 2).min(end);
    let inner_end = end.saturating_sub(level + 2).max(inner_start);
    Some((s[inner_start..inner_end].to_string(), end))
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Positions of the whole word `word` (not part of another name).
fn word_positions<'a>(s: &'a str, word: &'a str) -> impl Iterator<Item = usize> + 'a {
    let b = s.as_bytes();
    s.match_indices(word).map(|(p, _)| p).filter(move |&p| {
        (p == 0 || !is_ident(b[p - 1]) && b[p - 1] != b'.')
            && b.get(p + word.len()).is_none_or(|&c| !is_ident(c))
    })
}

/// `${…}` directives in the text: `(kind, what)`.
fn directives(text: &str) -> Vec<(RiskKind, String)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(p) = text[i..].find("${") {
        let start = i + p + 2;
        let mut j = start;
        while j < b.len() && is_ident(b[j]) {
            j += 1;
        }
        let name = &text[start..j];
        // The end of the directive is the matching `}` (there may be nested `${…}` inside).
        let mut depth = 1;
        let mut k = j;
        while k < b.len() {
            match b[k] {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            k += 1;
        }
        let args = text[j..k.min(b.len())].trim();
        if let Some((_, interval)) = COMMAND_DIRECTIVES.iter().find(|(n, _)| *n == name) {
            let cmd = if *interval {
                args.split_once(char::is_whitespace)
                    .map(|(_, rest)| rest.trim())
                    .unwrap_or("")
            } else {
                args
            };
            // `${execbar 5,200 cmd}`, `${execgraph 30,100 cmd}`: the size before
            // the command is not a program.
            let mut cmd = cmd;
            while let Some((head, rest)) = cmd.split_once(char::is_whitespace) {
                if head.is_empty()
                    || !head
                        .chars()
                        .all(|c| c.is_ascii_digit() || c == ',' || c == '.')
                {
                    break;
                }
                cmd = rest.trim_start();
            }
            if !cmd.is_empty() {
                out.push((RiskKind::Command, cmd.to_string()));
            }
        } else if NETWORK_DIRECTIVES.contains(&name) {
            if let Some(url) = args.split_whitespace().next() {
                out.push((RiskKind::Network, url.to_string()));
            }
        }
        // Nested directives are parsed by the next search step.
        i = j.max(start);
    }
    out
}

/// conky directives in Lua code (a 1.10 settings file, a widget script).
/// A directive broken by string concatenation (`'${execi 2 bash ' .. HOME ..
/// '/s/gpu.sh}'`) is assembled as a Lua expression ([`lua_command_text`]):
/// otherwise the quotes and `..` went into the command, the path lost its start
/// (`/.config/…` instead of `~/.config/…`) and the file check falsely said
/// "no widget files" (a live check of 15.11.2026, the skyrim widget).
/// An unparsed part stays as [`UNKNOWN_PART`] — such paths are not
/// checked: better to keep quiet than to lie.
fn lua_directives(code: &str) -> Vec<(RiskKind, String)> {
    directives(code)
        .into_iter()
        .map(|(kind, what)| {
            if kind != RiskKind::Command {
                return (kind, what);
            }
            let Some(q) = lua_split_quote(&what) else {
                return (kind, what);
            };
            let expr = format!("{q}{what}{q}");
            let text = lua_command_text(code, &expr, code.len(), 0)
                .unwrap_or_else(|| UNKNOWN_PART.to_string());
            (kind, text)
        })
        .collect()
}

/// The quote at which the directive's command is broken by Lua string concatenation
/// (`' .. x .. '`); `None` — the whole command is in one string.
fn lua_split_quote(cmd: &str) -> Option<char> {
    ['\'', '"'].into_iter().find(|&q| {
        cmd.match_indices(q).any(|(i, _)| {
            let after = cmd[i + 1..].trim_start();
            let before = cmd[..i].trim_end();
            after.starts_with("..") || before.ends_with("..")
        })
    })
}

/// The old syntax (1.9): settings up to the `TEXT` line, after it — the text.
fn is_old_syntax(text: &str) -> bool {
    !text.contains("conky.config")
        && !text.contains("conky.text")
        && text.lines().any(|l| l.trim() == "TEXT")
}

/// A 1.9 line without the `#` comment (`\#` is the character, not a comment).
fn strip_hash_comment(line: &str) -> &str {
    let b = line.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if c == b'#' && (i == 0 || b[i - 1] != b'\\') {
            return &line[..i];
        }
    }
    line
}

/// Directives of a settings file: commands, addresses and `lua_load` scripts.
fn scan_conf(text: &str) -> Vec<(RiskKind, String)> {
    let mut out = Vec::new();
    if is_old_syntax(text) {
        let mut in_text = false;
        let mut body = String::new();
        for line in text.lines() {
            if in_text {
                body.push_str(line);
                body.push('\n');
                continue;
            }
            if line.trim() == "TEXT" {
                in_text = true;
                continue;
            }
            let line = strip_hash_comment(line).trim();
            if let Some(rest) = line
                .strip_prefix("lua_load")
                .filter(|r| r.starts_with(char::is_whitespace))
            {
                out.extend(
                    rest.split_whitespace()
                        .map(|s| (RiskKind::LuaScript, s.to_string())),
                );
            }
        }
        out.extend(directives(&body));
        return out;
    }
    let code = strip_lua_comments(text);
    for p in word_positions(&code, "lua_load").collect::<Vec<_>>() {
        let after = &code[p + "lua_load".len()..];
        let Some(eq) = after
            .find(|c: char| !c.is_whitespace())
            .filter(|&e| after[e..].starts_with('='))
        else {
            continue;
        };
        let at = p + "lua_load".len() + eq + 1;
        if let Some((value, _)) = lua_string_at(&code, at) {
            out.extend(
                value
                    .split_whitespace()
                    .map(|s| (RiskKind::LuaScript, s.to_string())),
            );
        }
    }
    out.extend(lua_directives(&code));
    out
}

/// A part of a command assembled by a Lua script that is unknown at parse time.
const UNKNOWN_PART: &str = "…";

/// Pieces of the expression `expr` separated by `sep` outside strings and brackets.
fn top_level_split<'a>(expr: &'a str, sep: &[u8]) -> Vec<&'a str> {
    let b = expr.as_bytes();
    let mut out = Vec::new();
    let (mut depth, mut start, mut i) = (0i32, 0, 0);
    while i < b.len() {
        let c = b[i];
        if c == b'"' || c == b'\'' || long_bracket(b, i).is_some() {
            i = lua_string_at(expr, i)
                .map(|(_, end)| end)
                .unwrap_or(b.len())
                .max(i + 1);
            continue;
        }
        match c {
            b'(' | b'{' | b'[' => depth += 1,
            b')' | b'}' | b']' => depth -= 1,
            _ => {}
        }
        if depth == 0 && b[i..].starts_with(sep) {
            out.push(&expr[start..i]);
            i += sep.len();
            start = i;
            continue;
        }
        i += 1;
    }
    out.push(&expr[start..]);
    out
}

/// The last assignment `name = …` (and `local name =
/// …`) before the position `before`: `(expression, assignment position)`. The expression goes to the end of the line, and
/// a line broken on `..` continues with the next one.
fn lua_assignment<'a>(code: &'a str, name: &str, before: usize) -> Option<(&'a str, usize)> {
    let p = word_positions(code, name)
        .filter(|&p| p < before)
        .filter(|&p| {
            let after = code[p + name.len()..].trim_start();
            after.starts_with('=') && !after.starts_with("==")
        })
        .last()?;
    let eq = p + name.len() + code[p + name.len()..].find('=')? + 1;
    let mut end = eq;
    loop {
        end += code[end..].find('\n').unwrap_or(code.len() - end);
        if end >= code.len() || !code[eq..end].trim_end().ends_with("..") {
            break;
        }
        end += 1;
    }
    Some((&code[eq..end], p))
}

/// The command text from the Lua expression `expr` (of a call at the position `at`):
/// strings as is, names — by their assignment higher up in the text,
/// `string.format("…", …)` — by the template, the rest — [`UNKNOWN_PART`].
/// `None` — the expression has not a single known string.
fn lua_command_text(code: &str, expr: &str, at: usize, depth: usize) -> Option<String> {
    if depth > 4 {
        return None;
    }
    let mut text = String::new();
    let mut known = false;
    for part in top_level_split(expr, b"..") {
        let part = part.trim();
        let piece =
            if let Some((s, _)) = lua_string_at(part, 0).filter(|(_, end)| *end == part.len()) {
                Some(s)
            } else if is_getenv_home(part) {
                // The home directory — like `~` for shell commands ([`resolve`]).
                Some("~".to_string())
            } else if let Some(args) = part
                .strip_prefix("string.format")
                .map(str::trim_start)
                .and_then(|a| a.strip_prefix('('))
            {
                lua_string_at(args, 0).map(|(f, _)| format_template(&f))
            } else if !part.is_empty()
                && part.bytes().all(|c| is_ident(c) || c == b'.')
                && !part.as_bytes()[0].is_ascii_digit()
            {
                // `cmd = cmd .. ' -x'` takes the previous value — it is searched for above
                // the assignment itself.
                lua_assignment(code, part, at)
                    .and_then(|(e, p)| lua_command_text(code, e, p, depth + 1))
            } else {
                None
            };
        match piece {
            Some(s) => {
                known = true;
                text.push_str(&s);
            }
            None => text.push_str(UNKNOWN_PART),
        }
    }
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (known && text != UNKNOWN_PART).then_some(text)
}

/// `os.getenv('HOME')` (also with double quotes, with spaces).
fn is_getenv_home(part: &str) -> bool {
    let squeezed: String = part.chars().filter(|c| !c.is_whitespace()).collect();
    squeezed == "os.getenv('HOME')" || squeezed == "os.getenv(\"HOME\")"
}

/// A `string.format` template: the substitutions `%s`, `%d`… — [`UNKNOWN_PART`],
/// `%%` — the percent sign.
fn format_template(f: &str) -> String {
    let mut out = String::new();
    let mut chars = f.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        if chars.peek() == Some(&'%') {
            chars.next();
            out.push('%');
            continue;
        }
        while chars.peek().is_some_and(|c| !c.is_ascii_alphabetic()) {
            chars.next();
        }
        chars.next();
        out.push_str(UNKNOWN_PART);
    }
    out
}

/// Command calls from a Lua script: `os.execute(…)`, `io.popen(…)` and
/// directives in its strings (`conky_parse("${exec …}")`).
fn scan_lua(text: &str) -> Vec<(RiskKind, String)> {
    let code = strip_lua_comments(text);
    let b = code.as_bytes();
    let mut out = Vec::new();
    for call in ["os.execute", "io.popen"] {
        for p in code.match_indices(call).map(|(p, _)| p) {
            if p > 0 && (is_ident(b[p - 1]) || b[p - 1] == b'.') {
                continue;
            }
            let mut j = p + call.len();
            while b.get(j).is_some_and(|c| c.is_ascii_whitespace()) {
                j += 1;
            }
            let paren = b.get(j) == Some(&b'(');
            let at = if paren { j + 1 } else { j };
            // A whole literal is the command itself; `"x" .. var` is an expression.
            let literal = lua_string_at(&code, at).filter(|(_, end)| {
                let rest = code[*end..].trim_start();
                !paren || rest.starts_with(')') || rest.starts_with(',')
            });
            let what = match literal {
                Some((s, _)) => s,
                None if paren => {
                    let mut depth = 1;
                    let mut k = at;
                    while k < b.len() && depth > 0 {
                        match b[k] {
                            b'(' => depth += 1,
                            b')' => depth -= 1,
                            _ => {}
                        }
                        k += 1;
                    }
                    let args = &code[at..k.saturating_sub(1).max(at)];
                    // A command assembled from strings (`local cmd = 'cava -p ' ..
                    // CONFIG .. ' 2>/dev/null'` → `io.popen(cmd, 'r')`) —
                    // as text, the unknown parts are "…": this way it is visible both to the person
                    // and to the missing programs check ([`health`]).
                    match lua_command_text(
                        &code,
                        top_level_split(args, b",").first().copied().unwrap_or(""),
                        p,
                        0,
                    ) {
                        Some(text) => text,
                        None => {
                            let expr = args.split_whitespace().collect::<Vec<_>>().join(" ");
                            format!("{call}({})", expr.chars().take(120).collect::<String>())
                        }
                    }
                }
                None => continue,
            };
            if !what.trim().is_empty() {
                out.push((RiskKind::Command, what.trim().to_string()));
            }
        }
    }
    out.extend(lua_directives(&code));
    out
}

// ============================================================================
// The theme's shell scripts (`start.sh`, `scripts/*.sh`)
// ============================================================================

/// Programs that launch scripts call for plumbing (changing to a
/// folder, waiting, output, conky itself): lines consisting only of them are not shown
/// in the question — otherwise the real commands would be lost behind them.
const QUIET_PROGRAMS: &[&str] = &[
    "cd", "dirname", "basename", "pwd", "mkdir", "sleep", "echo", "printf", "test", "true",
    "false", "readlink", "realpath", "wait", "trap", "exit", "date", "chmod", "setsid", "conky",
];

/// Programs that go online.
const NETWORK_PROGRAMS: &[&str] = &["curl", "wget"];

/// A longer line is truncated in the question.
const SHELL_LINE_MAX: usize = 160;

/// The commands of a shell script for the question: simple commands
/// ([`simple_commands`]) that run something, write or delete files — except
/// plumbing only ([`QUIET_PROGRAMS`]) and text tools ([`TEXT_TOOLS`]).
/// Assignments, control words (`if … then`, `for … do`), tests (`[[ … ]]`),
/// function headers and here-documents are not commands and are never shown.
/// A command that calls `curl`/`wget` also "downloads from the internet".
fn scan_shell(text: &str) -> Vec<(RiskKind, String)> {
    let sh = ShellScript::parse(text);
    let mut out: Vec<(RiskKind, String)> = Vec::new();
    for cmd in sh.commands() {
        if !cmd.worth_showing(&sh) {
            continue;
        }
        let shown: String = if cmd.text.chars().count() > SHELL_LINE_MAX {
            cmd.text
                .chars()
                .take(SHELL_LINE_MAX)
                .chain("…".chars())
                .collect()
        } else {
            cmd.text.clone()
        };
        let mut push = |kind: RiskKind, what: String| {
            if !out.iter().any(|(k, w)| *k == kind && *w == what) {
                out.push((kind, what));
            }
        };
        if NETWORK_PROGRAMS.contains(&cmd.program.as_str()) {
            push(RiskKind::Network, shown.clone());
        }
        push(RiskKind::Command, shown);
    }
    out
}

// ============================================================================
// Shell commands, one by one
// ============================================================================

/// Programs that only read and reshape text (`cat file | grep x | awk …`):
/// they do nothing to the computer, so the person is not told about them.
const TEXT_TOOLS: &[&str] = &[
    "cat", "grep", "egrep", "fgrep", "sed", "awk", "gawk", "mawk", "tr", "head", "tail", "cut",
    "sort", "uniq", "wc", "xargs", "paste", "column", "fold", "rev", "bc", "expr", "seq", "tac",
    "nl", "numfmt", "jq", "column", "fmt", "iconv", "stat", "ls", "find", "which", "whoami", "id",
    "uname", "hostname", "nproc", "free", "df", "du", "uptime", "ps", "pgrep", "pidof", "env",
    "printenv", "tput", "cmp", "diff",
];

/// Programs that stop other programs.
const KILLERS: &[&str] = &["kill", "pkill", "killall", "xkill"];

/// Programs that delete files.
const DELETERS: &[&str] = &["rm", "rmdir", "shred", "unlink"];

/// Programs that ask for administrator rights.
const ADMIN: &[&str] = &["sudo", "pkexec", "doas", "su"];

/// Interpreters: the first argument that is not an option is the script they run.
const INTERPRETERS: &[&str] = &[
    "sh", "bash", "dash", "zsh", "ksh", "mksh", "python", "python3", "perl", "lua", "ruby", "node",
    "php",
];

/// Built-in shell words that do nothing outside the script itself.
const BUILTINS: &[&str] = &[
    "echo", "printf", "cd", "test", "read", "source", ".", "exit", "return", "shift", "let", "set",
    "unset", "eval", "wait", "trap", "true", "false", "continue", "break", ":", "type", "hash",
    "shopt", "umask", "local", "export", "readonly", "declare", "typeset", "getopts", "pushd",
    "popd", "builtin",
];

/// Words that only steer the script: they are dropped from the start of a command.
const CONTROL_WORDS: &[&str] = &[
    "if", "then", "else", "elif", "do", "while", "until", "!", "{", "}", "time",
];

/// Words that end a block: a segment of them alone is not a command.
const BLOCK_ENDS: &[&str] = &["fi", "done", "esac", "}", "{", ";;", "then", "do", "else"];

/// Wrappers followed by the real program in a shell command (in addition to
/// [`WRAPPERS`]): `setsid` and `timeout` start the program as is.
const SHELL_WRAPPERS: &[&str] = &[
    "setsid", "timeout", "nohup", "nice", "ionice", "stdbuf", "exec", "env", "chrt", "taskset",
];

/// A frame of [`simple_commands`]: the top level, `$( … )`, a subshell `( … )`,
/// backticks or arithmetic `$(( … ))`.
#[derive(PartialEq)]
enum FrameKind {
    Top,
    Paren,
    Backtick,
    Arith,
}

struct Frame {
    kind: FrameKind,
    buf: String,
    sq: bool,
    dq: bool,
    test: bool,
    depth: usize,
}

impl Frame {
    fn new(kind: FrameKind) -> Self {
        Frame {
            kind,
            buf: String::new(),
            sq: false,
            dq: false,
            test: false,
            depth: 0,
        }
    }
    fn flush(&mut self, out: &mut Vec<String>) {
        let s = self.buf.trim();
        if !s.is_empty() && self.kind != FrameKind::Arith {
            out.push(s.to_string());
        }
        self.buf.clear();
    }
}

/// Simple commands of a shell line: it is split at `;`, `|`, `&`, `&&`, `||`
/// outside quotes; a command substitution (`$( … )`, backticks) or a subshell
/// is a command of its own, and in its place the outer command keeps `$(…)`.
/// A test `[[ … ]]` stays whole, arithmetic `$(( … ))` is not a command.
fn simple_commands(line: &str) -> Vec<String> {
    let c: Vec<char> = line.chars().collect();
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<Frame> = vec![Frame::new(FrameKind::Top)];
    // Where the current pipeline started in `out`: a `case` label
    // (`coretemp|k10temp)`) is dropped whole when its `)` comes.
    let mut pipeline_start = 0usize;
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        let next = c.get(i + 1).copied();
        let f = stack.last_mut().expect("the top frame stays");
        if f.sq {
            f.buf.push(ch);
            f.sq = ch != '\'';
            i += 1;
            continue;
        }
        if ch == '\\' {
            f.buf.push(ch);
            if let Some(n) = next {
                f.buf.push(n);
            }
            i += 2;
            continue;
        }
        if ch == '$' && next == Some('(') {
            if c.get(i + 2) == Some(&'(') {
                f.buf.push('0');
                stack.push(Frame::new(FrameKind::Arith));
                i += 3;
            } else {
                f.buf.push_str("$(…)");
                stack.push(Frame::new(FrameKind::Paren));
                i += 2;
            }
            continue;
        }
        if ch == '`' {
            if f.kind == FrameKind::Backtick {
                f.flush(&mut out);
                stack.pop();
            } else {
                f.buf.push_str("$(…)");
                stack.push(Frame::new(FrameKind::Backtick));
            }
            i += 1;
            continue;
        }
        if f.kind == FrameKind::Arith {
            match ch {
                '(' => f.depth += 1,
                ')' if f.depth == 0 && next == Some(')') => {
                    stack.pop();
                    i += 2;
                    continue;
                }
                ')' => f.depth = f.depth.saturating_sub(1),
                _ => {}
            }
            i += 1;
            continue;
        }
        if ch == '\'' && !f.dq {
            f.sq = true;
            f.buf.push(ch);
            i += 1;
            continue;
        }
        if ch == '"' {
            f.dq = !f.dq;
            f.buf.push(ch);
            i += 1;
            continue;
        }
        if f.dq {
            f.buf.push(ch);
            i += 1;
            continue;
        }
        if f.test {
            f.buf.push(ch);
            if ch == ']' && next == Some(']') {
                f.buf.push(']');
                f.test = false;
                i += 1;
            }
            i += 1;
            continue;
        }
        let word_start = f.buf.is_empty() || f.buf.ends_with(char::is_whitespace);
        if word_start && ch == '[' && next == Some('[') {
            f.test = true;
            f.buf.push_str("[[");
            i += 2;
            continue;
        }
        match ch {
            ';' | '\n' => {
                f.flush(&mut out);
                pipeline_start = out.len();
            }
            '|' => f.flush(&mut out),
            '&' if f.buf.ends_with('>') || next == Some('>') => f.buf.push(ch),
            '&' => {
                f.flush(&mut out);
                pipeline_start = out.len();
            }
            // An array `names=( a b )`: words, not commands.
            '(' if f.buf.ends_with('=') => {
                let mut depth = 0usize;
                while i < c.len() {
                    f.buf.push(c[i]);
                    match c[i] {
                        '(' => depth += 1,
                        ')' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    i += 1;
                }
            }
            '(' if next == Some(')') => {
                // A function header `name()`.
                f.buf.push_str("()");
                i += 1;
            }
            '(' => {
                f.flush(&mut out);
                pipeline_start = out.len();
                stack.push(Frame::new(FrameKind::Paren));
            }
            ')' if f.kind == FrameKind::Paren => {
                f.flush(&mut out);
                pipeline_start = out.len();
                stack.pop();
            }
            // The end of a `case` label: `*a*|*b*)` — patterns, not commands.
            ')' => {
                f.buf.clear();
                out.truncate(pipeline_start.min(out.len()));
            }
            _ => f.buf.push(ch),
        }
        i += 1;
    }
    while let Some(mut f) = stack.pop() {
        f.flush(&mut out);
    }
    out
}

/// A shell word without its quotes: `"${DIR}"/x.sh` → `${DIR}/x.sh`.
fn unquote(word: &str) -> String {
    word.chars().filter(|&c| c != '"' && c != '\'').collect()
}

/// Shell words of a simple command: split at whitespace outside quotes.
fn shell_words(seg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut sq, mut dq) = (false, false);
    for ch in seg.chars() {
        match ch {
            '\'' if !dq => sq = !sq,
            '"' if !sq => dq = !dq,
            c if c.is_whitespace() && !sq && !dq => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                continue;
            }
            _ => {}
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(k, _)| {
        !k.is_empty() && k.bytes().all(is_ident) && !k.as_bytes()[0].is_ascii_digit()
    })
}

/// One simple command of a shell script, ready to be described.
#[derive(Debug, Clone)]
struct ShellCmd {
    /// As written, without the control words in front (`if`, `do`).
    text: String,
    /// Run with administrator rights (`sudo`, `pkexec`).
    admin: bool,
    /// The program: the first word after the wrappers, without quotes.
    program: String,
    /// The words after the program, without quotes and redirections.
    args: Vec<String>,
    /// Where the output goes (`> file`), without quotes; `/dev/…` and `>&2` are left out.
    outputs: Vec<String>,
    /// Commands this one runs by itself: the `-exec`/`-ok` command and the `-delete`
    /// of `find` (as an `rm` of its starting folders), the command of `xargs`, the
    /// `-c` command of `su`. `find` and `xargs` are harmless only when these are.
    nested: Vec<ShellCmd>,
    /// Runs code put together at run time (`eval`): what it does cannot be known
    /// before the launch. `source "$x"` — see [`ShellCmd::runs_dynamic_code`].
    dynamic: bool,
}

/// What a segment of a shell line is.
enum Segment {
    Command(ShellCmd),
    /// `for NAME in WORDS`.
    For(String, Vec<String>),
    /// An assignment, a control word, a test, a function header.
    Nothing,
}

fn parse_segment(seg: &str, functions: &[String]) -> Segment {
    parse_words(&shell_words(seg), seg, functions)
}

/// Options of `sudo`/`doas` followed by a value (`sudo -u user cmd`).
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

/// `find` actions that change something or run a command; the rest of a
/// `find` expression only selects and prints.
const FIND_EXEC: &[&str] = &["-exec", "-execdir", "-ok", "-okdir"];

/// `find` actions that write their output into a file (the next word).
const FIND_WRITE: &[&str] = &["-fprint", "-fprint0", "-fprintf", "-fls"];

/// `xargs` options followed by a separate value (`-n 1`, `-I {}`).
const XARGS_VALUE_OPTIONS: &[&str] = &[
    "-a",
    "-d",
    "-E",
    "-I",
    "-L",
    "-n",
    "-P",
    "-s",
    "--arg-file",
    "--delimiter",
    "--max-lines",
    "--max-args",
    "--max-procs",
    "--max-chars",
    "--process-slot-var",
];

/// What `find` does besides selecting and printing: `-delete` becomes an `rm` of
/// its starting folders, `-exec CMD … ;` the command (`{}` — the starting folder
/// when there is one), `-fprint FILE` an output. `words` — after `find`, as written.
fn find_actions(
    words: &[String],
    functions: &[String],
    outputs: &mut Vec<String>,
) -> Vec<ShellCmd> {
    let mut k = 0;
    // `-H`, `-L`, `-P`, `-D debugopts`, `-O3` before the starting folders.
    while let Some(w) = words.get(k).map(|w| unquote(w)) {
        if w == "-D" {
            k += 2;
        } else if ["-H", "-L", "-P"].contains(&w.as_str()) || w.starts_with("-O") {
            k += 1;
        } else {
            break;
        }
    }
    let mut roots: Vec<String> = Vec::new();
    while let Some(w) = words.get(k) {
        let bare = unquote(w);
        if bare.starts_with('-') || bare == "(" || bare == "\\(" || bare == "!" || bare == "\\!" {
            break;
        }
        roots.push(w.clone());
        k += 1;
    }
    if roots.is_empty() {
        roots.push(".".to_string());
    }
    let mut out = Vec::new();
    while k < words.len() {
        let bare = unquote(&words[k]);
        if bare == "-delete" {
            out.push(ShellCmd {
                text: format!("rm -r {}", roots.join(" ")),
                admin: false,
                program: "rm".to_string(),
                args: roots.iter().map(|r| unquote(r)).collect(),
                outputs: Vec::new(),
                nested: Vec::new(),
                dynamic: false,
            });
        } else if FIND_EXEC.contains(&bare.as_str()) {
            let mut inner: Vec<String> = Vec::new();
            k += 1;
            while let Some(w) = words.get(k) {
                let b = unquote(w);
                if b == ";" || b == "\\;" || b == "+" {
                    break;
                }
                let w = if roots.len() == 1 {
                    w.replace("{}", unquote(&roots[0]).trim_end_matches('/'))
                } else {
                    w.clone()
                };
                inner.push(w);
                k += 1;
            }
            let text = inner.join(" ");
            if let Segment::Command(c) = parse_words(&inner, &text, functions) {
                out.push(c);
            }
        } else if FIND_WRITE.contains(&bare.as_str()) {
            if let Some(f) = words.get(k + 1) {
                outputs.push(unquote(f));
            }
            k += 1;
        }
        k += 1;
    }
    out
}

/// The command `xargs` runs (`xargs rm`, `xargs -I{} cp {} /x`); without one
/// it runs `echo`, which is harmless. `words` — after `xargs`, as written.
fn xargs_command(words: &[String], functions: &[String]) -> Option<ShellCmd> {
    let mut k = 0;
    while let Some(w) = words.get(k) {
        let bare = unquote(w);
        if bare == "--" {
            k += 1;
            break;
        }
        if !bare.starts_with('-') {
            break;
        }
        k += if XARGS_VALUE_OPTIONS.contains(&bare.as_str()) {
            2
        } else {
            1
        };
    }
    let inner = words.get(k..).unwrap_or_default();
    let text = inner.join(" ");
    match parse_words(inner, &text, functions) {
        Segment::Command(c) => Some(c),
        _ => None,
    }
}

/// A redirection word: `> f`, `2>>f`, `200>"$lock"`, `&>/dev/null`, `< in`,
/// `<<EOF`. `Some((writes, target))`: whether it writes (an output, not an
/// input), and the target written in the same word (empty — it is the next
/// word). `None` — an ordinary word.
fn redirection(word: &str) -> Option<(bool, String)> {
    let digits = word.trim_start_matches(|c: char| c.is_ascii_digit());
    if let Some(op) = ["&>>", "&>", ">>", ">|", ">"]
        .iter()
        .find(|op| digits.starts_with(**op))
    {
        return Some((true, digits[op.len()..].to_string()));
    }
    ["<<<", "<<-", "<<", "<>", "<"]
        .iter()
        .find(|op| digits.starts_with(**op))
        .map(|op| (false, digits[op.len()..].to_string()))
}

/// A simple command from its words (`seg` — the same command as written, for its text).
fn parse_words(words: &[String], seg: &str, functions: &[String]) -> Segment {
    let mut k = 0;
    while k < words.len() && CONTROL_WORDS.contains(&words[k].as_str()) {
        k += 1;
    }
    let Some(first) = words.get(k) else {
        return Segment::Nothing;
    };
    if first == "for" || first == "select" {
        let name = words.get(k + 1).cloned().unwrap_or_default();
        let list = match words.iter().position(|w| w == "in") {
            Some(p) => words[p + 1..].iter().map(|w| unquote(w)).collect(),
            None => Vec::new(),
        };
        return Segment::For(name, list);
    }
    // An array `names=( a b )` holds words, not commands.
    if is_assignment(first)
        && first
            .split_once('=')
            .is_some_and(|(_, v)| v.starts_with('('))
    {
        return Segment::Nothing;
    }
    let rest = &words[k..];
    let head = rest.join(" ");
    let function_header = first == "function" || head.trim_end_matches(['{', ' ']).ends_with("()");
    if function_header
        || BLOCK_ENDS.contains(&first.as_str())
        || first == "case"
        || first.starts_with("[[")
        || first == "["
        || first.starts_with('*')
        || first.ends_with('*')
    {
        return Segment::Nothing;
    }
    // The text as written, without the control words in front.
    let text = {
        let mut t = seg.trim_start();
        for w in &words[..k] {
            t = t.strip_prefix(w.as_str()).unwrap_or(t).trim_start();
        }
        t.trim_end_matches(['{', ' ']).trim().to_string()
    };
    let mut admin = false;
    // Outputs of redirections written BEFORE the program (`> "$f" cmd`) or with
    // no program at all: `exec 200>"$lock"` opens a lock file, `} > "$tmp"`
    // closes a block. They are files the line writes, never a program or a
    // script (LMDE check 08.12.2026: «runs scripts: 200>…/.fan_sensors.lock;
    // starts programs: flock, >»).
    let mut outputs: Vec<String> = Vec::new();
    let mut j = k;
    loop {
        let Some(w) = words.get(j) else {
            return if outputs.is_empty() {
                Segment::Nothing
            } else {
                Segment::Command(ShellCmd {
                    text,
                    admin,
                    program: String::new(),
                    args: Vec::new(),
                    outputs,
                    nested: Vec::new(),
                    dynamic: false,
                })
            };
        };
        let bare = unquote(w);
        if let Some((writes, attached)) = redirection(&bare) {
            let target = if attached.is_empty() {
                j += 1;
                words.get(j).map(|t| unquote(t)).unwrap_or_default()
            } else {
                attached
            };
            if writes
                && !target.is_empty()
                && !target.starts_with('&')
                && !target.starts_with("/dev/")
            {
                outputs.push(target);
            }
            j += 1;
        } else if is_assignment(w) || (j > k && bare.starts_with('-')) {
            j += 1;
        } else if ADMIN.contains(&bare.as_str()) {
            admin = true;
            j += 1;
            // `su -c 'cmd'`: the command is the value of `-c`.
            if bare == "su" {
                let code = words[j..]
                    .iter()
                    .position(|w| w == "-c" || w == "--command")
                    .and_then(|p| words.get(j + p + 1));
                if let Some(code) = code {
                    let code = unquote(code);
                    let nested = simple_commands(&code)
                        .iter()
                        .filter_map(|s| match parse_segment(s, functions) {
                            Segment::Command(c) => Some(c),
                            _ => None,
                        })
                        .collect();
                    return Segment::Command(ShellCmd {
                        text,
                        admin,
                        program: "su".to_string(),
                        args: Vec::new(),
                        outputs: Vec::new(),
                        nested,
                        dynamic: false,
                    });
                }
            }
            // `sudo -u user cmd`: the option value is not the program.
            while let Some(o) = words
                .get(j)
                .map(|w| unquote(w))
                .filter(|w| w.starts_with('-'))
            {
                j += if ADMIN_VALUE_OPTIONS.contains(&o.as_str()) {
                    2
                } else {
                    1
                };
            }
        } else if bare == "command" {
            // `command -v x` only checks that a program exists.
            if words.get(j + 1).is_some_and(|n| n == "-v" || n == "-V") {
                return Segment::Nothing;
            }
            j += 1;
        } else if bare == "timeout" {
            j += 1;
            while words.get(j).is_some_and(|n| n.starts_with('-')) {
                j += 1;
            }
            j += 1; // the duration
        } else if SHELL_WRAPPERS.contains(&bare.as_str()) || WRAPPERS.contains(&bare.as_str()) {
            j += 1;
        } else {
            break;
        }
    }
    let Some(program) = words.get(j).map(|w| unquote(w)) else {
        return Segment::Nothing;
    };
    let mut args = Vec::new();
    let after = &words[j + 1..];
    let (nested, dynamic) = match program.rsplit('/').next().unwrap_or("") {
        "find" => (find_actions(after, functions, &mut outputs), false),
        "xargs" => (xargs_command(after, functions).into_iter().collect(), false),
        "eval" => (Vec::new(), true),
        _ => (Vec::new(), false),
    };
    let mut n = j + 1;
    while n < words.len() {
        let w = unquote(&words[n]);
        if let Some((writes, attached)) = redirection(&w) {
            let target = if attached.is_empty() {
                n += 1;
                words.get(n).map(|t| unquote(t)).unwrap_or_default()
            } else {
                attached
            };
            if writes
                && !target.is_empty()
                && !target.starts_with('&')
                && !target.starts_with("/dev/")
            {
                outputs.push(target);
            }
        } else {
            args.push(w);
        }
        n += 1;
    }
    Segment::Command(ShellCmd {
        text,
        admin,
        program,
        args,
        outputs,
        nested,
        dynamic,
    })
}

/// A shell script cut into commands, with what is known about its
/// variables, loops and functions.
struct ShellScript {
    /// Logical lines: `\` continuations joined, here-documents and comments left out.
    lines: Vec<String>,
    functions: Vec<String>,
    /// `NAME=value` — every value given in the script, without quotes.
    vars: Vec<(String, String)>,
    /// `for NAME in WORDS`.
    loops: Vec<(String, Vec<String>)>,
}

/// The value of a variable that means "the folder of this script":
/// `DIR="$(cd "$(dirname "$0")" && pwd)"`.
const SCRIPT_DIR_VALUE: &str = "\u{1}script-dir";

impl ShellScript {
    fn parse(text: &str) -> Self {
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        let mut heredoc: Option<String> = None;
        let mut array = false;
        for (i, line) in text.lines().enumerate() {
            if i == 0 && line.starts_with("#!") {
                continue;
            }
            let raw = line.trim();
            if let Some(end) = &heredoc {
                if raw == end {
                    heredoc = None;
                }
                continue;
            }
            if raw.starts_with('#') {
                continue;
            }
            let t = strip_hash_comment_shell(raw);
            if let Some(head) = t.strip_suffix('\\') {
                cur.push_str(head);
                cur.push(' ');
                continue;
            }
            // An array over several lines: `names=(` … `)`.
            if array {
                cur.push_str(t);
                cur.push(' ');
                if !t.contains(')') {
                    continue;
                }
                array = false;
            } else if t.rfind("=(").is_some_and(|p| !t[p..].contains(')')) {
                array = true;
                cur.push_str(t);
                cur.push(' ');
                continue;
            } else {
                cur.push_str(t);
            }
            let full = std::mem::take(&mut cur);
            heredoc = heredoc_end(&full);
            let s = full.trim();
            if !s.is_empty() {
                lines.push(s.to_string());
            }
        }
        if !cur.trim().is_empty() {
            lines.push(cur.trim().to_string());
        }
        let mut functions = Vec::new();
        let mut vars = Vec::new();
        for l in &lines {
            let words = shell_words(l);
            if let Some(name) = function_name(l) {
                functions.push(name);
            }
            let mut k = 0;
            while words.get(k).is_some_and(|w| {
                ["local", "export", "readonly", "declare", "typeset"].contains(&w.as_str())
            }) {
                k += 1;
            }
            while let Some(w) = words.get(k).filter(|w| is_assignment(w)) {
                let (name, value) = w.split_once('=').unwrap_or_default();
                let value = if value.contains("dirname") || value.contains("BASH_SOURCE") {
                    SCRIPT_DIR_VALUE.to_string()
                } else if value.contains("$(") || value.contains('`') {
                    UNKNOWN_PART.to_string()
                } else {
                    unquote(value)
                };
                vars.push((name.to_string(), value));
                k += 1;
            }
        }
        let mut sh = ShellScript {
            lines,
            functions,
            vars,
            loops: Vec::new(),
        };
        let mut loops = Vec::new();
        for l in &sh.lines {
            for seg in simple_commands(l) {
                if let Segment::For(name, list) = parse_segment(&seg, &sh.functions) {
                    loops.push((name, list));
                }
            }
        }
        sh.loops = loops;
        sh
    }

    fn commands(&self) -> Vec<ShellCmd> {
        let mut out = Vec::new();
        for l in &self.lines {
            for seg in simple_commands(l) {
                if let Segment::Command(c) = parse_segment(&seg, &self.functions) {
                    out.push(c);
                }
            }
        }
        out
    }

    fn values(&self, name: &str) -> Vec<&str> {
        self.vars
            .iter()
            .filter(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
            .collect()
    }

    /// `$NAME`, `${NAME}`, `${NAME:-default}` replaced by what is known: the
    /// first value from the script, the home directory, the temporary folder for
    /// `XDG_RUNTIME_DIR`/`TMPDIR`, the default. Unknown ones stay as written.
    fn expand(&self, word: &str, home: &str, script_dir: &str) -> String {
        let mut s = word.to_string();
        for _ in 0..4 {
            let next = self.expand_once(&s, home, script_dir);
            if next == s {
                break;
            }
            s = next;
        }
        s
    }

    fn expand_once(&self, s: &str, home: &str, script_dir: &str) -> String {
        let b = s.as_bytes();
        let mut out = String::new();
        let mut i = 0;
        while i < b.len() {
            if b[i] != b'$' {
                let ch = s[i..].chars().next().unwrap_or(' ');
                out.push(ch);
                i += ch.len_utf8();
                continue;
            }
            let (name, default, end) = if b.get(i + 1) == Some(&b'{') {
                let Some(close) = s[i..].find('}') else {
                    out.push_str(&s[i..]);
                    break;
                };
                let inner = &s[i + 2..i + close];
                let name_len = inner.bytes().take_while(|c| is_ident(*c)).count();
                let rest = &inner[name_len..];
                let default = rest
                    .strip_prefix(":-")
                    .or_else(|| rest.strip_prefix('-'))
                    .map(str::to_string);
                (inner[..name_len].to_string(), default, i + close + 1)
            } else {
                let name_len = s[i + 1..].bytes().take_while(|c| is_ident(*c)).count();
                (
                    s[i + 1..i + 1 + name_len].to_string(),
                    None,
                    i + 1 + name_len,
                )
            };
            if name.is_empty() || name.as_bytes()[0].is_ascii_digit() {
                out.push_str(&s[i..end.max(i + 1)]);
                i = end.max(i + 1);
                continue;
            }
            let value = match self.values(&name).first() {
                Some(v) if *v == SCRIPT_DIR_VALUE => Some(script_dir.to_string()),
                Some(v) => Some(v.to_string()),
                None if name == "HOME" => Some(home.to_string()),
                None if name == "XDG_RUNTIME_DIR" || name == "TMPDIR" => Some("/tmp".to_string()),
                None => default,
            };
            match value {
                Some(v) => out.push_str(&v),
                None => out.push_str(&s[i..end]),
            }
            i = end;
        }
        out
    }

    /// Every known value of a word that is a bare variable (`$url`), otherwise the word itself.
    fn alternatives(&self, word: &str) -> Vec<String> {
        let name = word
            .strip_prefix("${")
            .and_then(|w| w.strip_suffix('}'))
            .or_else(|| word.strip_prefix('$'));
        match name.filter(|n| !n.is_empty() && n.bytes().all(is_ident)) {
            Some(n) if !self.values(n).is_empty() => {
                self.values(n).iter().map(|v| v.to_string()).collect()
            }
            _ => vec![word.to_string()],
        }
    }
}

/// `cat > f << 'EOF'` — the word that ends the here-document.
fn heredoc_end(line: &str) -> Option<String> {
    let p = line.find("<<")?;
    let after = &line[p + 2..];
    if after.starts_with('<') {
        return None;
    }
    let after = after.trim_start_matches('-').trim_start();
    let word: String = after
        .chars()
        .take_while(|c| !c.is_whitespace() && *c != ';')
        .collect();
    let word = unquote(&word);
    (!word.is_empty()).then_some(word)
}

/// A shell line without a trailing ` # comment` (a `#` inside a word or quotes stays).
fn strip_hash_comment_shell(line: &str) -> &str {
    let (mut sq, mut dq) = (false, false);
    let b = line.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        match c {
            b'\'' if !dq => sq = !sq,
            b'"' if !sq => dq = !dq,
            b'#' if !sq && !dq && i > 0 && b[i - 1].is_ascii_whitespace() => {
                return line[..i].trim_end()
            }
            _ => {}
        }
    }
    line
}

/// `name() {` / `function name` — the name of the function.
fn function_name(line: &str) -> Option<String> {
    let t = line.trim();
    let t = t
        .strip_prefix("function ")
        .map(str::trim_start)
        .unwrap_or(t);
    let name: String = t
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    let rest = t[name.len()..].trim_start();
    let header = rest.starts_with("()")
        || (line.trim().starts_with("function ") && (rest.is_empty() || rest.starts_with('{')));
    (!name.is_empty() && header).then_some(name)
}

impl ShellCmd {
    /// Runs code put together at run time: `eval`, or `source`/`.` of a file
    /// whose name is known only at run time (`. "$(cat ~/plugin)"`). A variable
    /// the script sets to a fixed path (`source "$CONF"`) is not dynamic.
    fn runs_dynamic_code(&self, sh: Option<&ShellScript>) -> bool {
        if self.dynamic {
            return true;
        }
        if !matches!(self.program.as_str(), "source" | ".") {
            return false;
        }
        let Some(file) = self.args.first() else {
            return false;
        };
        let file = match sh {
            Some(sh) => sh.expand(file, "~", "."),
            None => file.clone(),
        };
        file.contains('$') || file.contains('`') || file.contains(UNKNOWN_PART)
    }

    /// Whether the command does something the person should see: starts a
    /// program, writes or deletes files.
    fn worth_showing(&self, sh: &ShellScript) -> bool {
        let p = self.program.as_str();
        let plumbing =
            QUIET_PROGRAMS.contains(&p) || TEXT_TOOLS.contains(&p) || BUILTINS.contains(&p);
        let own_function = sh.functions.iter().any(|f| f == p);
        let self_call = p == "$0" || p == "${0}";
        !self.outputs.is_empty()
            || self.admin
            || self.runs_dynamic_code(Some(sh))
            || self.nested.iter().any(|c| c.worth_showing(sh))
            || (!plumbing && !own_function && !self_call && !p.is_empty())
    }
}

/// Found in the theme's shell script (not in a settings file or Lua):
/// such lines are only shown in the question. [`health`] does not check
/// programs from them — scripts have their own functions and `case`
/// branches, and a "missing program" from them would stop a working widget; the programs
/// the theme needs it names itself (`theme.json`, `requires`).
fn from_shell_script(r: &Risk) -> bool {
    matches!(ext_of(&r.file).as_str(), "sh" | "bash")
}

/// What was found in one file: the dangers and the files they reference.
struct Scan {
    risks: Vec<Risk>,
    refs: Vec<String>,
}

fn scan(io: &dyn LookIo, ctx: &Ctx, w: &Widget) -> Scan {
    let mut risks: Vec<Risk> = Vec::new();
    let mut refs: Vec<String> = Vec::new();
    let push = |risks: &mut Vec<Risk>, kind: RiskKind, what: String, file: &str| {
        let r = Risk {
            kind,
            what,
            file: rel(&w.base, file),
        };
        if !risks.contains(&r) {
            risks.push(r);
        }
    };
    // Lua scripts: every `.lua` of the widget and whatever `lua_load` loads.
    let mut lua_files: Vec<String> = Vec::new();
    if w.path == w.base {
        let mut all = Vec::new();
        walk(io, &w.base, 1, &mut all);
        lua_files.extend(all.into_iter().filter(|p| ext_of(p) == "lua"));
    }
    for conf in &w.confs {
        let Some(text) = io.read(conf) else { continue };
        let work_dir = crate::de_apply::conky_work_dir(conf).to_string();
        for (kind, what) in scan_conf(&text) {
            match kind {
                RiskKind::LuaScript => {
                    if let Some(p) = resolve(ctx, &work_dir, &what)
                        .or_else(|| Some(format!("{work_dir}/{what}")))
                    {
                        if !lua_files.contains(&p) {
                            lua_files.push(p.clone());
                        }
                        refs.push(p);
                    }
                }
                RiskKind::Command => {
                    refs.extend(
                        what.split_whitespace()
                            .filter_map(|t| resolve(ctx, &work_dir, t)),
                    );
                }
                RiskKind::Network => {}
            }
            push(&mut risks, kind, what, conf);
        }
    }
    for lua in &lua_files {
        let Some(text) = io.read(lua) else { continue };
        let work_dir = w
            .confs
            .first()
            .map(|c| crate::de_apply::conky_work_dir(c).to_string())
            .unwrap_or_else(|| w.base.clone());
        for (kind, what) in scan_lua(&text) {
            if kind == RiskKind::Command {
                refs.extend(
                    what.split_whitespace()
                        .filter(|t| !t.contains(UNKNOWN_PART))
                        .filter_map(|t| resolve(ctx, &work_dir, t)),
                );
            }
            push(&mut risks, kind, what, lua);
        }
    }
    // A theme with a launch script (`start.sh`) is started by it, and the script itself and
    // `scripts/*.sh` are executed entirely — their commands are in the question too. The files
    // themselves are already in the fingerprint (the `.sh` extension), so the answer is remembered
    // until they change.
    if w.path == w.base {
        for script in crate::conky_theme::shell_scripts(io, &w.base) {
            let Some(text) = io.read(&script) else {
                continue;
            };
            push(
                &mut risks,
                RiskKind::Command,
                rel(&w.base, &script),
                &script,
            );
            for (kind, what) in scan_shell(&text) {
                push(&mut risks, kind, what, &script);
            }
        }
    }
    Scan { risks, refs }
}

/// Dangerous directives of the widget `id` (a name in the Rexon catalog or the path
/// of one found on disk). Empty — the widget only draws.
pub fn scan_widget(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Vec<Risk> {
    let w = widget(io, ctx, id);
    let mut risks = scan(io, ctx, &w).risks;
    risks.sort_by(|a, b| a.kind.cmp(&b.kind));
    risks
}

// ============================================================================
// Fingerprint and permissions
// ============================================================================

/// Extensions of data files: pictures, fonts, sounds. They are never programs, so
/// their contents are not even read when looking for programs.
const DATA_EXTS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "svg", "svgz", "webp", "bmp", "ico", "xpm", "tif", "tiff", "ttf",
    "otf", "woff", "woff2", "pcf", "mp3", "ogg", "oga", "wav", "flac", "opus", "mp4", "webm",
    "mkv", "pdf", "xcf", "psd", "kra", "md", "txt", "json", "xml", "conf", "cfg", "ini", "csv",
    "html", "css", "desktop", "in",
];

/// What kind of program lies inside the widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramKind {
    /// A compiled program (ELF, a Windows `.exe`): its code cannot be read.
    Binary,
    /// A script with `#!` and no code extension — it is started like a program.
    Script,
}

/// A program shipped inside the widget folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsideProgram {
    /// The full path.
    pub path: String,
    pub kind: ProgramKind,
}

/// A compiled program by the first bytes of the file: ELF (the shared check of
/// `.rxn` packages, [`crate::rxn_manifest::classify_file`]), and in addition a
/// Windows program (`MZ`, it runs through Wine) and Mach-O. Only the header is
/// looked at; nothing is run.
fn is_binary_program(path: &str, head: &[u8]) -> bool {
    let f = crate::rxn_manifest::ArchiveFile {
        path,
        head,
        executable: false,
    };
    crate::rxn_manifest::classify_file(&f) == Some(crate::rxn_manifest::ExecClass::Binary)
        || head.starts_with(b"MZ")
        || [
            [0xfe, 0xed, 0xfa, 0xce],
            [0xfe, 0xed, 0xfa, 0xcf],
            [0xcf, 0xfa, 0xed, 0xfe],
            [0xce, 0xfa, 0xed, 0xfe],
        ]
        .iter()
        .any(|m| head.starts_with(m))
}

/// Ready-made programs inside the widget folder: compiled ones (by the file header)
/// and scripts with `#!` and no code extension (`bin/tool`). A theme may call
/// them from Lua through a variable (`cfg.cli .. " metadata"`), so the command
/// alone does not tell the person that a foreign program runs; this list does.
fn inside_programs(io: &dyn LookIo, w: &Widget) -> Vec<InsideProgram> {
    if w.path != w.base {
        return Vec::new();
    }
    let mut all = Vec::new();
    walk(io, &w.base, 1, &mut all);
    let mut out = Vec::new();
    for p in all {
        let ext = ext_of(&p);
        if DATA_EXTS.contains(&ext.as_str()) {
            continue;
        }
        match io.read(&p) {
            Some(t) => {
                if t.starts_with("#!")
                    && (ext.is_empty() || !CODE_EXTS.contains(&ext.as_str()))
                    && !is_shell_ext(&ext)
                {
                    out.push(InsideProgram {
                        path: p,
                        kind: ProgramKind::Script,
                    });
                }
            }
            None => {
                if io
                    .read_bytes(&p)
                    .is_some_and(|b| is_binary_program(&p, &b[..b.len().min(8)]))
                {
                    out.push(InsideProgram {
                        path: p,
                        kind: ProgramKind::Binary,
                    });
                }
            }
        }
    }
    out
}

fn is_shell_ext(ext: &str) -> bool {
    matches!(ext, "sh" | "bash" | "zsh" | "py" | "pl" | "rb" | "lua")
}

/// The ready-made programs inside the widget `id` (see [`inside_programs`]).
pub fn widget_inside_programs(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Vec<InsideProgram> {
    inside_programs(io, &widget(io, ctx, id))
}

/// A path on a pseudo file system of the kernel (`/proc`, `/sys`, `/dev`):
/// its contents are the machine's live state, not a widget's code.
fn is_live_state_path(path: &str) -> bool {
    ["/proc", "/sys", "/dev"]
        .iter()
        .any(|root| path == *root || path.starts_with(&format!("{root}/")))
}

/// The fingerprint of the widget's code files: settings files, scripts (by extension
/// or `#!` in the first line) and files the directives reference.
/// Binary and other data (a cache, pictures) is not included.
fn fingerprint(io: &dyn LookIo, w: &Widget, refs: &[String]) -> String {
    let mut files: Vec<(String, String)> = Vec::new();
    let mut add = |path: &str, text: String| {
        if !files.iter().any(|(p, _)| p == path) {
            files.push((path.to_string(), text));
        }
    };
    for conf in &w.confs {
        if let Some(t) = io.read(conf) {
            add(conf, t);
        }
    }
    if w.path == w.base {
        let mut all = Vec::new();
        walk(io, &w.base, 1, &mut all);
        for p in all {
            let Some(t) = io.read(&p) else { continue };
            let code = CODE_EXTS.contains(&ext_of(&p).as_str())
                || t.starts_with("#!")
                || crate::conky_scan::looks_like_config(&t);
            if code {
                add(&p, t);
            }
        }
    }
    // A file of the kernel's live state (`cat /proc/loadavg`, `/sys/class/…`,
    // `/dev/…`) is data that changes from one read to the next, not code: in
    // the fingerprint it made the permission void at once, and a widget that
    // reads one could never be allowed (LMDE 7, 08.12.2026).
    for r in refs.iter().filter(|r| !is_live_state_path(r)) {
        if let Some(t) = io.read(r) {
            add(r, t);
        }
    }
    // A compiled program inside the widget: replacing it changes what runs, so
    // its bytes are in the fingerprint too (as hex of their hash, the text stays small).
    let mut binaries: Vec<(String, String)> = Vec::new();
    for p in inside_programs(io, w)
        .into_iter()
        .filter(|p| p.kind == ProgramKind::Binary)
    {
        if let Some(b) = io.read_bytes(&p.path) {
            let digest: String = Sha256::digest(&b)
                .iter()
                .map(|x| format!("{x:02x}"))
                .collect();
            binaries.push((p.path, format!("binary:{digest}")));
        }
    }
    for (p, t) in binaries {
        add(&p, t);
    }
    files.sort();
    let mut h = Sha256::new();
    for (p, t) in &files {
        h.update(rel(&w.base, p).as_bytes());
        h.update([0u8]);
        h.update((t.len() as u64).to_le_bytes());
        h.update(t.as_bytes());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The fingerprint of the code files of the widget `id` in its current form — the same as the
/// permission's. The widget snapshot for the tile (`conky_preview`) uses it to learn
/// that the widget changed and the snapshot needs to be retaken.
pub fn code_fingerprint(io: &dyn LookIo, ctx: &Ctx, id: &str) -> String {
    let w = widget(io, ctx, id);
    let refs = scan(io, ctx, &w).refs;
    fingerprint(io, &w, &refs)
}

/// The files of the widget `id` where it sets its look: settings files and Lua
/// scripts — every `.lua` of its directory and whatever `lua_load` loads (the same way
/// the dangerous directives check sees them). The color palette
/// (`conky_colors`) searches for colors exactly in them.
pub fn look_files(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Vec<String> {
    let w = widget(io, ctx, id);
    let mut out = w.confs.clone();
    let add = |p: String, out: &mut Vec<String>| {
        if !out.contains(&p) {
            out.push(p);
        }
    };
    if w.path == w.base {
        let mut all = Vec::new();
        walk(io, &w.base, 1, &mut all);
        for p in all.into_iter().filter(|p| ext_of(p) == "lua") {
            add(p, &mut out);
        }
    }
    for conf in &w.confs {
        let Some(text) = io.read(conf) else { continue };
        let work_dir = crate::de_apply::conky_work_dir(conf).to_string();
        for (kind, what) in scan_conf(&text) {
            if kind == RiskKind::LuaScript {
                if let Some(p) =
                    resolve(ctx, &work_dir, &what).or_else(|| Some(format!("{work_dir}/{what}")))
                {
                    if io.read(&p).is_some() {
                        add(p, &mut out);
                    }
                }
            }
        }
    }
    out
}

/// The widget runs commands, and the person allowed it exactly in its current form.
/// Rexon, when changing only the colors of such a widget, remembers the permission
/// again after the edit ([`remember`]) — our own edit must not make
/// the person answer the question about commands a second time.
pub fn trusted_as_is(io: &dyn LookIo, ctx: &Ctx, id: &str) -> bool {
    let w = widget(io, ctx, id);
    let Scan { risks, refs } = scan(io, ctx, &w);
    !risks.is_empty()
        && trusted_hash(io, ctx, &w.path).is_some_and(|h| h == fingerprint(io, &w, &refs))
}

/// The permissions file: `~/.config/rexon/conky-trust.json`.
pub fn trust_path(ctx: &Ctx) -> String {
    ctx.config("rexon/conky-trust.json")
}

fn trusted_hash(io: &dyn LookIo, ctx: &Ctx, key: &str) -> Option<String> {
    let text = io.read(&trust_path(ctx))?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v.get("widgets")?
        .get(key)?
        .get("sha256")?
        .as_str()
        .map(str::to_string)
}

/// The widget's state before a launch.
enum Verdict {
    /// Nothing to ask about: it only draws or is already allowed.
    Free,
    /// A question is needed; `changed` — it was allowed, but the files have changed since.
    Ask { risks: Vec<Risk>, changed: bool },
}

fn verdict(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Verdict {
    let w = widget(io, ctx, id);
    let Scan { mut risks, refs } = scan(io, ctx, &w);
    if risks.is_empty() {
        return Verdict::Free;
    }
    risks.sort_by(|a, b| a.kind.cmp(&b.kind));
    match trusted_hash(io, ctx, &w.path) {
        Some(h) if h == fingerprint(io, &w, &refs) => Verdict::Free,
        Some(_) => Verdict::Ask {
            risks,
            changed: true,
        },
        None => Verdict::Ask {
            risks,
            changed: false,
        },
    }
}

/// Remember the permission for the widget in its current form. `false` — the permissions
/// file was not written.
pub fn remember(io: &dyn LookIo, ctx: &Ctx, id: &str) -> bool {
    let w = widget(io, ctx, id);
    let refs = scan(io, ctx, &w).refs;
    let hash = fingerprint(io, &w, &refs);
    let path = trust_path(ctx);
    let mut v: serde_json::Value = io
        .read(&path)
        .and_then(|t| serde_json::from_str(&t).ok())
        .filter(serde_json::Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    v["version"] = serde_json::json!(1);
    if !v.get("widgets").is_some_and(serde_json::Value::is_object) {
        v["widgets"] = serde_json::json!({});
    }
    v["widgets"][w.path.as_str()] = serde_json::json!({ "sha256": hash });
    let text = serde_json::to_string_pretty(&v).unwrap_or_default();
    let ok = io.write(&path, &format!("{text}\n"));
    // An allowed widget can be snapshotted for the tile without a question.
    if ok {
        crate::conky_preview::want(ctx, id);
    }
    ok
}

// ============================================================================
// Words for the person
// ============================================================================

/// No more than this many files in the question.
const FILE_LIMIT: usize = 12;

/// No more than this many names in one list of a file line.
const NAME_LIMIT: usize = 6;

/// No more than this many commands in the details.
const DETAILS_LIMIT: usize = 200;

/// Where a file writes or deletes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    /// The widget's own folder.
    Own,
    /// The temporary folder (`/tmp`, `$XDG_RUNTIME_DIR`).
    Temp,
    /// A folder elsewhere: `~/.conky`, `/etc`.
    Folder(String),
    /// Known only at launch.
    Unknown,
}

/// What one file of the widget does — the line of the question.
#[derive(Debug, Default)]
struct Deeds {
    downloads: bool,
    hosts: Vec<String>,
    admin: bool,
    stops: bool,
    deletes: Vec<Place>,
    scripts: Vec<String>,
    /// Conky settings files the file brings up as windows (`conky -c net.rc &`):
    /// a launch script of several windows names every one of them.
    windows: Vec<String>,
    programs: Vec<String>,
    writes: Vec<Place>,
    lua: Vec<String>,
    /// Runs a command assembled while the widget works.
    opaque: bool,
    /// Runs code put together at run time (`eval`, `source "$x"`).
    dynamic: bool,
}

fn add<T: PartialEq>(list: &mut Vec<T>, item: T) {
    if !list.contains(&item) {
        list.push(item);
    }
}

/// The host of an address: `https://wttr.in/?format=3` → `wttr.in`.
fn host_of(word: &str) -> Option<String> {
    let w = word.trim_matches(|c| c == '"' || c == '\'');
    let (rest, scheme) = match w.split_once("://") {
        Some((_, r)) => (r, true),
        None => (w, false),
    };
    let host: String = rest
        .chars()
        .take_while(|c| !matches!(c, '/' | '?' | ':' | '#' | '@'))
        .collect();
    let host = host.to_ascii_lowercase();
    let labels: Vec<&str> = host.split('.').collect();
    let tld_ok = labels
        .last()
        .is_some_and(|t| t.len() >= 2 && t.bytes().all(|c| c.is_ascii_lowercase()));
    let plain = host
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-');
    // Without a scheme, `name.ext` with a file extension is a file, not a host.
    let file_like = !scheme
        && !rest.contains('/')
        && CODE_EXTS
            .iter()
            .chain(
                [
                    "txt", "json", "xml", "log", "conf", "cache", "pid", "png", "jpg", "html",
                ]
                .iter(),
            )
            .any(|e| labels.last() == Some(e));
    (labels.len() >= 2 && tld_ok && plain && !file_like && !host.starts_with('.')).then_some(host)
}

/// Options of `curl`/`wget` followed by a value that is not the address.
const NET_VALUE_OPTIONS: &[&str] = &[
    "-o",
    "--output",
    "-O",
    "--output-document",
    "-H",
    "--header",
    "-d",
    "--data",
    "-A",
    "--user-agent",
    "-u",
    "--user",
    "-x",
    "--proxy",
    "-e",
    "--referer",
    "-T",
    "--upload-file",
    "-m",
    "--max-time",
    "--connect-timeout",
    "-w",
    "--write-out",
    "-X",
    "--request",
    "-b",
    "--cookie",
    "-c",
    "--cookie-jar",
    "-P",
    "--directory-prefix",
    "-t",
    "--tries",
    "-T",
    "--timeout",
    "-U",
];

struct Describe<'a> {
    ctx: &'a Ctx,
    /// The widget folder.
    base: &'a str,
}

impl Describe<'_> {
    /// A path for the person: inside the widget — relative, in the home directory — from `~`.
    fn show_path(&self, path: &str) -> String {
        let r = rel(self.base, path);
        if r != path {
            return r;
        }
        crate::utils::home_tilde(path, &self.ctx.home)
    }

    /// Where an expanded path lies; `dir` — the path is a folder itself (not a file in it).
    fn place(&self, path: &str, work_dir: &str, dir: bool) -> Option<Place> {
        let t = path.trim();
        if t.is_empty() || t == "-" || t.starts_with("/dev/") {
            return None;
        }
        // `{}` — a file `xargs`/`find -exec` hands over.
        if t.contains('$') || t.contains(UNKNOWN_PART) || t.contains("{}") {
            return Some(Place::Unknown);
        }
        let abs = resolve(self.ctx, work_dir, t)
            .unwrap_or_else(|| format!("{}/{t}", work_dir.trim_end_matches('/')));
        let base = self.base.trim_end_matches('/');
        if abs == base || abs.starts_with(&format!("{base}/")) {
            return Some(Place::Own);
        }
        let home = self.ctx.home.trim_end_matches('/');
        let in_home = abs == home || abs.starts_with(&format!("{home}/"));
        if !in_home
            && (abs.starts_with("/tmp")
                || abs.starts_with("/run/user")
                || abs.starts_with("/var/tmp"))
        {
            return Some(Place::Temp);
        }
        let abs = abs.trim_end_matches('/');
        let folder = if dir || path.ends_with('/') {
            abs
        } else {
            abs.rsplit_once('/').map(|(d, _)| d).unwrap_or(abs)
        };
        Some(Place::Folder(self.show_path(if folder.is_empty() {
            "/"
        } else {
            folder
        })))
    }

    /// A script a command runs: the path for the person.
    fn script(&self, word: &str, work_dir: &str) -> String {
        match resolve(self.ctx, work_dir, word) {
            Some(p) if !word.contains('$') => self.show_path(&p),
            _ => word.to_string(),
        }
    }

    /// One simple command → what it does. `sh` — the script it is from (its
    /// variables, loops and functions), `None` for a command from a settings file or Lua.
    fn command(
        &self,
        d: &mut Deeds,
        cmd: &ShellCmd,
        sh: Option<&ShellScript>,
        work_dir: &str,
        script_dir: &str,
    ) {
        let expand = |w: &str| match sh {
            Some(sh) => sh.expand(w, &self.ctx.home, script_dir),
            None => w.to_string(),
        };
        let p = cmd.program.as_str();
        if cmd.admin {
            d.admin = true;
        }
        if cmd.runs_dynamic_code(sh) {
            d.dynamic = true;
        }
        // What `find`/`xargs`/`su -c` run themselves is described as their own command.
        for inner in &cmd.nested {
            self.command(d, inner, sh, work_dir, script_dir);
        }
        for o in &cmd.outputs {
            if let Some(pl) = self.place(&expand(o), work_dir, false) {
                add(&mut d.writes, pl);
            }
        }
        let positional: Vec<&String> = cmd.args.iter().filter(|a| !a.starts_with('-')).collect();
        // Conky itself is no news, the windows it is told to draw are: the
        // question names every settings file a launch script brings up.
        if p.rsplit('/').next() == Some("conky") {
            let mut args = cmd.args.iter();
            while let Some(a) = args.next() {
                let file = if a == "-c" || a == "--config" {
                    args.next().cloned()
                } else {
                    a.strip_prefix("--config=").map(str::to_string)
                };
                let Some(file) = file else { continue };
                let file = expand(&file);
                let name = file.rsplit('/').next().unwrap_or(&file);
                if !name.is_empty() {
                    add(&mut d.windows, name.to_string());
                }
            }
            return;
        }
        if p.is_empty()
            || p == "$0"
            || p == "${0}"
            || sh.is_some_and(|sh| sh.functions.iter().any(|f| f == p))
        {
            return;
        }
        if p.contains(UNKNOWN_PART) && !p.contains('/') {
            d.opaque = true;
            return;
        }
        if KILLERS.contains(&p) {
            d.stops = true;
        } else if NETWORK_PROGRAMS.contains(&p) {
            d.downloads = true;
            let mut skip = false;
            let mut found = false;
            for (i, a) in cmd.args.iter().enumerate() {
                if skip {
                    skip = false;
                    if ["-o", "--output", "-O", "--output-document"]
                        .contains(&cmd.args[i - 1].as_str())
                    {
                        if let Some(pl) = self.place(&expand(a), work_dir, false) {
                            add(&mut d.writes, pl);
                        }
                    }
                    continue;
                }
                if a.starts_with('-') {
                    skip = NET_VALUE_OPTIONS.contains(&a.as_str());
                    continue;
                }
                let alts = sh
                    .map(|sh| sh.alternatives(a))
                    .unwrap_or_else(|| vec![a.clone()]);
                for alt in alts {
                    if found && !alt.contains("://") {
                        continue;
                    }
                    if let Some(h) = host_of(&expand(&alt)) {
                        add(&mut d.hosts, h);
                        found = true;
                    }
                }
            }
        } else if DELETERS.contains(&p) {
            for a in &positional {
                if let Some(pl) = self.place(&expand(a), work_dir, true) {
                    add(&mut d.deletes, pl);
                }
            }
            if positional.is_empty() {
                add(&mut d.deletes, Place::Unknown);
            }
        } else if ["mkdir", "touch", "tee"].contains(&p) {
            for a in &positional {
                if let Some(pl) = self.place(&expand(a), work_dir, p == "mkdir") {
                    add(&mut d.writes, pl);
                }
            }
        } else if ["cp", "mv", "install", "ln", "rsync"].contains(&p) {
            if let Some(last) = positional.last().filter(|_| positional.len() >= 2) {
                if let Some(pl) = self.place(&expand(last), work_dir, last.ends_with('/')) {
                    add(&mut d.writes, pl);
                }
            }
        } else if INTERPRETERS.contains(&p) {
            if let Some(i) = cmd.args.iter().position(|a| a == "-c") {
                if let Some(code) = cmd.args.get(i + 1) {
                    self.line(d, code, sh, work_dir, script_dir);
                }
            } else if let Some(script) = positional.first() {
                add(&mut d.scripts, self.script(&expand(script), work_dir));
            }
        } else if let Some(var) = p
            .strip_prefix("${")
            .and_then(|v| v.strip_suffix('}'))
            .or_else(|| p.strip_prefix('$'))
            .filter(|v| !v.is_empty() && v.bytes().all(is_ident))
        {
            // `"$s"` from `for s in "${DIR}"/scripts/*.sh` — the scripts of the loop.
            let list = sh
                .and_then(|sh| sh.loops.iter().find(|(n, _)| n == var))
                .map(|(_, l)| l.clone())
                .unwrap_or_default();
            let functions_only = !list.is_empty()
                && list
                    .iter()
                    .all(|w| sh.is_some_and(|sh| sh.functions.contains(w)));
            if functions_only {
                return;
            }
            let paths: Vec<&String> = list.iter().filter(|w| w.contains('/')).collect();
            if paths.is_empty() {
                d.opaque = true;
            }
            for w in paths {
                add(&mut d.scripts, self.script(&expand(w), work_dir));
            }
        } else if p.contains('/') {
            let x = expand(p);
            let system = ["/usr/", "/bin/", "/sbin/", "/opt/"]
                .iter()
                .any(|s| x.starts_with(s));
            if system {
                let name = x.rsplit('/').next().unwrap_or(&x).to_string();
                if !QUIET_PROGRAMS.contains(&name.as_str()) && !TEXT_TOOLS.contains(&name.as_str())
                {
                    add(&mut d.programs, name);
                }
            } else {
                add(&mut d.scripts, self.script(&x, work_dir));
            }
        } else if !QUIET_PROGRAMS.contains(&p)
            && !TEXT_TOOLS.contains(&p)
            && !BUILTINS.contains(&p)
            && !p.contains('$')
        {
            add(&mut d.programs, p.to_string());
        }
    }

    /// A command line from a settings file or Lua (or a `bash -c` string).
    fn line(
        &self,
        d: &mut Deeds,
        text: &str,
        sh: Option<&ShellScript>,
        work_dir: &str,
        script_dir: &str,
    ) {
        for seg in simple_commands(text) {
            if let Segment::Command(c) = parse_segment(&seg, &[]) {
                self.command(d, &c, sh, work_dir, script_dir);
            }
        }
    }
}

/// The words of one file line: "downloads from the internet: wttr.in; starts programs: sensors".
fn deeds_text(d: &Deeds) -> String {
    let list = |items: &[String]| {
        let mut shown: Vec<String> = items.iter().take(NAME_LIMIT).cloned().collect();
        if items.len() > NAME_LIMIT {
            shown.push("…".to_string());
        }
        shown.join(", ")
    };
    let places = |items: &[Place]| -> Option<String> {
        let mut names: Vec<String> = Vec::new();
        for p in items {
            let name = match p {
                Place::Own => tr("in its own folder"),
                Place::Temp => tr("in the temporary folder"),
                // TRANSLATORS: %1 is a folder path (~/.conky, /etc).
                Place::Folder(f) => trf("in the folder %1", &[f]),
                Place::Unknown => continue,
            };
            add(&mut names, name);
        }
        (!names.is_empty()).then(|| list(&names))
    };
    let mut facts: Vec<String> = Vec::new();
    if d.downloads {
        facts.push(if d.hosts.is_empty() {
            tr("downloads from the internet")
        } else {
            // TRANSLATORS: %1 is a list of site names (wttr.in, example.org).
            trf("downloads from the internet (%1)", &[&list(&d.hosts)])
        });
    }
    if d.admin {
        facts.push(tr("asks for administrator rights"));
    }
    if !d.deletes.is_empty() {
        facts.push(match places(&d.deletes) {
            // TRANSLATORS: %1 is a list of places: “in its own folder”, “in the folder ~/.conky”.
            Some(p) => trf("deletes files %1", &[&p]),
            None => tr("deletes files"),
        });
    }
    if d.stops {
        facts.push(tr("stops running programs"));
    }
    if !d.scripts.is_empty() {
        // TRANSLATORS: %1 is a list of script files of the widget.
        facts.push(trf("runs scripts: %1", &[&list(&d.scripts)]));
    }
    if !d.windows.is_empty() {
        // TRANSLATORS: %1 is a list of Conky settings files (clock.rc, net.rc) — each one a widget window.
        facts.push(trf("starts Conky windows: %1", &[&list(&d.windows)]));
    }
    if !d.programs.is_empty() {
        // TRANSLATORS: %1 is a list of program names (sensors, nvidia-smi).
        facts.push(trf("starts programs: %1", &[&list(&d.programs)]));
    }
    if d.opaque {
        facts.push(tr(
            "runs a command it puts together while working (see the details)",
        ));
    }
    if d.dynamic {
        facts.push(tr(
            "runs code it puts together while working: what exactly cannot be known in advance",
        ));
    }
    if !d.writes.is_empty() {
        facts.push(match places(&d.writes) {
            // TRANSLATORS: %1 is a list of places: “in its own folder”, “in the temporary folder”, “in the folder ~/.conky”.
            Some(p) => trf("writes files %1", &[&p]),
            None => tr("writes files"),
        });
    }
    if !d.lua.is_empty() {
        // TRANSLATORS: %1 is a list of Lua script files.
        facts.push(trf("loads Lua scripts: %1", &[&list(&d.lua)]));
    }
    if facts.is_empty() {
        return tr("only reads and formats data, starts no other programs");
    }
    facts.join("; ")
}

/// The question before a launch: the title, the text with one line per file
/// (what it does, in words), and the details — the commands as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub title: String,
    pub text: String,
    /// The commands as written in the files, grouped by file: for those who
    /// want to read them. The window shows them folded.
    pub details: String,
}

/// The widget's files with what each does (`(file, words)`) and the details.
fn describe(
    io: &dyn LookIo,
    ctx: &Ctx,
    w: &Widget,
    risks: &[Risk],
) -> (Vec<(String, String)>, String) {
    let ds = Describe { ctx, base: &w.base };
    // The files in the order the person reads them: the settings files first.
    let mut files: Vec<String> = Vec::new();
    for c in &w.confs {
        let r = rel(&w.base, c);
        if risks.iter().any(|x| x.file == r) {
            add(&mut files, r);
        }
    }
    for r in risks {
        add(&mut files, r.file.clone());
    }
    let mut lines: Vec<(String, String)> = Vec::new();
    let mut details = String::new();
    let mut shown = 0usize;
    for file in &files {
        let path = if file.starts_with('/') {
            file.clone()
        } else {
            format!("{}/{file}", w.base.trim_end_matches('/'))
        };
        let script_dir = path
            .rsplit_once('/')
            .map(|(d, _)| d.to_string())
            .unwrap_or_else(|| w.base.clone());
        let mut d = Deeds::default();
        let mut raw: Vec<String> = Vec::new();
        if from_shell_script(&Risk {
            kind: RiskKind::Command,
            what: String::new(),
            file: file.clone(),
        }) {
            let text = io.read(&path).unwrap_or_default();
            let sh = ShellScript::parse(&text);
            // A script runs from the folder it was started in: for a theme that is the widget folder.
            for cmd in sh.commands() {
                ds.command(&mut d, &cmd, Some(&sh), &w.base, &script_dir);
                if cmd.worth_showing(&sh) {
                    add(&mut raw, cmd.text.clone());
                }
            }
        } else {
            let work_dir = w
                .confs
                .first()
                .map(|c| crate::de_apply::conky_work_dir(c).to_string())
                .unwrap_or_else(|| w.base.clone());
            for r in risks.iter().filter(|r| &r.file == file) {
                match r.kind {
                    RiskKind::Command
                        if r.what.starts_with("os.execute(") || r.what.starts_with("io.popen(") =>
                    {
                        d.opaque = true
                    }
                    RiskKind::Command => ds.line(&mut d, &r.what, None, &work_dir, &script_dir),
                    RiskKind::LuaScript => add(&mut d.lua, ds.script(&r.what, &work_dir)),
                    RiskKind::Network => {
                        d.downloads = true;
                        if let Some(h) = host_of(&r.what) {
                            add(&mut d.hosts, h);
                        }
                    }
                }
                add(&mut raw, r.what.clone());
            }
        }
        lines.push((file.clone(), deeds_text(&d)));
        if !raw.is_empty() && shown < DETAILS_LIMIT {
            if !details.is_empty() {
                details.push_str("\n\n");
            }
            details.push_str(file);
            details.push(':');
            for cmd in raw {
                if shown >= DETAILS_LIMIT {
                    break;
                }
                details.push_str("\n    ");
                details.push_str(&cmd);
                shown += 1;
            }
        }
    }
    let total: usize = risks.len();
    if shown >= DETAILS_LIMIT && total > shown {
        details.push_str("\n    ");
        details.push_str(&ntr(
            "…and %n more.",
            "…and %n more.",
            (total - shown) as u64,
        ));
    }
    (lines, details)
}

/// The question before a launch. `None` — nothing to ask about: the widget
/// only draws or is already allowed in its current form.
pub fn start_ask(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Option<Question> {
    let Verdict::Ask { risks, changed } = verdict(io, ctx, id) else {
        return None;
    };
    let title = crate::conky_scan::widget_display_title(io, ctx, id);
    let w = widget(io, ctx, id);
    let mut text = String::new();
    if changed {
        text.push_str(&changed_since_allowed_text());
        text.push_str("\n\n");
    }
    text.push_str(&trf(
        // TRANSLATORS: %1 is the widget name.
        "The Conky widget “%1” doesn't just draw: it runs programs on your computer with your rights. \
         Check what it does before starting it.",
        &[&title],
    ));
    let (lines, details) = describe(io, ctx, &w, &risks);
    let programs = inside_programs(io, &w);
    if !programs.is_empty() {
        text.push_str("\n\n");
        text.push_str(&ntr(
            "⚠️ The widget contains a program that will run on your computer:",
            "⚠️ The widget contains programs that will run on your computer:",
            programs.len() as u64,
        ));
        for p in programs.iter().take(FILE_LIMIT) {
            let name = p.path.rsplit('/').next().unwrap_or(&p.path);
            let at = rel(&w.base, &p.path);
            let words = match p.kind {
                ProgramKind::Binary => trf(
                    // TRANSLATORS: %1 is a program file name, %2 its path inside the widget.
                    "%1 (%2) — a ready-made program: its code can't be read or checked",
                    &[&name, &at],
                ),
                ProgramKind::Script => trf(
                    // TRANSLATORS: %1 is a script file name, %2 its path inside the widget.
                    "%1 (%2) — a script that starts like a program",
                    &[&name, &at],
                ),
            };
            text.push_str(&format!("\n• {words}."));
        }
        if programs.len() > FILE_LIMIT {
            text.push_str("\n• ");
            text.push_str(&ntr(
                "…and %n more.",
                "…and %n more.",
                (programs.len() - FILE_LIMIT) as u64,
            ));
        }
    }
    text.push_str("\n\n");
    text.push_str(&tr("What its files do:"));
    for (file, words) in lines.iter().take(FILE_LIMIT) {
        text.push_str(&format!("\n• {file}: {words}."));
    }
    if lines.len() > FILE_LIMIT {
        text.push_str("\n• ");
        text.push_str(&ntr(
            "…and %n more.",
            "…and %n more.",
            (lines.len() - FILE_LIMIT) as u64,
        ));
    }
    text.push_str("\n\n");
    text.push_str(&tr(
        "Allow it only if you trust where the widget came from. Rexon will remember the answer \
         until the widget's files change.",
    ));
    let details = format!(
        "{}\n\n{details}",
        tr("The commands as they are written in the widget's files:")
    );
    Some(Question {
        title: tr("Allow the widget to run commands?"),
        text,
        details,
    })
}

/// [`start_ask`] without the details: `(title, text)`.
pub fn start_question(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Option<(String, String)> {
    start_ask(io, ctx, id).map(|q| (q.title, q.text))
}

/// The label of the button that unfolds the details in the question window.
pub fn details_label() -> String {
    tr("Show the commands")
}

/// The refusal of the "Start" button while the widget is not allowed (the interface asks
/// the question before the launch; launches that bypass the question come here — "Install
/// and apply" from the store). `None` — it may be started.
pub fn start_refusal(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Option<String> {
    let Verdict::Ask { .. } = verdict(io, ctx, id) else {
        return None;
    };
    Some(trf(
        // TRANSLATORS: %1 is the widget name; “▶️ Start” is the button on its tile.
        "The widget “%1” wasn't started: it runs commands or scripts, and you haven't allowed that yet. \
         Press “▶️ Start” on its tile to see what it runs.",
        &[&crate::conky_scan::widget_display_title(io, ctx, id)],
    ))
}

/// The explanation in the question when the widget was allowed, but its files have changed
/// since.
pub fn changed_since_allowed_text() -> String {
    tr("⚠️ The widget's files have changed since you allowed it.")
}

/// The result when the person did not allow it.
pub fn declined_text(id: &str) -> String {
    trf(
        // TRANSLATORS: %1 is the widget name.
        "The widget “%1” wasn't started: you didn't allow it to run commands.",
        &[&crate::conky_scan::widget_title(id)],
    )
}

// ============================================================================
// File manager actions (Nemo, Caja): what a menu item runs
// ============================================================================
//
// A Nemo or Caja menu item runs a command with the person's rights every time it
// is chosen, and a catalog action brings scripts with it. Like a Conky widget,
// it is enabled only after the person has seen what it runs; the answer is
// remembered by the fingerprint of its files (`~/.config/rexon/action-trust.json`),
// an edited or updated action asks again.

/// The action under question: its files and code.
struct MenuAction {
    /// The menu item file(s): the `.nemo_action`, or the caja `.desktop` and its
    /// background menu companion.
    files: Vec<String>,
    /// The folder with the action's code (`~/.local/share/nemo/actions/<key>`),
    /// or the folder of the item file when it has no code of its own.
    base: String,
    /// The commands as the menu item runs them, by file.
    commands: Vec<(String, Vec<String>)>,
    /// The name in the interface language.
    title: String,
}

impl MenuAction {
    fn widget(&self) -> Widget {
        Widget {
            path: self.base.clone(),
            base: self.base.clone(),
            confs: self.files.clone(),
        }
    }
}

/// The commands of a `.nemo_action`: `Exec` and the `exec` conditions, with the
/// `<…>` form written out against the actions folder.
fn nemo_commands(text: &str, dir: &str) -> Vec<String> {
    let entries = crate::caja_actions::group_entries(text, crate::caja_actions::NEMO_GROUP);
    let custom = |v: &str| {
        let t = v.trim();
        if t.starts_with('<') && t.ends_with('>') {
            format!(
                "{dir}/{}",
                t.trim_start_matches('<')
                    .split(['<', '>'])
                    .next()
                    .unwrap_or("")
            )
        } else {
            t.to_string()
        }
    };
    let mut out = Vec::new();
    for e in &entries {
        match e.key.as_str() {
            "Exec" => out.push(custom(&e.value)),
            "Conditions" => {
                for c in e.value.split(';') {
                    if let Some(cmd) = c.trim().strip_prefix("exec ") {
                        out.push(custom(cmd));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The action behind the local tile `local:<section>:<file>` of the Nemo or
/// Caja actions section. `None` — not such a tile, or its file is not there.
fn menu_action(io: &dyn LookIo, ctx: &Ctx, item_id: &str) -> Option<MenuAction> {
    use crate::caja_actions as ca;
    let section = crate::de_apply::apply_kind_of_local_id(item_id)?;
    let name = item_id.rsplit_once(':')?.1;
    if name.contains('/') || name.starts_with('.') {
        return None;
    }
    let kind = crate::categories::category_kind(section)?;
    let row = crate::de_customization::row(kind)?;
    let nemo_dir = crate::de_customization::row(crate::de_apply::NEMO_KIND)?.dest_path(&ctx.home);
    let has_dir = |d: &str| !io.list_dir(d).is_empty();
    if kind == crate::de_apply::NEMO_KIND {
        let dirs = [
            row.dest_path(&ctx.home),
            crate::de_apply::system_dir(row, "/usr"),
        ];
        let dir = dirs
            .into_iter()
            .find(|d| io.read(&format!("{d}/{name}")).is_some())?;
        let file = format!("{dir}/{name}");
        let text = io.read(&file)?;
        let code = format!(
            "{dir}/{}",
            name.strip_suffix(".nemo_action").unwrap_or(name)
        );
        let title =
            crate::installed_scan::nemo_action_info(&text, &crate::i18n::current_language()).name;
        return Some(MenuAction {
            commands: vec![(file.clone(), nemo_commands(&text, &dir))],
            files: vec![file],
            base: if has_dir(&code) { code } else { dir },
            title: if title.is_empty() {
                name.to_string()
            } else {
                title
            },
        });
    }
    if kind != crate::de_apply::CAJA_KIND {
        return None;
    }
    let dir = row.dest_path(&ctx.home);
    let file = format!("{dir}/{name}");
    let text = io.read(&file)?;
    let mut files = vec![file.clone()];
    let mut commands = vec![(file, ca::commands(&text))];
    if let Some(key) = ca::key_of_file(name) {
        let companion = format!("{dir}/{}", ca::file_names(key).1);
        if companion != files[0] {
            if let Some(t) = io.read(&companion) {
                commands.push((companion.clone(), ca::commands(&t)));
                files.push(companion);
            }
        }
    }
    let code = ca::origin(&text).map(|k| format!("{nemo_dir}/{k}"));
    let title = ca::label(&text, &crate::i18n::current_language()).0;
    Some(MenuAction {
        files,
        base: code.filter(|c| has_dir(c)).unwrap_or(dir),
        commands,
        title: if title.is_empty() {
            name.to_string()
        } else {
            title
        },
    })
}

/// The permissions file of file manager actions: `~/.config/rexon/action-trust.json`.
pub fn action_trust_path(ctx: &Ctx) -> String {
    ctx.config("rexon/action-trust.json")
}

fn action_trusted_hash(io: &dyn LookIo, ctx: &Ctx, key: &str) -> Option<String> {
    let text = io.read(&action_trust_path(ctx))?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v.get("actions")?
        .get(key)?
        .get("sha256")?
        .as_str()
        .map(str::to_string)
}

/// Whether `item_id` is a tile of the Nemo or Caja actions section whose
/// "Enable" now turns it ON (a press on an enabled one turns it off).
fn enabling(io: &dyn LookIo, ctx: &Ctx, item_id: &str) -> bool {
    let Some(section) = crate::de_apply::apply_kind_of_local_id(item_id) else {
        return false;
    };
    let Some(kind) = crate::categories::category_kind(section) else {
        return false;
    };
    let name = item_id.rsplit_once(':').map_or("", |(_, n)| n);
    (kind == crate::de_apply::NEMO_KIND || kind == crate::de_apply::CAJA_KIND)
        && !crate::de_apply::addon_enabled(io, ctx, kind, name)
}

/// The question before ENABLING a Nemo or Caja action (the local tile
/// `item_id`): what the menu item runs, in words and as written. `None` — no
/// question: this is not such a tile, the press turns it off, or the person
/// already allowed it in its current form.
pub fn action_enable_ask(io: &dyn LookIo, ctx: &Ctx, item_id: &str) -> Option<Question> {
    if !enabling(io, ctx, item_id) {
        return None;
    }
    let a = menu_action(io, ctx, item_id)?;
    let w = a.widget();
    let hash = fingerprint(io, &w, &[]);
    let trusted = action_trusted_hash(io, ctx, &a.files[0]);
    if trusted.as_deref() == Some(hash.as_str()) {
        return None;
    }
    let ds = Describe { ctx, base: &a.base };
    let mut lines: Vec<(String, String)> = Vec::new();
    let mut details = String::new();
    let push_details = |file: &str, cmds: &[String], details: &mut String| {
        if cmds.is_empty() {
            return;
        }
        if !details.is_empty() {
            details.push_str("\n\n");
        }
        details.push_str(file);
        details.push(':');
        for c in cmds.iter().take(DETAILS_LIMIT) {
            details.push_str("\n    ");
            details.push_str(c);
        }
    };
    // The item files are named by their role, not by a path (rule #13): the
    // second one is the folder background menu of the same action.
    for (i, (_, cmds)) in a.commands.iter().enumerate() {
        let mut d = Deeds::default();
        for c in cmds {
            ds.line(&mut d, c, None, &a.base, &a.base);
        }
        let label = if i == 0 {
            tr("the menu item")
        } else {
            tr("the menu item on the folder background")
        };
        lines.push((label.clone(), deeds_text(&d)));
        push_details(&label, cmds, &mut details);
    }
    // The scripts in the action's folder: shell ones are read command by command,
    // the others are named (their language is not parsed).
    if a.base != a.files[0].rsplit_once('/').map_or("", |(d, _)| d) {
        let mut all = Vec::new();
        walk(io, &a.base, 1, &mut all);
        all.sort();
        for p in all {
            let ext = ext_of(&p);
            let Some(text) = io.read(&p) else { continue };
            if matches!(ext.as_str(), "sh" | "bash")
                || (ext.is_empty()
                    && text.starts_with("#!/bin/")
                    && text.lines().next().is_some_and(|l| l.contains("sh")))
            {
                let sh = ShellScript::parse(&text);
                let script_dir = p
                    .rsplit_once('/')
                    .map_or(a.base.clone(), |(d, _)| d.to_string());
                let mut d = Deeds::default();
                let mut raw = Vec::new();
                for cmd in sh.commands() {
                    ds.command(&mut d, &cmd, Some(&sh), &a.base, &script_dir);
                    if cmd.worth_showing(&sh) {
                        add(&mut raw, cmd.text.clone());
                    }
                }
                lines.push((rel(&a.base, &p), deeds_text(&d)));
                push_details(&rel(&a.base, &p), &raw, &mut details);
            } else if CODE_EXTS.contains(&ext.as_str()) || text.starts_with("#!") {
                lines.push((
                    rel(&a.base, &p),
                    tr("a program in another language: Rexon can't tell what it does"),
                ));
            }
        }
    }
    let mut text = String::new();
    if trusted.is_some() {
        text.push_str(&tr(
            "⚠️ The action's files have changed since you allowed it.",
        ));
        text.push_str("\n\n");
    }
    text.push_str(&trf(
        // TRANSLATORS: %1 is the name of a file manager menu item.
        "The menu item “%1” runs programs on your computer with your rights each time you choose it. \
         Check what it does before turning it on.",
        &[&a.title],
    ));
    let programs = inside_programs(io, &w);
    let binaries: Vec<&InsideProgram> = programs
        .iter()
        .filter(|p| p.kind == ProgramKind::Binary)
        .collect();
    if !binaries.is_empty() {
        text.push_str("\n\n");
        text.push_str(&ntr(
            "⚠️ The action contains a ready-made program: its code can't be read or checked:",
            "⚠️ The action contains ready-made programs: their code can't be read or checked:",
            binaries.len() as u64,
        ));
        for p in binaries.iter().take(FILE_LIMIT) {
            text.push_str(&format!("\n• {}", rel(&a.base, &p.path)));
        }
    }
    text.push_str("\n\n");
    text.push_str(&tr("What its files do:"));
    for (file, words) in lines.iter().take(FILE_LIMIT) {
        text.push_str(&format!("\n• {file}: {words}."));
    }
    if lines.len() > FILE_LIMIT {
        text.push_str("\n• ");
        text.push_str(&ntr(
            "…and %n more.",
            "…and %n more.",
            (lines.len() - FILE_LIMIT) as u64,
        ));
    }
    text.push_str("\n\n");
    text.push_str(&tr(
        "Turn it on only if you trust where the action came from. Rexon will remember the answer \
         until the action's files change.",
    ));
    Some(Question {
        title: tr("Allow the menu item to run commands?"),
        text,
        details: format!(
            "{}\n\n{details}",
            tr("The commands as they are written in the action's files:")
        ),
    })
}

/// Remember that the person allowed the action of tile `item_id` in its current
/// form. `false` — the permissions file was not written (or no such action).
pub fn remember_action(io: &dyn LookIo, ctx: &Ctx, item_id: &str) -> bool {
    let Some(a) = menu_action(io, ctx, item_id) else {
        return false;
    };
    let hash = fingerprint(io, &a.widget(), &[]);
    let path = action_trust_path(ctx);
    let mut v: serde_json::Value = io
        .read(&path)
        .and_then(|t| serde_json::from_str(&t).ok())
        .filter(serde_json::Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    v["version"] = serde_json::json!(1);
    if !v.get("actions").is_some_and(serde_json::Value::is_object) {
        v["actions"] = serde_json::json!({});
    }
    v["actions"][a.files[0].as_str()] = serde_json::json!({ "sha256": hash });
    let text = serde_json::to_string_pretty(&v).unwrap_or_default();
    io.write(&path, &format!("{text}\n"))
}

/// The outcome when the person did not allow the action.
pub fn action_declined_text(io: &dyn LookIo, ctx: &Ctx, item_id: &str) -> String {
    let name = menu_action(io, ctx, item_id).map_or_else(
        || {
            item_id
                .rsplit_once(':')
                .map_or(item_id, |(_, n)| n)
                .to_string()
        },
        |a| a.title,
    );
    trf(
        // TRANSLATORS: %1 is the name of a file manager menu item.
        "“%1” stays off: you didn't allow it to run commands.",
        &[&name],
    )
}

// ============================================================================
// Health: what the widget is missing (the parity plan, item 40)
// ============================================================================

/// Shell words that are not programs: built-in commands and keywords.
/// Their absence from PATH is no problem.
const SHELL_WORDS: &[&str] = &[
    "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac",
    "in", "function", "echo", "printf", "cd", "test", "[", "[[", "]", "]]", "export", "local",
    "read", "set", "unset", "eval", "source", ".", "true", "false", "exit", "return", "shift",
    "let", "declare", "type", "wait", "trap", "!", "{", "}", "(", ")",
];

/// Wrappers followed by the real program.
const WRAPPERS: &[&str] = &[
    "env", "sudo", "nice", "nohup", "exec", "command", "stdbuf", "ionice",
];

/// Programs every system has (coreutils, procps, util-linux, grep, sed, awk,
/// findutils, the shell, iproute2): a widget calling them needs nothing, and
/// they are never named as missing — not even on a stand whose `PATH` is short.
const BASE_PROGRAMS: &[&str] = &[
    // coreutils
    "basename", "cat", "cut", "date", "df", "dirname", "du", "echo", "env", "expr", "fold", "head",
    "id", "ls", "nproc", "paste", "printf", "readlink", "realpath", "seq", "sleep", "sort", "stat",
    "tail", "tee", "tr", "uname", "uniq", "wc", "whoami", "yes", "numfmt", // procps
    "free", "kill", "pgrep", "pidof", "pkill", "ps", "top", "uptime", "vmstat", "w", "watch",
    // util-linux
    "cal", "dmesg", "findmnt", "lsblk", "lscpu", "mount", "rev", "column",
    // text tools and the shell
    "grep", "egrep", "fgrep", "sed", "awk", "gawk", "find", "xargs", "sh", "bash",
    // iproute2
    "ip", "ss",
];

/// The programs of a command a widget may miss: [`command_programs`] without
/// the [`BASE_PROGRAMS`].
fn needed_programs(cmd: &str) -> Vec<String> {
    command_programs(cmd)
        .into_iter()
        .filter(|p| !BASE_PROGRAMS.contains(&p.as_str()))
        .collect()
}

/// A program the widget is missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingProgram {
    pub program: String,
    /// The package on this distribution family; `None` — Rexon does not know it
    /// or must not install it (nvidia-smi comes with the driver).
    pub package: Option<String>,
    /// A package from the AUR when the repositories do not have the program: Rexon does not
    /// install it, but names it — the person will install it themselves.
    pub aur: Option<String>,
}

/// What the widget is missing in order to work.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Health {
    /// Scripts and files the widget references that are missing — as
    /// written in the widget.
    pub missing_files: Vec<String>,
    pub missing_programs: Vec<MissingProgram>,
    /// Missing programs of another desktop (`nautilus` on MATE) with their
    /// desktop: not installed by themselves — the person's choice decides
    /// ([`crate::conky_foreign`]).
    pub foreign: Vec<(String, &'static str)>,
    /// A missing file names `~/.config/conky/<name>/…`, and the widget holds
    /// several folders `<name>` with it: `(name, those folders relative to
    /// the widget)`. The path repair does not guess
    /// ([`crate::de_apply::conky_own_folder`]).
    pub ambiguous: Vec<(String, Vec<String>)>,
}

impl Health {
    pub fn is_fine(&self) -> bool {
        self.missing_files.is_empty() && self.missing_programs.is_empty() && self.foreign.is_empty()
    }

    /// Packages that can be installed (without repeats).
    pub fn packages(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for p in self
            .missing_programs
            .iter()
            .filter_map(|m| m.package.clone())
        {
            if !out.contains(&p) {
                out.push(p);
            }
        }
        out
    }
}

/// The package of the program `program` for the family `family` — only an exact record of
/// the `utils::TOOL_PACKAGES` table (without "as in Debian" for unfamiliar
/// families and without AUR-only packages: a regular install does not install them).
pub fn program_package(program: &str, family: &str) -> Option<String> {
    crate::utils::TOOL_PACKAGES
        .iter()
        .find(|(bin, _)| *bin == program)?
        .1
        .iter()
        .find(|(f, _)| *f == family)
        .map(|(_, pkg)| *pkg)
        .filter(|pkg| !pkg.is_empty() && *pkg != "—" && !pkg.contains('('))
        .map(str::to_string)
}

/// The AUR package of the program `program` when the repositories of the family
/// `family` do not have it (the "from AUR" mark of the `utils::TOOL_PACKAGES` table).
pub fn program_aur_package(program: &str, family: &str) -> Option<String> {
    crate::utils::TOOL_PACKAGES
        .iter()
        .find(|(bin, _)| *bin == program)?
        .1
        .iter()
        .find(|(f, _)| *f == family)?
        .1
        .strip_suffix(crate::utils::AUR_ONLY_MARK)
        .map(str::to_string)
}

/// The programs of a shell command: the first word of each link (`a | b; c &&
/// d`), without `X=1` assignments, wrappers (`env`, `sudo`) and built-in words.
/// Words with `$`, paths and quoted expressions are skipped: a path is
/// a file, and `$X` is known only at launch.
fn command_programs(cmd: &str) -> Vec<String> {
    let text = command_segments(cmd);
    let mut out: Vec<String> = Vec::new();
    for seg in text.lines() {
        let mut words = seg.split_whitespace().peekable();
        while let Some(w) = words.peek() {
            let assignment = w
                .split_once('=')
                .is_some_and(|(k, _)| !k.is_empty() && k.bytes().all(is_ident));
            if assignment || WRAPPERS.contains(w) || w.starts_with('-') {
                words.next();
            } else {
                break;
            }
        }
        let Some(first) = words.next() else { continue };
        let prog = first.trim_matches(|c| c == '"' || c == '\'');
        let plain = !prog.is_empty()
            && !prog.contains([
                '/', '$', '{', '}', '<', '>', '=', '*', '"', '\'', '…', '|', ';', '&', '(', ')',
                '`',
            ])
            && !prog.chars().all(|c| c.is_ascii_digit());
        if plain && !SHELL_WORDS.contains(&prog) && !out.iter().any(|p| p == prog) {
            out.push(prog.to_string());
        }
    }
    out
}

/// A shell command with each simple command on its own line — the shared
/// splitter of the question and of the missing programs check
/// ([`simple_commands`]): separators inside quotes are data (an argument of sed,
/// awk or jq, `sed "s|\<.|\U&|g"`), a `$(…)` is a command of its own, tests,
/// arithmetic and `case` labels are not commands.
fn command_segments(cmd: &str) -> String {
    simple_commands(cmd).join("\n")
}

/// Programs the commands of the widget `id` call (`cava`, `sensors`) —
/// for the dependency list of a set saved to a file: another machine may
/// not have them. A Lua call with an expression is not parsed (the command is known
/// only at launch), the Conky program itself does not count.
pub fn widget_programs(io: &dyn LookIo, ctx: &Ctx, id: &str) -> Vec<String> {
    let w = widget(io, ctx, id);
    let mut out: Vec<String> = Vec::new();
    for r in scan(io, ctx, &w).risks {
        if r.kind != RiskKind::Command
            || r.what.starts_with("os.execute(")
            || r.what.starts_with("io.popen(")
            || from_shell_script(&r)
        {
            continue;
        }
        for prog in needed_programs(&r.what) {
            if prog != "conky" && !out.contains(&prog) {
                out.push(prog);
            }
        }
    }
    for prog in theme_programs(io, &w) {
        if !out.contains(&prog) {
            out.push(prog);
        }
    }
    out
}

/// The folders of widget folder `base` through `io` (at most 8 levels and
/// 4000 entries), for [`ambiguous_own_folder`].
fn io_dirs(io: &dyn LookIo, base: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![(base.trim_end_matches('/').to_string(), 0usize)];
    let mut seen = 0;
    while let Some((dir, depth)) = stack.pop() {
        for n in io.list_dir(&dir) {
            seen += 1;
            if seen > 4000 {
                return out;
            }
            let p = format!("{dir}/{n}");
            if depth < 8 && !io.list_dir(&p).is_empty() {
                out.push(p.clone());
                stack.push((p, depth + 1));
            }
        }
    }
    out.sort();
    out
}

/// A missing file `path` under `~/.config/conky/<name>/…` (or `~/.conky/…`)
/// that several folders `<name>` of the widget hold: `(name, those folders
/// relative to the widget)`.
fn ambiguous_own_folder(
    io: &dyn LookIo,
    ctx: &Ctx,
    base: &str,
    dirs: &[String],
    path: &str,
) -> Option<(String, Vec<String>)> {
    let home = format!("{}/", ctx.home.trim_end_matches('/'));
    let rel = path.strip_prefix(&home)?;
    let tail = [".config/conky/", ".config/Conky/", ".conky/", ".Conky/"]
        .iter()
        .find_map(|r| rel.strip_prefix(r))?;
    let parts: Vec<&str> = tail.split('/').filter(|p| !p.is_empty()).collect();
    let exists = |p: &str| io.read(p).is_some() || !io.list_dir(p).is_empty();
    let is_dir = |p: &str| !io.list_dir(p).is_empty();
    let named = |n: &str| crate::de_apply::conky_dirs_named(dirs, n);
    match crate::de_apply::conky_own_folder(&parts, false, &exists, &is_dir, &named) {
        crate::de_apply::ConkyOwnFolder::Many(found) => {
            let base = format!("{}/", base.trim_end_matches('/'));
            Some((
                parts[0].to_string(),
                found
                    .iter()
                    .map(|d| d.strip_prefix(&base).unwrap_or(d).to_string())
                    .collect(),
            ))
        }
        _ => None,
    }
}

/// The health check of the widget `id`: missing scripts (`lua_load`,
/// shell scripts in commands) and programs from commands — with a package for
/// the family `family` (`system::PkgFamily::as_str`).
pub fn health(io: &dyn LookIo, ctx: &Ctx, id: &str, family: &str) -> Health {
    let w = widget(io, ctx, id);
    let risks = scan(io, ctx, &w).risks;
    let work_dir = w
        .confs
        .first()
        .map(|c| crate::de_apply::conky_work_dir(c).to_string())
        .unwrap_or_else(|| w.base.clone());
    let mut h = Health::default();
    let widget_dirs = io_dirs(io, &w.base);
    let missing_file = |h: &mut Health, what: &str, path: String| {
        if io.read(&path).is_none()
            && io.list_dir(&path).is_empty()
            && !h.missing_files.iter().any(|f| f == what)
        {
            h.missing_files.push(what.to_string());
            if let Some(many) = ambiguous_own_folder(io, ctx, &w.base, &widget_dirs, &path) {
                if !h.ambiguous.contains(&many) {
                    h.ambiguous.push(many);
                }
            }
        }
    };
    for r in &risks {
        match r.kind {
            RiskKind::LuaScript => {
                let path = resolve(ctx, &work_dir, &r.what)
                    .unwrap_or_else(|| format!("{work_dir}/{}", r.what));
                missing_file(&mut h, &r.what, path);
            }
            RiskKind::Command => {
                // A Lua call with an expression — the command is known only at
                // launch. Lines of the theme's shell script are only for
                // the question ([`from_shell_script`]).
                if r.what.starts_with("os.execute(")
                    || r.what.starts_with("io.popen(")
                    || from_shell_script(r)
                {
                    continue;
                }
                for t in r.what.split_whitespace() {
                    let t = t.trim_matches(|c| c == '"' || c == '\'');
                    if !CODE_EXTS.contains(&ext_of(t).as_str())
                        || t.contains('$')
                        || t.contains(UNKNOWN_PART)
                    {
                        continue;
                    }
                    if let Some(path) = resolve(ctx, &work_dir, t) {
                        missing_file(&mut h, t, path);
                    }
                }
                for prog in needed_programs(&r.what) {
                    if io.have(&prog) || h.missing_programs.iter().any(|m| m.program == prog) {
                        continue;
                    }
                    let package = program_package(&prog, family);
                    let aur = program_aur_package(&prog, family);
                    h.missing_programs.push(MissingProgram {
                        program: prog,
                        package,
                        aur,
                    });
                }
            }
            RiskKind::Network => {}
        }
    }
    // Programs and Python modules the author's install script checks for
    // (`install.sh`: `command -v gdbus`, `python3 -c "import Xlib"`) — only
    // those with a known package (`conky_package::requirements`).
    if w.path == w.base {
        for need in crate::conky_package::requirements(io, &w.base) {
            if crate::conky_package::present(io, &ctx.home, &need)
                || h.missing_programs.iter().any(|m| m.program == need)
            {
                continue;
            }
            let package = program_package(&need, family);
            let aur = program_aur_package(&need, family);
            h.missing_programs.push(MissingProgram {
                program: need,
                package,
                aur,
            });
        }
    }
    // Programs the theme names itself (`theme.json`, `requires`).
    for prog in theme_programs(io, &w) {
        if io.have(&prog) || h.missing_programs.iter().any(|m| m.program == prog) {
            continue;
        }
        let package = program_package(&prog, family);
        let aur = program_aur_package(&prog, family);
        h.missing_programs.push(MissingProgram {
            program: prog,
            package,
            aur,
        });
    }
    // Programs of another desktop go aside: what to do with them is the
    // person's choice, not an automatic install.
    let (foreign, own): (Vec<MissingProgram>, Vec<MissingProgram>) =
        std::mem::take(&mut h.missing_programs)
            .into_iter()
            .partition(|m| crate::conky_foreign::foreign_desktop(&m.program, &ctx.de).is_some());
    h.missing_programs = own;
    h.foreign = foreign
        .into_iter()
        .filter_map(|m| {
            crate::conky_foreign::foreign_desktop(&m.program, &ctx.de).map(|d| (m.program, d))
        })
        .collect();
    h
}

/// The programs one part (`conf`) of the widget `id` needs, read the same
/// way as its label ([`crate::conky_topics::part_commands`]): the programs
/// of its commands, and the music player it is about — `exaile` for a part
/// that runs `conkyExaile.py` under `${if_running exaile}`. A part about
/// several players shows whichever runs: none of them is needed then, nor
/// the commands about them. `${if_running X}` of anything but a known player
/// is a check, not a need ("Dropbox is running"); conky's own variables
/// (`${mpd_title}`) need nothing; [`BASE_PROGRAMS`] are always there.
pub fn part_programs(io: &dyn LookIo, ctx: &Ctx, id: &str, conf: &str) -> Vec<String> {
    use crate::conky_topics::{command_player, part_commands};
    let w = widget(io, ctx, id);
    let pc = part_commands(io, conf, &w.base, &ctx.home);
    let mut players: Vec<&'static str> = Vec::new();
    for p in pc
        .running
        .iter()
        .chain(&pc.commands)
        .filter_map(|c| command_player(c))
    {
        if !players.contains(&p) {
            players.push(p);
        }
    }
    let mut out: Vec<String> = Vec::new();
    for cmd in &pc.commands {
        if players.len() > 1 && command_player(cmd).is_some() {
            continue;
        }
        for prog in needed_programs(cmd) {
            if prog != "conky" && !out.contains(&prog) {
                out.push(prog);
            }
        }
    }
    if let [player] = players.as_slice() {
        if !out.iter().any(|p| p == player) {
            out.push(player.to_string());
        }
    }
    out
}

/// What the part `conf` of the widget `id` is missing: its programs
/// ([`part_programs`]) that are not on the machine, each with its package for
/// the family `family`. Programs of another desktop are left to the widget's
/// own choice ([`crate::conky_foreign`]).
pub fn part_missing(
    io: &dyn LookIo,
    ctx: &Ctx,
    id: &str,
    conf: &str,
    family: &str,
) -> Vec<MissingProgram> {
    part_programs(io, ctx, id, conf)
        .into_iter()
        .filter(|p| !io.have(p))
        .filter(|p| crate::conky_foreign::foreign_desktop(p, &ctx.de).is_none())
        .map(|program| MissingProgram {
            package: program_package(&program, family),
            aur: program_aur_package(&program, family),
            program,
        })
        .collect()
}

/// The line under a widget part that lacks programs, and its button.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct PartNeeds {
    /// "Needs the program exaile — not installed." and what to do; empty —
    /// the part has everything.
    pub text: String,
    /// "📦 Install" when Rexon can install them itself (official
    /// repositories); empty — no button.
    pub install: String,
}

/// The line of a part missing `missing` (`installable` — Rexon can install
/// packages here). Repository packages get the button; a program only in the
/// AUR is named with an example command; one whose package Rexon does not
/// know is said so honestly, without a button.
pub fn part_needs(missing: &[MissingProgram], installable: bool) -> PartNeeds {
    if missing.is_empty() {
        return PartNeeds::default();
    }
    // Plain names, as in the start warning ([`warning`]): quotes differ by
    // language.
    let names = |list: &[&MissingProgram]| -> String {
        list.iter()
            .map(|m| m.program.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let all: Vec<&MissingProgram> = missing.iter().collect();
    let mut parts = vec![crate::i18n::fill(
        // TRANSLATORS: under a part of a Conky widget; %1 is a list of
        // programs.
        &ntr(
            "Needs the program %1 — not installed.",
            "Needs the programs %1 — not installed.",
            all.len() as u64,
        ),
        &[&names(&all)],
    )];
    let repo: Vec<&MissingProgram> = missing
        .iter()
        .filter(|m| installable && m.package.is_some())
        .collect();
    let aur: Vec<&MissingProgram> = missing
        .iter()
        .filter(|m| m.package.is_none() && m.aur.is_some())
        .collect();
    let by_hand: Vec<&MissingProgram> = missing
        .iter()
        .filter(|m| !installable && m.package.is_some())
        .collect();
    let unknown: Vec<&MissingProgram> = missing
        .iter()
        .filter(|m| m.package.is_none() && m.aur.is_none())
        .collect();
    if !aur.is_empty() {
        let pkgs: Vec<&str> = aur.iter().filter_map(|m| m.aur.as_deref()).collect();
        parts.push(crate::i18n::fill(
            // TRANSLATORS: %1 is a list of programs, %2 an example command
            // that installs them from the AUR (yay -S …).
            &ntr(
                "%1 is only in the AUR — install it yourself, for example: %2.",
                "%1 are only in the AUR — install them yourself, for example: %2.",
                aur.len() as u64,
            ),
            &[&names(&aur), &format!("yay -S {}", pkgs.join(" "))],
        ));
    }
    if !by_hand.is_empty() {
        parts.push(trf(
            // TRANSLATORS: %1 is a list of programs.
            "Install %1 yourself and start the widget again.",
            &[&names(&by_hand)],
        ));
    }
    if !unknown.is_empty() {
        parts.push(crate::i18n::fill(
            // TRANSLATORS: %1 is a list of programs.
            &ntr(
                "Rexon doesn't know which package has %1 — install it yourself.",
                "Rexon doesn't know which packages have %1 — install them yourself.",
                unknown.len() as u64,
            ),
            &[&names(&unknown)],
        ));
    }
    PartNeeds {
        text: parts.join(" "),
        install: if repo.is_empty() {
            String::new()
        } else {
            tr("📦 Install")
        },
    }
}

/// The lines of the parts `confs` of the widget `id`, in the same order.
pub fn parts_needs(
    io: &dyn LookIo,
    ctx: &Ctx,
    id: &str,
    confs: &[String],
    family: &str,
    installable: bool,
) -> Vec<PartNeeds> {
    confs
        .iter()
        .map(|conf| part_needs(&part_missing(io, ctx, id, conf, family), installable))
        .collect()
}

/// The part's "📦 Install": the packages of its missing programs from the
/// official repositories, through the shared install path of the widgets
/// ([`install_packages_live`]: pkexec + helper, one password window, no
/// "Yes/No" question). Then the part is checked anew — the disk decides.
/// `(ok, message)` for the page.
pub fn live_install_part(id: &str, conf: &str) -> (bool, String) {
    let io = crate::animations::SystemIo;
    let ctx = Ctx::live();
    let (family, installable) = live_family();
    let missing = part_missing(&io, &ctx, id, conf, &family);
    let packages: Vec<String> = {
        let mut out: Vec<String> = Vec::new();
        for p in missing.iter().filter_map(|m| m.package.clone()) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
        out
    };
    if !installable || packages.is_empty() {
        let text = part_needs(&missing, installable).text;
        return (missing.is_empty(), text);
    }
    if let Err(why) = install_packages_live(&packages) {
        crate::log_warn!(
            "conky",
            "packages of a widget part did not install ({}): {why}",
            packages.join(", ")
        );
        return (false, trf("Installation failed: %1.", &[&why]));
    }
    let fresh = part_missing(&io, &ctx, id, conf, &family);
    if fresh.iter().any(|m| m.package.is_some()) {
        return (false, part_needs(&fresh, installable).text);
    }
    (
        true,
        crate::partial_install::widget_completed_text(&crate::conky_scan::widget_title(id)),
    )
}

/// Programs from the theme description (`theme.json`, the `requires` field) — for a widget
/// that is a folder.
fn theme_programs(io: &dyn LookIo, w: &Widget) -> Vec<String> {
    if w.path != w.base {
        return Vec::new();
    }
    crate::conky_theme::meta(io, &w.base)
        .map(|m| crate::conky_theme::required_programs(&m))
        .unwrap_or_default()
}

/// What to do with launching a widget that is missing something. The owner's
/// decision of 28.11.2026: a widget always starts. Rexon installs programs
/// from the official repositories itself, without a "Yes/No" question (the
/// protection is the polkit password window); what did not install, or is
/// only in the AUR or nowhere, is named in a warning next to the start result
/// (it replaced the "all or nothing" rule of 24.10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartPlan {
    /// There are enough programs — start.
    Go,
    /// First install these packages (repositories only), then
    /// [`after_install`].
    Install(Vec<String>),
    /// Start, with a warning: what is missing and what to do.
    Warn(String),
}

/// The button with which the person will retry: the tile's "▶️ Start" or
/// the widget part's button (a part does not install packages — the tile launch does).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Retry {
    Tile,
    Part,
    /// "Apply" of a widget set (the window or `rexon --conky-set`).
    Set,
    /// The "Start at login" switch: at login the widget will start
    /// without Rexon, so the programs are installed when it is turned on.
    Autostart,
}

/// The launch warning: which programs keep the widget from working fully and
/// what to do with each. `installable` — Rexon can install packages here;
/// `failed` — the reason what was being installed did not install.
fn warning(id: &str, h: &Health, installable: bool, failed: Option<&str>, retry: Retry) -> String {
    let all: Vec<&str> = h
        .missing_programs
        .iter()
        .map(|m| m.program.as_str())
        .collect();
    let repo: Vec<&MissingProgram> = h
        .missing_programs
        .iter()
        .filter(|m| installable && m.package.is_some())
        .collect();
    let aur: Vec<&MissingProgram> = h
        .missing_programs
        .iter()
        .filter(|m| m.package.is_none() && m.aur.is_some())
        .collect();
    let none: Vec<&str> = h
        .missing_programs
        .iter()
        .filter(|m| m.aur.is_none() && !(installable && m.package.is_some()))
        .map(|m| m.program.as_str())
        .collect();
    let n = all.len() as u64;
    let mut parts = vec![crate::i18n::fill(
        // TRANSLATORS: %1 is the widget name, %2 a list of programs.
        &ntr(
            "⚠️ Without the program %2 the widget “%1” doesn't fully work.",
            "⚠️ Without the programs %2 the widget “%1” doesn't fully work.",
            n,
        ),
        &[&crate::conky_scan::widget_title(id), &all.join(", ")],
    )];
    // The password window was closed — that is "changed my mind", not a breakage: we do not
    // repeat the reason, the advice below is about the password anyway.
    if let Some(why) =
        failed.filter(|w| *w != crate::appearance_installer::password_not_confirmed())
    {
        parts.push(trf("Installation failed: %1.", &[&why]));
    }
    if !aur.is_empty() {
        let names: Vec<&str> = aur.iter().map(|m| m.program.as_str()).collect();
        let pkgs: Vec<&str> = aur.iter().filter_map(|m| m.aur.as_deref()).collect();
        parts.push(crate::i18n::fill(
            // TRANSLATORS: %1 is a list of programs, %2 an example command
            // that installs them from the AUR (yay -S …).
            &ntr(
                "%1 is only in the AUR — install it (for example, %2) and start the widget again.",
                "%1 are only in the AUR — install them (for example, %2) and start the widget again.",
                names.len() as u64,
            ),
            &[&names.join(", "), &format!("yay -S {}", pkgs.join(" "))],
        ));
    }
    if !none.is_empty() {
        parts.push(trf(
            // TRANSLATORS: %1 is a list of programs.
            "Install %1 yourself and start the widget again.",
            &[&none.join(", ")],
        ));
    }
    // Nothing to install by hand — a repeated "Start" will install everything itself.
    if !repo.is_empty() && aur.is_empty() && none.is_empty() {
        let n = repo.len() as u64;
        let start = tr("▶️ Start");
        parts.push(match retry {
            Retry::Tile => crate::i18n::fill(
                // TRANSLATORS: %1 is the label of the widget's start button.
                &ntr(
                    "Stop the widget, press “%1” again and enter the password to install it.",
                    "Stop the widget, press “%1” again and enter the password to install them.",
                    n,
                ),
                &[&start],
            ),
            Retry::Part => crate::i18n::fill(
                // TRANSLATORS: %1 is the label of the start button on the
                // widget's tile.
                &ntr(
                    "Start the widget with “%1” on its tile and enter the password to install it.",
                    "Start the widget with “%1” on its tile and enter the password to install them.",
                    n,
                ),
                &[&start],
            ),
            Retry::Set => ntr(
                "Apply the set again and enter the password to install it.",
                "Apply the set again and enter the password to install them.",
                n,
            ),
            Retry::Autostart => crate::i18n::fill(
                // TRANSLATORS: %1 is the label of the widget's autostart switch.
                &ntr(
                    "Turn on “%1” again and enter the password to install it.",
                    "Turn on “%1” again and enter the password to install them.",
                    n,
                ),
                &[&crate::appearance_page::detail_autostart_text()],
            ),
        });
    }
    parts.join(" ")
}

/// The launch plan of the widget `id` from its check (`installable` — not SteamOS,
/// not an immutable system). Only what is in the official
/// repositories is installed, and only when that is enough: if something will have to be installed
/// by the person (AUR, no package), no password is asked at all.
pub fn start_plan(id: &str, h: &Health, installable: bool) -> StartPlan {
    plan_for(id, h, installable, Retry::Tile)
}

fn plan_for(id: &str, h: &Health, installable: bool, retry: Retry) -> StartPlan {
    if h.missing_programs.is_empty() {
        return StartPlan::Go;
    }
    // What can be installed is installed; the rest goes into the warning.
    let mut packages: Vec<String> = Vec::new();
    for p in h
        .missing_programs
        .iter()
        .filter(|_| installable)
        .filter_map(|m| m.package.clone())
    {
        if !packages.contains(&p) {
            packages.push(p);
        }
    }
    if packages.is_empty() {
        StartPlan::Warn(warning(id, h, installable, None, retry))
    } else {
        StartPlan::Install(packages)
    }
}

/// The plan after installing the [`StartPlan::Install`] packages: `fresh` — the widget
/// check done ANEW (what got installed is decided by the disk, not the return code), `result` —
/// the install outcome. The widget starts in any case; what is still missing is a warning.
pub fn after_install(
    id: &str,
    before: &Health,
    fresh: &Health,
    result: &Result<(), String>,
) -> StartPlan {
    after_install_for(id, before, fresh, result, Retry::Tile)
}

fn after_install_for(
    id: &str,
    before: &Health,
    fresh: &Health,
    result: &Result<(), String>,
    retry: Retry,
) -> StartPlan {
    match result {
        Err(why) => StartPlan::Warn(warning(id, before, true, Some(why), retry)),
        Ok(()) if fresh.missing_programs.is_empty() => StartPlan::Go,
        // Installed, but something is still missing — nothing else to install it with.
        Ok(()) => StartPlan::Warn(warning(id, fresh, false, None, retry)),
    }
}

/// Whether the widget is ready to start: `Ok(note)` — start (the note — the
/// warning about missing programs and [`files_note`] — is appended to the
/// result). Since 28.11.2026 missing programs never give `Err`: the widget
/// starts in any case.
pub type Readiness = Result<Option<String>, String>;

/// The shared path before launching the widgets `ids` — for the tile's "▶️
/// Start", a set's "Apply" and `rexon --conky-set`: checking
/// each ([`health`]), the missing packages from the official repositories of
/// ALL widgets — with one `install` (one password window for the whole
/// set, without a "Yes/No" question), then a check anew: what did not install
/// is a warning next to the start result, and the widget starts anyway
/// (`retry` — which button to retry with). The answer is one per `id`,
/// in the same order.
pub fn prepare_start(
    io: &dyn LookIo,
    ctx: &Ctx,
    ids: &[String],
    family: &str,
    installable: bool,
    retry: Retry,
    install: &dyn Fn(&[String]) -> Result<(), String>,
) -> Vec<Readiness> {
    use crate::conky_foreign::Choice;
    // Programs of another desktop: with the "install" answer they are
    // missing programs like any other; otherwise stand-ins or a note.
    let check = |id: &String| {
        let mut h = health(io, ctx, id, family);
        if crate::conky_foreign::effective(io, ctx, id) == Choice::Install {
            for (program, _) in std::mem::take(&mut h.foreign) {
                let package = program_package(&program, family);
                let aur = program_aur_package(&program, family);
                h.missing_programs.push(MissingProgram {
                    program,
                    package,
                    aur,
                });
            }
        }
        h
    };
    let checks: Vec<(Health, StartPlan)> = ids
        .iter()
        .map(|id| {
            let h = check(id);
            let plan = plan_for(id, &h, installable, retry);
            (h, plan)
        })
        .collect();
    let mut packages: Vec<String> = Vec::new();
    for (_, plan) in &checks {
        if let StartPlan::Install(list) = plan {
            for p in list {
                if !packages.contains(p) {
                    packages.push(p.clone());
                }
            }
        }
    }
    let result = if packages.is_empty() {
        Ok(())
    } else {
        install(&packages)
    };
    ids.iter()
        .zip(checks)
        .map(|(id, (h, plan))| {
            let plan = match plan {
                StartPlan::Install(_) => after_install_for(id, &h, &check(id), &result, retry),
                other => other,
            };
            let mut notes: Vec<String> = Vec::new();
            if let StartPlan::Warn(text) = plan {
                notes.push(text);
            }
            match crate::conky_foreign::effective(io, ctx, id) {
                Choice::AsIs => notes.extend(crate::conky_foreign::as_is_note(&h.foreign)),
                Choice::Native => {
                    notes.extend(crate::conky_foreign::native_note(&h.foreign, &ctx.de))
                }
                Choice::Install => {}
            }
            notes.extend(files_note(&h));
            // The paths Rexon repaired in the widget's files (now or before):
            // the widget works, but its author should hear about it.
            notes.extend(crate::de_apply::conky_repairs_note_of(io, ctx, id));
            Ok((!notes.is_empty()).then(|| notes.join(" ")))
        })
        .collect()
}

/// [`prepare_start`] on this machine: packages — [`install_packages_live`]
/// (pkexec + helper, repositories only).
pub fn live_prepare_start(ids: &[String], retry: Retry) -> Vec<Readiness> {
    // The path repair first (`de_apply::conky_prepare`): a widget installed
    // before a repair rule existed is fixed here, and the check below does
    // not report files that are only written at the wrong place. Repeating
    // it changes nothing.
    let ctx = Ctx::live();
    for id in ids {
        crate::de_apply::conky_prepare(&ctx, id);
    }
    let (family, installable) = live_family();
    let install = |packages: &[String]| {
        let result = install_packages_live(packages);
        if let Err(why) = &result {
            crate::log_warn!(
                "conky",
                "пакеты виджетов Conky не встали ({}): {why}",
                packages.join(", ")
            );
        }
        result
    };
    prepare_start(
        &crate::animations::SystemIo,
        &Ctx::live(),
        ids,
        &family,
        installable,
        retry,
        &install,
    )
}

/// The warning for the widget part's button: it runs in the interface thread
/// and does not install packages, and the part starts anyway. `None` — there
/// are enough programs.
pub fn part_warning(id: &str, h: &Health, installable: bool) -> Option<String> {
    (!h.missing_programs.is_empty()).then(|| warning(id, h, installable, None, Retry::Part))
}

/// Missing widget files — appended to the launch result (a package cannot
/// install them). `None` — everything is in place.
pub fn files_note(h: &Health) -> Option<String> {
    // `@CONFIG_DIR@/panel.lua` is not a lost file but a blank of an install
    // package that was not filled in (`conky_package`).
    let (blanks, files): (Vec<String>, Vec<String>) = h
        .missing_files
        .iter()
        .cloned()
        .partition(|f| !crate::conky_package::placeholder_tokens(f).is_empty());
    let mut parts: Vec<String> = Vec::new();
    if !files.is_empty() {
        parts.push(trf(
            "⚠️ The widget's files are missing: %1.",
            &[&files.join(", ")],
        ));
    }
    parts.extend(crate::conky_package::blanks_note(&blanks));
    for (name, folders) in &h.ambiguous {
        parts.push(trf(
            // TRANSLATORS: %1 is a folder name the widget's files refer to
            // (“skyrim”), %2 the list of folders with that name inside the widget.
            "The widget's files refer to the folder “%1”, and the widget has several of them (%2): \
             Rexon can't tell which one the author meant, so it left those paths as they were.",
            &[name, &folders.join(", ")],
        ));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// THIS machine's package family and whether Rexon can install packages on it
/// (on SteamOS and immutable systems a system package will not install).
pub fn live_family() -> (String, bool) {
    let detector = crate::system::DistroDetector::detect_live();
    let installable = !detector.is_steamos() && !detector.is_immutable();
    (detector.family_live().as_str().to_string(), installable)
}

/// Install the widget's missing packages the same way as all of Rexon's package
/// installs (pkexec + `rexon-pkg-helper`), but only from the official
/// repositories (`appearance_installer::live_install_repo_packages`): the AUR
/// is not built without a question.
/// `Err` — the reason for the person.
pub fn install_packages_live(packages: &[String]) -> Result<(), String> {
    if !live_family().1 {
        return Err(tr("Rexon can't install programs on this system by itself."));
    }
    crate::appearance_installer::live_install_repo_packages(
        packages,
        crate::privilege::op::PkgSource::Tools,
    )
}

// ============================================================================
// Old Lua scripts on a new conky
// ============================================================================

/// The mark of the lines Rexon appends to a widget's Lua script.
pub const LUA_COMPAT_MARK: &str =
    "-- Rexon: newer Conky keeps the X11 drawing functions in a separate module.";

/// A widget's Lua script that draws through `cairo_xlib_*` without
/// `require 'cairo_xlib'` — with this line (and `require 'cairo'` if that
/// is missing too), otherwise `None`.
///
/// WHY. The new conky (1.25) keeps the X11 drawing functions in a separate
/// `cairo_xlib` module; a script written for earlier releases (there they were
/// provided by `require 'cairo'`) fails on the very first frame:
/// `cairo_xlib_surface_create` is `nil` (measured 15.11.2026 on Jhalak).
/// It is included via `pcall`: on an old conky that has no such module, the
/// line breaks nothing. A repeat changes nothing.
pub fn lua_xlib_compat(text: &str) -> Option<String> {
    let code = strip_lua_comments(text);
    if !code.contains("cairo_xlib_") || text.contains(LUA_COMPAT_MARK) {
        return None;
    }
    let names = |m: &str| [format!("'{m}'"), format!("\"{m}\""), format!("[[{m}]]")];
    let has = |m: &str| names(m).iter().any(|n| code.contains(n.as_str()));
    if has("cairo_xlib") {
        return None;
    }
    let mut add = format!("{LUA_COMPAT_MARK}\n");
    if !has("cairo") {
        add.push_str("pcall(require, 'cairo')\n");
    }
    add.push_str("pcall(require, 'cairo_xlib')\n");
    // The `#!` line stays first.
    let at = if text.starts_with("#!") {
        text.find('\n').map_or(text.len(), |p| p + 1)
    } else {
        0
    };
    let mut out = String::with_capacity(text.len() + add.len() + 1);
    out.push_str(&text[..at]);
    if at == text.len() && at > 0 && !text.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&add);
    out.push_str(&text[at..]);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The question before turning on a Caja action: the commands of its menu item
    /// and of the scripts in its folder, remembered by fingerprint; an edited
    /// script asks again, a press that turns it off never asks.
    #[test]
    fn menu_action_asks_before_enabling() {
        let home = std::env::temp_dir().join(format!("rexon-action-ask-{}", std::process::id()));
        let code = home.join(".local/share/nemo/actions/a@b");
        let menu = home.join(".local/share/file-manager/actions");
        std::fs::create_dir_all(&code).unwrap();
        std::fs::create_dir_all(&menu).unwrap();
        std::fs::write(
            code.join("run.sh"),
            "#!/bin/bash\nrm -rf \"$1.tmp\"\ncurl https://example.org/x\n",
        )
        .unwrap();
        let env = crate::caja_actions::Env {
            actions_dir: home
                .join(".local/share/nemo/actions")
                .to_string_lossy()
                .into_owned(),
            home: home.to_string_lossy().into_owned(),
            terminal: vec!["mate-terminal".into(), "-x".into()],
            zenity: None,
        };
        let t = crate::caja_actions::translate(
            "a@b",
            "[Nemo Action]\nName=Clean up\nExec=<a@b/run.sh %F>\nSelection=notnone\nExtensions=any;\n",
            &[],
            &env,
            false,
        )
        .unwrap();
        std::fs::write(menu.join(&t.files[0].0), &t.files[0].1).unwrap();
        let io = crate::animations::SystemIo;
        let ctx = Ctx {
            home: env.home.clone(),
            xdg_config_home: None,
            wayland: false,
            de: "mate".into(),
        };
        let id = "local:cajaactions:rexon-a@b.desktop";
        let q = action_enable_ask(&io, &ctx, id).expect("a question before the first enabling");
        assert!(q.text.contains("Clean up"), "{}", q.text);
        assert!(q.text.contains("run.sh"), "{}", q.text);
        assert!(
            !q.text.contains("file-manager/actions"),
            "no paths for the item: {}",
            q.text
        );
        assert!(q.details.contains("rm -rf"), "{}", q.details);
        assert!(q.details.contains("run.sh %F"), "{}", q.details);
        assert!(remember_action(&io, &ctx, id));
        assert!(
            action_enable_ask(&io, &ctx, id).is_none(),
            "allowed as it is"
        );
        std::fs::write(code.join("run.sh"), "#!/bin/bash\nrm -rf ~\n").unwrap();
        let again = action_enable_ask(&io, &ctx, id).expect("the script changed");
        assert!(again.text.starts_with("⚠️"), "{}", again.text);
        // Enabled now: the press turns it off, no question.
        let on = crate::caja_actions::with_enabled(&t.files[0].1, true);
        std::fs::write(menu.join(&t.files[0].0), on).unwrap();
        assert!(action_enable_ask(&io, &ctx, id).is_none());
        // Not an action tile at all.
        assert!(action_enable_ask(&io, &ctx, "local:gtk:Adwaita").is_none());
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn lua_xlib_compat_adds_require_once() {
        // Jhalak: `require 'cairo'` is there, `cairo_xlib` is not.
        let jhalak = "require 'cairo'\nfunction conky_main()\n  local cs = cairo_xlib_surface_create(conky_window.display)\nend\n";
        let fixed = lua_xlib_compat(jhalak).expect("нужна строка");
        assert!(fixed.starts_with(LUA_COMPAT_MARK), "{fixed}");
        assert!(
            fixed.contains("pcall(require, 'cairo_xlib')\nrequire 'cairo'\n"),
            "{fixed}"
        );
        assert!(
            !fixed.contains("pcall(require, 'cairo')"),
            "cairo уже подключён: {fixed}"
        );
        assert_eq!(lua_xlib_compat(&fixed), None, "повтор");
        // Not a single require — both; `#!` stays first.
        let bare = "#!/usr/bin/lua\ncs = cairo_xlib_surface_create(a)";
        let fixed = lua_xlib_compat(bare).unwrap();
        assert!(fixed.starts_with("#!/usr/bin/lua\n-- Rexon:"), "{fixed}");
        assert!(
            fixed.contains("pcall(require, 'cairo')\npcall(require, 'cairo_xlib')\ncs ="),
            "{fixed}"
        );
        // Already included in any notation; mentioned only in a comment;
        // a script without X11 drawing — not touched.
        assert_eq!(
            lua_xlib_compat("require(\"cairo_xlib\")\ncairo_xlib_surface_create(a)"),
            None
        );
        assert_eq!(
            lua_xlib_compat("-- cairo_xlib_surface_create\nprint(1)"),
            None
        );
        assert_eq!(
            lua_xlib_compat("require 'cairo'\ncairo_create(conky_surface())"),
            None
        );
    }

    #[test]
    fn shell_lines_split_into_commands() {
        assert_eq!(
            simple_commands(r#"if [[ -n "$P" ]] && kill -0 "$P" 2>/dev/null; then"#),
            vec![r#"if [[ -n "$P" ]]"#, r#"kill -0 "$P" 2>/dev/null"#, "then"]
        );
        assert_eq!(
            simple_commands(r#"X="$(cat "$F" | tr a b)""#),
            vec!["cat \"$F\"", "tr a b", "X=\"$(…)\""]
        );
        assert_eq!(simple_commands("echo $(( (a - b) / 2 ))"), vec!["echo 0"]);
        assert_eq!(
            simple_commands("coretemp|k10temp|zenpower)"),
            Vec::<String>::new()
        );
        assert_eq!(
            simple_commands("*clear*|*sunny*) echo \"a|b\" ;;"),
            vec!["echo \"a|b\""]
        );
        assert_eq!(
            simple_commands("names=( a b ) ; ls"),
            vec!["names=( a b )", "ls"]
        );
        assert_eq!(
            simple_commands("cmd >/dev/null 2>&1 &"),
            vec!["cmd >/dev/null 2>&1"]
        );
    }

    #[test]
    fn lua_comments_are_cut_but_strings_kept() {
        let s = strip_lua_comments("a = '--x' -- y\n--[[ z\n]] b = [[--w]]\n");
        assert!(
            s.contains("'--x'") && !s.contains('y') && !s.contains('z') && s.contains("[[--w]]"),
            "{s}"
        );
        assert_eq!(s.lines().count(), 3);
    }

    #[test]
    fn directives_with_interval_and_nesting() {
        let d =
            directives("${execi 10 echo ${time}} ${exec  ls -l } ${curl http://a/b 5} ${time %H}");
        assert_eq!(
            d,
            vec![
                (RiskKind::Command, "echo ${time}".to_string()),
                (RiskKind::Command, "ls -l".to_string()),
                (RiskKind::Network, "http://a/b".to_string()),
            ]
        );
    }

    /// A directive in a Lua script broken by concatenation with the home directory
    /// (the skyrim widget): the path is from `~`, not from the root; an unknown variable is
    /// "…", and the file check does not touch such a path.
    #[test]
    fn lua_directive_split_by_concatenation() {
        let lua = "local HOME = os.getenv('HOME')\n\
                   local a = { expr = '${execi 2 bash ' .. HOME .. '/.config/conky/w/scripts/gpu.sh}' }\n\
                   local b = \"${execi 5 bash \" .. os.getenv( \"HOME\" ) .. \"/w/t.sh}\"\n\
                   local c = '${execi 9 sh ' .. DIR .. '/x.sh}'\n\
                   local d = '${execi 3 date +%H}'\n";
        let d: Vec<String> = scan_lua(lua).into_iter().map(|(_, w)| w).collect();
        assert_eq!(
            d,
            [
                "bash ~/.config/conky/w/scripts/gpu.sh",
                "bash ~/w/t.sh",
                "sh …/x.sh",
                "date +%H",
            ]
        );
        assert!(is_getenv_home(" os.getenv ( 'HOME' ) "));
        assert!(!is_getenv_home("os.getenv('USER')"));
    }

    #[test]
    fn lua_calls_with_expression() {
        let d =
            scan_lua("os.execute('a b')\nlocal h = io.popen(\"x \" .. y)\nmyos.execute('no')\n");
        assert_eq!(d[0], (RiskKind::Command, "a b".to_string()));
        // A string with an unknown part — as text, the unknown part is "…".
        assert_eq!(d[1], (RiskKind::Command, "x …".to_string()));
        assert_eq!(d.len(), 2);
        // No strings at all — as a call with an expression.
        let d = scan_lua("io.popen(make_cmd(a), 'r')\n");
        assert_eq!(
            d,
            vec![(RiskKind::Command, "io.popen(make_cmd(a), 'r')".to_string())]
        );
    }

    #[test]
    fn lua_command_assembled_from_variables() {
        let lua = "local CONF = './cava.conf'\n\
                   local cmd = 'cava -p ' .. CONF ..\n    ' 2>/dev/null'\n\
                   p = io.popen(cmd, 'r')\n\
                   local n = string.format(\"notify-send %s '%d%%'\", title, v)\n\
                   os.execute(n)\n\
                   local s = 'ls'\n\
                   s = s .. ' -l ' .. dir\n\
                   os.execute(s)\n";
        let d: Vec<String> = scan_lua(lua).into_iter().map(|(_, w)| w).collect();
        assert_eq!(
            d,
            vec![
                "notify-send … '…%'",
                "ls -l …",
                "cava -p ./cava.conf 2>/dev/null"
            ],
            "{d:?}"
        );
        assert_eq!(command_programs("… -x | grep y"), vec!["grep".to_string()]);
        // Arguments of sed/jq in quotes are data, not programs ("ShelyakDark_Modified").
        assert_eq!(
            command_programs(r#"whoami | sed "s|\<.|\U&|g""#),
            ["whoami", "sed"]
        );
        assert_eq!(
            command_programs(
                r#"cat ~/.cache/weather.json | jq -r '.weather[0].description' | sed "s|\<.|\U&|g""#
            ),
            ["cat", "jq", "sed"]
        );
        assert_eq!(
            command_programs(r#"echo "$(playerctl metadata title) | x" && curl -s 'a;b'"#),
            ["playerctl", "curl"]
        );
        assert_eq!(
            command_programs("awk '{print $1}' f | sort -r"),
            ["awk", "sort"]
        );
        // A quoted separator alone is not a program ("Ridge V2": `tr '|' ' '`).
        assert_eq!(
            command_programs("x | tr '|' ' ' | cut -d '|' -f1 | \"|\""),
            ["x", "tr", "cut"]
        );
        // Lines of the "Ridge V2" widget: awk programs, playerctl formats, a size.
        let conf = r#"${execpi 200 ~/.config/conky/RidgeV2/scripts/gmail.sh | awk 'NR <= 10 {print} END {for(i=NR; i<10; i++) print ""}'}
${goto 555}${voffset 5}${color1}${execbar 5,200 '~/.config/conky/RidgeV2/scripts/spot2.sh perc}
${texeci 1 playerctl --player=spotify position --format "{{ duration(position) }}"} ${texeci 1 playerctl --player=spotify metadata --format "/ {{ duration(mpris:length) }}"}
It's ${execi 500 cat ~/.cache/weather.json | jq '.main.temp' | awk '{print int($1+0.5)}'}°C"#;
        let mut programs: Vec<String> = Vec::new();
        for (kind, what) in directives(conf) {
            if kind == RiskKind::Command {
                for p in command_programs(&what) {
                    if !programs.contains(&p) {
                        programs.push(p);
                    }
                }
            }
        }
        assert_eq!(programs, ["awk", "playerctl", "cat", "jq"], "{programs:?}");
    }
}

#[cfg(test)]
mod sed_expression_tests {

    /// «The Raven» (nixsalad): the sed expression of the BTC line is not a
    /// program — it used to come out as «.+».
    #[test]
    fn a_sed_expression_in_quotes_is_not_a_program() {
        let line = r#"echo "1 BTC = $(curl -s https://api.coinbase.com/v2/prices/btc-usd/spot | jq -r ".data.amount" | sed -E 's/(.+)/$\1/')""#;
        assert_eq!(super::command_programs(line), ["curl", "jq", "sed"]);
    }
}
