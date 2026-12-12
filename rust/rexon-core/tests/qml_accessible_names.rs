//! Guard: every button of the QML pages has a name a screen reader can say.
//!
//! WHY. A Qt Quick button tells AT-SPI its `text` (or `action.text`). A button
//! that draws its label itself — a `contentItem` with texts, a colour square, an
//! icon — has no `text`, and Orca says only "button". That is what a blind
//! person heard on the first window of Rexon: the mode cards of the first-run
//! wizard drew their titles in a `contentItem`, and the focus starts on them.
//!
//! WHAT IS CHECKED: every object of a button type in `rust/rexon-gui/qml`
//! (Qt Quick Controls buttons, check boxes, delegates, menu items, sliders and
//! spin boxes — their label is a separate text, Orca says "slider" — and our
//! components whose root or inline `component X: Type` is one of them) must
//! bind at its own level one of `text`, `action` or `Accessible.name`.
//!
//! NOT CHECKED: the templates themselves — the root of a component file and an
//! inline `component` declaration: their instances are checked instead.
//!
//! EXCEPTION: a name given from code (`button.text = …` when a dialog opens,
//! items made by `createObject` with `text` in the properties) is marked by
//! `// a11y-name: <reason>` on the line of the type or the line above it.
//! The reason is required — "the name comes from somewhere" must be checkable.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const MARKER: &str = "a11y-name:";

/// Types that AT-SPI shows as a button, a check box, a list/menu entry, or a
/// control whose label is a text next to it (a slider, a spin box).
const BUTTON_TYPES: &[&str] = &[
    "AbstractButton",
    "Button",
    "CheckBox",
    "CheckDelegate",
    "DelayButton",
    "Dial",
    "ItemDelegate",
    "MenuItem",
    "RadioButton",
    "RadioDelegate",
    "RangeSlider",
    "RoundButton",
    "Slider",
    "SpinBox",
    "Switch",
    "SwitchDelegate",
    "TabButton",
    "ToolButton",
];

/// Properties that give the button its spoken name.
const NAME_PROPERTIES: &[&str] = &["text", "action", "Accessible.name"];

fn qml_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rexon-gui/qml")
}

fn qml_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            qml_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "qml") {
            out.push(path);
        }
    }
}

/// The source with comments and string contents replaced by spaces (line
/// breaks kept), so braces and words inside them do not count. Comments
/// carrying the marker are kept, so it can be found by line.
fn blank_out(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                out.push(' ');
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                out.push(if chars[i] == '\n' { '\n' } else { ' ' });
                i += 1;
            }
            out.push_str("  ");
            i += 2;
        } else if c == '"' || c == '\'' || c == '`' {
            out.push(c);
            i += 1;
            while i < chars.len() && chars[i] != c {
                if chars[i] == '\\' {
                    out.push(' ');
                    i += 1;
                }
                if i < chars.len() {
                    out.push(if chars[i] == '\n' { '\n' } else { ' ' });
                    i += 1;
                }
            }
            if i < chars.len() {
                out.push(c);
                i += 1;
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// An object start `Type {` (optionally `Module.Type {`) at byte `pos`:
/// returns the type name and the byte index after `{`.
fn object_at(s: &str, pos: usize) -> Option<(&str, usize)> {
    let bytes = s.as_bytes();
    if !bytes[pos].is_ascii_uppercase() {
        return None;
    }
    if pos > 0 {
        let prev = bytes[pos - 1] as char;
        if is_ident(prev) || prev == '.' {
            return None;
        }
    }
    let mut end = pos;
    while end < bytes.len() && is_ident(bytes[end] as char) {
        end += 1;
    }
    let name = &s[pos..end];
    let mut j = end;
    // `Module.Type`: the last part is the type.
    if j < bytes.len()
        && bytes[j] == b'.'
        && j + 1 < bytes.len()
        && bytes[j + 1].is_ascii_uppercase()
    {
        return object_at(s, j + 1);
    }
    while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
        j += 1;
    }
    (j < bytes.len() && bytes[j] == b'{').then_some((name, j + 1))
}

/// The text of the block opened just before `start`, only at its own level
/// (nested objects cut out), and the index after its closing `}`.
fn own_level(s: &str, start: usize) -> (String, usize) {
    let mut depth = 1;
    let mut top = String::new();
    let mut i = start;
    for c in s[start..].chars() {
        i += c.len_utf8();
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ if depth == 1 => top.push(c),
            _ => {}
        }
    }
    (top, i)
}

fn binds_name(top: &str) -> bool {
    top.split(['\n', ';']).any(|stmt| {
        let stmt = stmt.trim();
        NAME_PROPERTIES.iter().any(|p| {
            stmt.strip_prefix(p)
                .is_some_and(|rest| rest.trim_start().starts_with(':'))
        })
    })
}

fn line_of(s: &str, pos: usize) -> usize {
    s[..pos].matches('\n').count() + 1
}

/// The root type of a file and its inline `component Name: Type` declarations.
fn declarations(clean: &str) -> (Option<String>, Vec<(String, String, usize)>) {
    let mut root = None;
    let mut inline = Vec::new();
    for (idx, line) in clean.lines().enumerate() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("component ") {
            if let Some((name, ty)) = rest.split_once(':') {
                let ty = ty.trim().trim_end_matches('{').trim();
                let ty = ty.rsplit('.').next().unwrap_or(ty);
                inline.push((name.trim().to_string(), ty.to_string(), idx + 1));
            }
        } else if root.is_none()
            && t.starts_with(|c: char| c.is_ascii_uppercase())
            && t.contains('{')
        {
            let name: String = t.chars().take_while(|&c| is_ident(c) || c == '.').collect();
            root = Some(name.rsplit('.').next().unwrap_or(&name).to_string());
        }
    }
    (root, inline)
}

#[test]
fn every_qml_button_has_a_spoken_name() {
    let mut files = Vec::new();
    qml_files(&qml_dir(), &mut files);
    files.sort();
    assert!(
        !files.is_empty(),
        "no QML files under {}",
        qml_dir().display()
    );

    let sources: Vec<(PathBuf, String, String)> = files
        .into_iter()
        .map(|p| {
            let raw = fs::read_to_string(&p).unwrap();
            let clean = blank_out(&raw);
            (p, raw, clean)
        })
        .collect();

    // Button types: the Qt ones and, to a fixed point, our components built on them.
    let mut types: BTreeSet<String> = BUTTON_TYPES.iter().map(|s| s.to_string()).collect();
    let decls: Vec<_> = sources
        .iter()
        .map(|(p, _, clean)| {
            let stem = p.file_stem().unwrap().to_string_lossy().into_owned();
            (stem, declarations(clean))
        })
        .collect();
    loop {
        let before = types.len();
        for (stem, (root, inline)) in &decls {
            if root.as_ref().is_some_and(|r| types.contains(r)) {
                types.insert(stem.clone());
            }
            for (name, ty, _) in inline {
                if types.contains(ty) {
                    types.insert(name.clone());
                }
            }
        }
        if types.len() == before {
            break;
        }
    }

    let mut missing = Vec::new();
    let mut bare_markers = Vec::new();
    for ((path, raw, clean), (_, (_, inline))) in sources.iter().zip(&decls) {
        let rel = path
            .strip_prefix(qml_dir())
            .unwrap_or(path)
            .display()
            .to_string();
        let raw_lines: Vec<&str> = raw.lines().collect();
        let template_lines: BTreeSet<usize> = inline.iter().map(|(_, _, l)| *l).collect();
        let mut first_object = true;
        for (pos, _) in clean.char_indices() {
            let Some((ty, body)) = object_at(clean, pos) else {
                continue;
            };
            let line = line_of(clean, pos);
            let is_root = std::mem::take(&mut first_object);
            if !types.contains(ty) || is_root || template_lines.contains(&line) {
                continue;
            }
            let (top, _) = own_level(clean, body);
            if binds_name(&top) {
                continue;
            }
            let marked = [line, line.saturating_sub(1)]
                .iter()
                .filter(|&&l| l >= 1)
                .filter_map(|&l| raw_lines.get(l - 1))
                .find_map(|l| l.split_once(MARKER).map(|(_, why)| why.trim().to_string()));
            match marked {
                Some(why) if !why.is_empty() => {}
                Some(_) => bare_markers.push(format!("{rel}:{line}: {ty}")),
                None => missing.push(format!("{rel}:{line}: {ty}")),
            }
        }
    }

    assert!(
        bare_markers.is_empty(),
        "`// {MARKER}` without a reason:\n  {}",
        bare_markers.join("\n  ")
    );
    assert!(
        missing.is_empty(),
        "QML buttons without a name for a screen reader (Orca says only \"button\").\n\
         Bind `text`, `action` or `Accessible.name` (a translated string from the\n\
         core or qsTranslate), or, if the name is set from code, mark the line with\n\
         `// {MARKER} <where it comes from>`:\n  {}",
        missing.join("\n  ")
    );
}

#[test]
fn guard_sees_a_nameless_card_and_accepts_a_named_one() {
    let nameless = "Item {\n    Button {\n        contentItem: Text { text: \"x\" }\n    }\n}\n";
    let clean = blank_out(nameless);
    let pos = clean.find("Button").unwrap();
    let (_, body) = object_at(&clean, pos).unwrap();
    let (top, _) = own_level(&clean, body);
    assert!(
        !binds_name(&top),
        "a text of a nested object is not the button's name"
    );

    let named = "Button {\n    Accessible.name: card.title\n    contentItem: Text {}\n}";
    let clean = blank_out(named);
    let (_, body) = object_at(&clean, 0).unwrap();
    assert!(binds_name(&own_level(&clean, body).0));

    let in_string = "Button { onClicked: log(\"text: {\") }";
    let clean = blank_out(in_string);
    let (_, body) = object_at(&clean, 0).unwrap();
    assert!(
        !binds_name(&own_level(&clean, body).0),
        "words in a string do not count"
    );
}
