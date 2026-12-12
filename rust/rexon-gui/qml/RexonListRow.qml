// A row of a list in a form: a label, then what belongs to it — a status
// ("✅ installed"), a hint, a row action ("Restore").
//
// WHY. Owner's live check, 08.12.2026, window maximized at 1920×1080: list
// rows of the "Settings" tab stretched over the whole window — the label at
// the start, its status or button pressed to the far edge, ~1300 px of
// emptiness between them, and the eye lost which belongs to which. The
// explanations above them already stop at the reading width (`RexonText`,
// 800 px); the rows now live in the same column, so a section reads as one
// block at the start of the window.
//
// How it lays out:
//   * the first item is the label; it takes its own width, never more, and
//     can shrink (a narrow window elides or wraps it, the status stays on
//     screen). Give it `Layout.fillWidth: true` and `elide` or `wrapMode`;
//   * the items after it follow the label. Rows of one list align: the
//     label slot of each is as wide as the widest label among them
//     (`labelColumn`; the group is `alignIn`, the parent column by
//     default), so statuses and buttons stand in one column right after
//     the labels, not at the window edge;
//   * the row is as wide as its content, at most the reading width (the
//     same 800 px as `RexonText`), and sits at the start of the line —
//     mirrored for a right-to-left language by the layouts themselves.
//
// It is a `Rectangle` so that a row with a background or a focus strip
// (the file manager radio rows, the ambient sound rows) keeps it within the
// row: set `color`, `radius` and `paddingH`/`paddingV`.
//
// The robot checks it: `do = "position"` with `max_gap`
// (tools/robot-scenarios/brighella/settings-rows-left.toml).

import QtQuick
import QtQuick.Layouts

Rectangle {
    id: row

    default property alias content: line.data
    property alias spacing: line.spacing
    property real paddingH: 0
    property real paddingV: 0
    // The label: the first item of the row unless a caller names another.
    property Item label: line.children.length > 0 ? line.children[0] : null

    // The rows that align with this one: the list rows among the children
    // of `alignIn` and among their children (a delegate that wraps its row
    // in a column of its own still aligns with the other delegates).
    // `null` — the row aligns with nothing (an inline confirmation).
    property Item alignIn: parent

    // Marks the type for the other rows of the group.
    readonly property bool rexonListRow: true
    readonly property real labelNeed: label && label.visible ? label.implicitWidth : 0
    // The widest label among the visible rows of the group.
    readonly property real labelColumn: {
        let widest = labelNeed;
        if (!alignIn)
            return widest;
        const take = other => {
            if (other !== row && other.rexonListRow === true && other.visible
                    && other.alignIn === row.alignIn)
                widest = Math.max(widest, other.labelNeed);
        };
        const top = alignIn.children;
        for (let i = 0; i < top.length; ++i) {
            take(top[i]);
            if (top[i].rexonListRow !== true && top[i].visible) {
                const inner = top[i].children;
                for (let j = 0; j < inner.length; ++j)
                    take(inner[j]);
            }
        }
        return widest;
    }
    // What follows the label: its items and the spacing before each.
    readonly property real trailNeed: {
        let need = 0;
        const items = line.children;
        for (let i = 0; i < items.length; ++i) {
            if (items[i] !== label && items[i].visible)
                need += items[i].implicitWidth + line.spacing;
        }
        return need;
    }
    // The label slot never takes the room of what follows it: a long label
    // elsewhere in the group, or a narrow window, does not push the status
    // or the button out of the row. Measured on the parent column, not on
    // the row itself (whose width follows from this slot).
    readonly property real labelSlot: Math.max(labelNeed,
        Math.min(labelColumn,
                 Math.min(readingWidth, parent ? parent.width : readingWidth)
                 - 2 * paddingH - trailNeed))
    // The reading width — the same 800 px as `RexonText` and `RexonCheckBox`.
    readonly property real readingWidth: 800

    color: "transparent"
    implicitWidth: line.implicitWidth + 2 * paddingH
    implicitHeight: line.implicitHeight + 2 * paddingV
    Layout.fillWidth: true
    // As wide as the content, within the reading width; narrower when the
    // window is (`fillWidth` lets the column shrink it).
    Layout.maximumWidth: Math.min(readingWidth, implicitWidth)

    // The pointer over the whole row, its padding included (a row that
    // highlights on hover), and a click anywhere on it when `tappable`
    // (a row that opens its details); buttons inside keep their own clicks.
    readonly property alias hovered: rowHover.hovered
    property bool tappable: false
    signal tapped()

    HoverHandler {
        id: rowHover
    }
    TapHandler {
        enabled: row.tappable
        onTapped: row.tapped()
    }

    RowLayout {
        id: line
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.leftMargin: row.paddingH
        anchors.rightMargin: row.paddingH
        y: row.paddingV
        height: implicitHeight
        spacing: 12
    }

    // The label never stretches past its text (its accessible extent is the
    // text: the robot measures the gap from it); the rest of its slot is a
    // margin after it, so the next items of every row start in one column.
    // Margins are mirrored by the layout for a right-to-left language.
    Binding {
        target: row.label ? row.label.Layout : null
        property: "maximumWidth"
        value: row.labelNeed
    }
    Binding {
        target: row.label ? row.label.Layout : null
        property: "rightMargin"
        value: Math.max(0, row.labelSlot - row.labelNeed)
    }
}
