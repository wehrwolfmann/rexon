//! Guard of the keyboard focus frame in our QML.
//!
//! A focus frame is drawn only while the keyboard drives the window: a control
//! draws it on `visualFocus`, a plain Item through `RexonKeyFocus` (the rule
//! and the reasons are in the header of `rust/rexon-gui/qml/RexonKeyFocus.qml`).
//! Drawn on `activeFocus`, the frame appeared under the pointer after every
//! click and stayed there (the accessibility robot, 30.11.2026).
//!
//! The check reads every `.qml` of `rust/rexon-gui/qml` and the QML inside
//! `rust/rexon-gui/src/*.rs`: a line that reads `activeFocus` is allowed only
//! in an `onActiveFocusChanged` handler (it acts, it does not draw) or when it
//! is listed in `NOT_A_FRAME` with the reason. A new frame on `activeFocus`
//! turns it red, and so does an entry of the list that no longer exists.

use std::fs;
use std::path::{Path, PathBuf};

/// Places that read `activeFocus` and draw no keyboard frame: (file, the
/// trimmed line, why).
const NOT_A_FRAME: &[(&str, &str, &str)] = &[
    (
        "RexonKeyFocus.qml",
        "readonly property bool shown: keyFocus.target !== null && keyFocus.target.activeFocus",
        "the rule itself",
    ),
    (
        "RexonKeyFocus.qml",
        "if (!keyFocus.target.activeFocus)",
        "the rule itself: the pointer mark is dropped with the focus",
    ),
    (
        "RexonTextField.qml",
        "border.color: control.activeFocus ? control.colAccent : control.colBorder",
        "a text field shows where typing goes after a click too, like a web page field",
    ),
    (
        "RexonTextField.qml",
        "border.width: control.activeFocus ? 2 : 1",
        "a text field shows where typing goes after a click too, like a web page field",
    ),
    (
        "ConkyScreenMap.qml",
        "z: drag.active || gadget.activeFocus ? 2 : 1",
        "stacking: the gadget being moved lies above its neighbours, not a frame",
    ),
    (
        "SteamMediaCard.qml",
        "readonly property bool focusInside: card.activeFocus || zoom.activeFocus",
        "focus counts as hover (the Steam Deck rule): it acts, the frame is `frameShown`",
    ),
    (
        "OnboardingOverlay.qml",
        "if (secondaryButton.visible && secondaryButton.activeFocus)",
        "Enter presses the focused button",
    ),
    (
        "AppearancePage.qml",
        "readonly property bool paused: barHover.hovered || undoButton.activeFocus",
        "the undo bar does not hide while its button is focused",
    ),
    (
        "AppearancePage.qml",
        "|| closeButton.activeFocus",
        "the undo bar does not hide while its button is focused",
    ),
    (
        "WindowMenuDialogs.qml",
        "return cancelButton.activeFocus;",
        "a check of where the focus went, for the tests",
    ),
    (
        "FontManagerSection.qml",
        "onCurrentIndexChanged: if (charGrid.activeFocus && currentIndex >= 0)",
        "the character grid follows the keyboard, it does not draw",
    ),
    (
        "ExtensionsPage.qml",
        "if (first.activeFocus) {",
        "a check of where the focus is",
    ),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file to check: (name for the report, text).
fn sources() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (dir, ext) in [
        ("rust/rexon-gui/qml", ".qml"),
        ("rust/rexon-gui/src", ".rs"),
    ] {
        let path = root().join(dir);
        let mut names: Vec<_> = fs::read_dir(&path)
            .unwrap_or_else(|e| panic!("no directory {path:?}: {e}"))
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(ext))
            .collect();
        names.sort();
        for name in names {
            let text = fs::read_to_string(path.join(&name))
                .unwrap_or_else(|e| panic!("cannot read {dir}/{name}: {e}"));
            out.push((name, text));
        }
    }
    out
}

/// The line reads the `activeFocus` property (not `activeFocusOnTab`,
/// `activeFocusItem`, `forceActiveFocus`).
fn reads_active_focus(line: &str) -> bool {
    let bytes = line.as_bytes();
    let word = b"activeFocus";
    let mut from = 0;
    while let Some(pos) = line[from..].find("activeFocus") {
        let start = from + pos;
        let end = start + word.len();
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let after_ok =
            end == bytes.len() || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

#[test]
fn focus_frames_are_drawn_from_the_keyboard_only() {
    let mut bad = Vec::new();
    let mut used = vec![false; NOT_A_FRAME.len()];
    for (name, text) in sources() {
        for (n, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.starts_with("//") || line.starts_with("///") || !reads_active_focus(line) {
                continue;
            }
            if line.starts_with("onActiveFocusChanged:") {
                continue;
            }
            if let Some(i) = NOT_A_FRAME
                .iter()
                .position(|(file, l, _)| *file == name && *l == line)
            {
                used[i] = true;
                continue;
            }
            bad.push(format!("{name}:{}: {line}", n + 1));
        }
    }
    assert!(
        bad.is_empty(),
        "focus frame on `activeFocus` — draw it on `visualFocus` (a control) or \
         `RexonKeyFocus.shown` (a plain Item), see RexonKeyFocus.qml; or, if the line \
         draws no frame, list it in NOT_A_FRAME with the reason:\n{}",
        bad.join("\n")
    );
    let stale: Vec<_> = NOT_A_FRAME
        .iter()
        .zip(&used)
        .filter(|(_, u)| !**u)
        .map(|((f, l, _), _)| format!("{f}: {l}"))
        .collect();
    assert!(
        stale.is_empty(),
        "NOT_A_FRAME lists lines that are gone — remove them:\n{}",
        stale.join("\n")
    );
}

#[test]
fn the_key_focus_type_is_built_into_the_module() {
    let build = fs::read_to_string(root().join("rust/rexon-gui/build.rs")).expect("build.rs");
    assert!(
        build.contains("\"qml/RexonKeyFocus.qml\""),
        "RexonKeyFocus.qml is not listed in rust/rexon-gui/build.rs — the type will not reach the module"
    );
}

#[test]
fn the_word_check_skips_longer_names() {
    assert!(reads_active_focus("border.width: x.activeFocus ? 2 : 1"));
    assert!(reads_active_focus("visible: activeFocus"));
    assert!(!reads_active_focus("activeFocusOnTab: true"));
    assert!(!reads_active_focus("x.forceActiveFocus()"));
    assert!(!reads_active_focus(
        "for (let it = scope.Window.activeFocusItem; it;)"
    ));
}
