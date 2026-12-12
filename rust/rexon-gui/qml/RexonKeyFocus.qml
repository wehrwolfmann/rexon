// The keyboard focus frame — ONE rule for all of our QML.
//
// A focus frame is drawn only while the keyboard (Tab, the arrows Steam
// Input maps the D-pad to) drives the window. After a mouse click the
// clicked element keeps the focus — Space and Enter still act on it — but
// shows no frame: drawn on `activeFocus`, the frame appeared under the
// pointer after every click and hung there until the focus went elsewhere
// (found by the accessibility robot, 30.11.2026: about forty places).
//
// Controls (Button, TabButton, CheckBox, MenuItem…) already know this:
// their `visualFocus` is set only when the focus came from Tab, Shift+Tab or
// a shortcut. A frame of a control is drawn on `visualFocus`, never on
// `activeFocus`. A keyboard handler that moves the focus itself passes the
// reason: `next.forceActiveFocus(Qt.TabFocusReason)` (`BacktabFocusReason`
// backwards), otherwise the control it lands on shows no frame.
//
// A plain Item (a tile drawn with a Rectangle, a slot, a gadget on a map)
// has no `focusReason` and no `visualFocus`. For it this object keeps the one
// thing Qt does not say: whether the CURRENT focus was given by a pointer.
//
//     Rectangle {
//         id: tile
//         activeFocusOnTab: true
//         readonly property RexonKeyFocus keyFocus: RexonKeyFocus { target: tile }
//         border.width: tile.keyFocus.shown ? 2 : 1
//         MouseArea { onClicked: tile.keyFocus.fromPointer() }
//     }
//
// The click handler calls `fromPointer()` instead of `forceActiveFocus()`.
// Any other way in — Tab, a keyboard handler, focus handed back after a list
// was rebuilt — shows the frame. The pointer mark is dropped as soon as the
// item loses the focus, so the next Tab onto it shows the frame again.
//
// Text fields are the exception: a field being typed into shows its frame
// after a click too (`RexonTextField`), like an input field on a web page.
//
// The guard is `rust/rexon-core/tests/focus_frame_parity.rs`: a frame on
// `activeFocus` in our QML turns it red.

import QtQuick

QtObject {
    id: keyFocus

    /// The item whose focus frame this decides.
    required property Item target

    /// The current focus of `target` was given by a pointer (a click, a tap,
    /// the start of a drag).
    property bool byPointer: false

    /// Draw the focus frame of `target` now.
    readonly property bool shown: keyFocus.target !== null && keyFocus.target.activeFocus
                                  && !keyFocus.byPointer

    /// Focus `target` from a pointer: focused, but without a frame.
    function fromPointer() {
        keyFocus.byPointer = true;
        keyFocus.target.forceActiveFocus(Qt.MouseFocusReason);
    }

    /// The keyboard acted on the item focused by a click (the arrows moved
    /// it): from now on the keyboard drives it, show the frame.
    function fromKeyboard() {
        keyFocus.byPointer = false;
    }

    readonly property Connections watcher: Connections {
        target: keyFocus.target

        function onActiveFocusChanged() {
            if (!keyFocus.target.activeFocus)
                keyFocus.byPointer = false;
        }
    }
}
