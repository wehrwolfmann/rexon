// Check box for Rexon QML tabs in the application's standard skin.
//
// Same reason as for RexonButton: the default QtQuick Controls style
// (Basic) does NOT follow the application palette — its colours are
// hard-coded inside the style itself, and the check box would stay light on
// a dark page. Changing the style for the whole process is not possible:
// the Wallpaper Engine tab with vendored QML lives in the same process.
//
// Colours come from outside through the `pal` property — a map from
// `ui_base::skin_colors("steam_dark")`. The control defines no colours of
// its own (rule #17: one skin for the whole product).

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

CheckBox {
    id: control

    /// Skin palette; without it the control falls back to safe steam_dark colours.
    property var pal: null

    // Frame of an empty box: the secondary text colour at 70 % — clearly a box
    // on every skin, yet quieter than the label next to it.
    readonly property color colFrame: {
        const c = Qt.color(control.pal ? control.pal.text_secondary : "#c7d5e0");
        return Qt.rgba(c.r, c.g, c.b, 0.7);
    }
    readonly property color colField: control.pal ? control.pal.surface_field : "#16202d"
    readonly property color colAccent: control.pal ? control.pal.accent : "#66c0f4"
    readonly property color colText: control.pal ? control.pal.text_primary : "#ffffff"

    // Control minimum from the canon (Big Picture / Steam Deck): tabs must be
    // operable not only with the mouse.
    implicitHeight: 40
    padding: 6

    // Form width cap, the same as for wrapped text (RexonText): a stretched
    // check box keeps its hover/click strip within 800 pixels.
    Layout.maximumWidth: Layout.fillWidth ? 800 : Number.POSITIVE_INFINITY

    // A checked box is the colour "✅" glyph itself (Wehrwolfmann's decision
    // 11.10.2026, confirmed 29.11.2026): it already is a green rounded square
    // with a check mark, so the checked state draws no fill or frame of its
    // own — no "square in a square". The EMPTY box is its pair (29.11.2026:
    // the former thin dark frame barely showed next to "✅" and read as a
    // different control): a square of the glyph's size and corner radius with
    // a clearly visible 2-pixel frame on the field colour.
    indicator: Rectangle {
        implicitWidth: 20
        implicitHeight: 20
        // The square goes at the start of the line: on the left, on the right for
        // right-to-left languages.
        x: control.mirrored ? control.width - width - control.rightPadding
                            : control.leftPadding
        y: control.topPadding + (control.availableHeight - height) / 2
        radius: 4
        opacity: control.enabled ? 1.0 : 0.4
        color: control.checked ? "transparent" : control.colField
        border.color: control.checked ? "transparent"
                      : (control.visualFocus || control.hovered
                         ? control.colAccent : control.colFrame)
        border.width: 2

        // The check mark itself: a font glyph, not an image — otherwise an
        // external file would be needed, and the page must stay self-contained.
        // A colour glyph ignores the text colour; a disabled box is dimmed by
        // the opacity of the indicator above.
        RexonText {
            anchors.centerIn: parent
            visible: control.checked
            text: "✅"
            font.pixelSize: 21
        }

        // The focus and hover frame of a checked box goes over the glyph:
        // underneath it would not be visible.
        Rectangle {
            anchors.fill: parent
            visible: control.checked && (control.visualFocus || control.hovered)
            radius: parent.radius
            color: "transparent"
            border.color: control.colAccent
            border.width: control.visualFocus ? 2 : 1
        }
    }

    // Space for the square on the side where it sits.
    contentItem: RexonText {
        leftPadding: control.mirrored ? 0 : control.indicator.width + control.spacing
        rightPadding: control.mirrored ? control.indicator.width + control.spacing : 0
        text: control.text
        color: control.colText
        font: control.font
        textFormat: Text.RichText
        wrapMode: Text.WordWrap
        verticalAlignment: Text.AlignVCenter
    }
}
