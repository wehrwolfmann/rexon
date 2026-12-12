// The "Application menu" section of "Appearance": only the menu button of the
// panel, on every desktop that has one (Plasma, MATE, Xfce, Cinnamon, Budgie,
// LXQt; on GNOME — a menu extension or the stock Activities overview). Cards
// with a schematic preview, the "In use" mark, "Apply" and "Restore previous
// menu"; the rest of the panel is not touched.
//
// The section is self-contained — its own actions object, its own
// confirmation window; from outside it needs only `pal` and `sty`. The title,
// the buttons and the result stay pinned at the top, only the cards scroll.
//
// Markup only: snapshot, texts, applying and restoring — `AppMenuActions`
// (rust/rexon-gui/src/app_menu_actions.rs → rexon_core::app_menu).

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.rexon.gui 1.0

Rectangle {
    id: section

    property var pal: ({})
    property var sty: ({})

    property var st: ({})

    RexonBidi { id: bidi }

    /// The card selected (the menu in use by default).
    property string selected: ""
    /// The last result.
    property string resultText: ""
    property bool resultOk: true
    /// Applying or restoring in the background: the buttons are locked.
    property bool busy: false

    readonly property var options: section.st.options || []
    readonly property var chosen: section.options.find(o => o.id === section.selected) || null

    function reload() {
        section.st = JSON.parse(actions.state());
        const list = section.st.options || [];
        if (!list.some(o => o.id === section.selected)) {
            const current = list.find(o => o.current);
            section.selected = current ? current.id : (list.length ? list[0].id : "");
        }
    }

    /// Ask for confirmation: `id` is the menu, empty means restoring the previous one.
    function ask(id) {
        const texts = JSON.parse(actions.confirm(id));
        confirmDialog.menuId = id;
        confirmDialog.heading = texts.title;
        confirmDialog.question = texts.question;
        confirmDialog.open();
    }

    AppMenuActions {
        id: actions
        objectName: "appMenuActions"
        onApplied: function(result) {
            section.busy = false;
            let r = {};
            try {
                r = JSON.parse(result);
            } catch (e) {
                r = { ok: false, text: result };
            }
            section.resultOk = r.ok === true;
            section.resultText = r.text || "";
            section.reload();
        }
    }

    Component.onCompleted: section.reload()

    /// The screen shows the section (the tab decides).
    property bool shown: true
    visible: section.shown
    onShownChanged: if (section.shown) section.reload()
    color: section.sty.group.background
    border.color: section.sty.group.border
    border.width: 1
    radius: section.sty.group.radius

    // ── A schematic preview: shapes only, no pictures of other projects ──

    component MenuPreview: Item {
        id: pv

        // Physical zone: a picture of a screen with a panel and a menu, placed
        // with manual `x`; mirroring would scatter its shapes. The picture is the
        // same in any language.
        LayoutMirroring.enabled: false
        LayoutMirroring.childrenInherit: true

        property string kind: "start"
        property var pal: ({})

        readonly property bool topPanel: pv.kind === "menubar"
        readonly property color line: pv.pal.text_secondary
        readonly property color popup: pv.pal.bg_card

        implicitWidth: 168
        implicitHeight: 104

        // The screen.
        Rectangle {
            anchors.fill: parent
            radius: 4
            color: pv.pal.bg_primary
            border.color: pv.pal.border
            border.width: 1
        }

        // Full screen: a dimmed desktop with a grid of program icons and a search field.
        Rectangle {
            visible: pv.kind === "fullscreen"
            anchors.fill: parent
            anchors.margins: 1
            radius: 4
            color: pv.pal.modal_dim

            Rectangle {
                x: parent.width * 0.3
                y: 8
                width: parent.width * 0.4
                height: 6
                radius: 3
                color: pv.line
                opacity: 0.7
            }

            Grid {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 22
                columns: 6
                spacing: 8
                Repeater {
                    model: 18
                    delegate: Rectangle {
                        width: 12
                        height: 12
                        radius: 3
                        color: pv.pal.accent
                        opacity: 0.75
                    }
                }
            }
        }

        // The panel with the menu button.
        Rectangle {
            id: bar
            x: 1
            width: parent.width - 2
            height: 12
            y: pv.topPanel ? 1 : parent.height - height - 1
            color: pv.pal.bg_secondary
            border.color: pv.pal.border
            border.width: 1

            Rectangle {
                visible: !pv.topPanel
                x: 3
                anchors.verticalCenter: parent.verticalCenter
                width: 8
                height: 8
                radius: 2
                color: pv.pal.accent
            }

            // The menu bar: three words on the panel.
            Row {
                visible: pv.topPanel
                x: 4
                anchors.verticalCenter: parent.verticalCenter
                spacing: 6
                Repeater {
                    model: [26, 18, 20]
                    delegate: Rectangle {
                        required property int modelData
                        required property int index
                        width: modelData
                        height: 4
                        radius: 2
                        color: index === 0 ? pv.pal.accent : pv.line
                    }
                }
            }
        }

        // The popup above (or under) the button.
        Rectangle {
            id: pop
            visible: pv.kind !== "fullscreen"
            x: 3
            width: pv.kind === "cascade" || pv.kind === "menubar" ? parent.width * 0.34
                 : pv.kind === "columns" ? parent.width * 0.6 : parent.width * 0.5
            height: pv.kind === "menubar" ? parent.height * 0.55 : parent.height * 0.72
            y: pv.topPanel ? bar.y + bar.height : bar.y - height
            radius: 3
            color: pv.popup
            border.color: pv.pal.border
            border.width: 1

            // Search field: start menus and grids.
            Rectangle {
                visible: pv.kind === "start" || pv.kind === "grid" || pv.kind === "columns"
                x: 4
                y: 4
                width: parent.width - 8
                height: 5
                radius: 2
                color: pv.line
                opacity: 0.5
            }

            // Lines of programs or categories.
            Column {
                visible: pv.kind !== "grid"
                x: pv.kind === "columns" ? pop.width * 0.42 : 5
                y: pv.kind === "cascade" || pv.kind === "menubar" ? 5 : 13
                spacing: 4
                Repeater {
                    model: pv.kind === "cascade" || pv.kind === "menubar" ? 7 : 6
                    delegate: Rectangle {
                        required property int index
                        width: pv.kind === "columns" ? pop.width * 0.52
                             : pv.kind === "start" ? pop.width * 0.62 : pop.width - 10
                        height: 3
                        radius: 1
                        color: index === 1 && (pv.kind === "cascade" || pv.kind === "menubar") ? pv.pal.accent : pv.line
                        opacity: 0.8
                    }
                }
            }

            // A grid of icons.
            Grid {
                visible: pv.kind === "grid"
                x: 6
                y: 14
                columns: 4
                spacing: 5
                Repeater {
                    model: 12
                    delegate: Rectangle {
                        width: 11
                        height: 11
                        radius: 3
                        color: pv.pal.accent
                        opacity: 0.75
                    }
                }
            }

            // The column of places and the session: on the right of a start
            // menu, on the left of a two-column one.
            Rectangle {
                visible: pv.kind === "columns" || pv.kind === "start"
                x: pv.kind === "columns" ? 4 : parent.width * 0.72
                y: 13
                width: parent.width * (pv.kind === "columns" ? 0.34 : 0.24)
                height: parent.height - 17
                radius: 2
                color: pv.pal.bg_secondary
            }
        }

        // The submenu of a cascading menu.
        Rectangle {
            visible: pv.kind === "cascade" || pv.kind === "menubar"
            x: pop.x + pop.width - 2
            y: pop.y + 9
            width: parent.width * 0.3
            height: pop.height * 0.6
            radius: 3
            color: pv.popup
            border.color: pv.pal.border
            border.width: 1

            Column {
                x: 5
                y: 4
                spacing: 4
                Repeater {
                    model: 4
                    delegate: Rectangle {
                        width: 30
                        height: 3
                        radius: 1
                        color: pv.line
                        opacity: 0.8
                    }
                }
            }
        }
    }

    // ── Pinned: title, buttons, result ────────────────────────────────────

    ColumnLayout {
        id: head
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: section.sty.group.marginH + section.border.width
        y: section.sty.group.marginV + section.border.width
        spacing: section.sty.group.spacing

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2

                RexonText {
                    Layout.fillWidth: true
                    text: qsTranslate("rexon", "Application Menu", "appearance section")
                    color: section.pal.text_primary
                    font.bold: true
                    font.pointSize: 13
                    wrapMode: Text.WordWrap
                }

                RexonText {
                    objectName: "appMenuIntro"
                    Layout.fillWidth: true
                    text: section.st.available ? (section.st.intro || "") : (section.st.reason || "")
                    color: section.pal.text_secondary
                    wrapMode: Text.WordWrap
                }

                RexonText {
                    Layout.fillWidth: true
                    visible: section.st.available === true && section.st.next_login === true
                    text: bidi.arg(qsTranslate("rexon", "%1 isn't running now: changes take effect the next time you log in to it."),
                                   section.st.desktop || "")
                    color: section.pal.state_warn
                    wrapMode: Text.WordWrap
                }
            }

            RexonButton {
                objectName: "appMenuRevert"
                Layout.alignment: Qt.AlignTop
                visible: section.st.can_revert === true
                enabled: !section.busy
                pal: section.pal
                text: qsTranslate("rexon", "Restore previous menu")
                onClicked: section.ask("")
            }

            RexonButton {
                objectName: "appMenuApply"
                Layout.alignment: Qt.AlignTop
                visible: section.st.available === true
                pal: section.pal
                highlighted: true
                enabled: !section.busy && section.chosen !== null && section.chosen.can_apply === true
                         && section.chosen.current !== true
                text: qsTranslate("rexon", "Apply")
                onClicked: section.ask(section.selected)
            }
        }

        RexonText {
            objectName: "appMenuResult"
            Layout.fillWidth: true
            visible: section.resultText !== "" || section.busy
            text: section.busy ? qsTranslate("rexon", "Changing the menu… If something has to be installed, this can take a few minutes.")
                               : section.resultText
            color: section.resultOk || section.busy ? section.pal.text_secondary : section.pal.state_warn
            wrapMode: Text.WordWrap
        }
    }

    // ── The cards: the only part that scrolls ─────────────────────────────

    ScrollView {
        id: cardsView
        ScrollBar.vertical: RexonScrollBar { pal: section.pal }
        visible: section.st.available === true
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: head.bottom
        anchors.bottom: parent.bottom
        anchors.topMargin: section.sty.group.spacing
        anchors.leftMargin: section.sty.group.marginH + section.border.width
        anchors.rightMargin: section.sty.group.marginH + section.border.width
        anchors.bottomMargin: section.sty.group.marginV + section.border.width
        clip: true
        contentWidth: availableWidth

        // One height per row: a card with a note does not leave its
        // neighbours' frames short.
        RexonCardFlow {
            id: optionCards
            width: cardsView.availableWidth
            spacing: 12
            cards: optionRepeater
            cardWidth: 260

            Repeater {
                id: optionRepeater
                model: section.options

                delegate: Rectangle {
                    id: card
                    required property var modelData
                    required property int index
                    readonly property bool picked: card.modelData.id === section.selected
                    readonly property real naturalHeight: cardColumn.implicitHeight + 20

                    objectName: "appMenuOption_" + card.modelData.id
                    width: optionCards.cardWidth
                    height: Math.max(card.naturalHeight, optionCards.rowHeight(card.index))
                    onNaturalHeightChanged: optionCards.remeasure()
                    Component.onCompleted: optionCards.remeasure()
                    radius: 8
                    opacity: card.modelData.can_apply ? 1.0 : 0.6
                    color: cardMouse.containsMouse ? section.pal.bg_card_hover : section.pal.bg_card
                    border.width: card.picked || card.keyFocus.shown ? 2 : 1
                    border.color: card.picked || card.keyFocus.shown ? section.pal.accent : section.pal.border
                    activeFocusOnTab: true
                    readonly property RexonKeyFocus keyFocus: RexonKeyFocus { target: card }

                    Accessible.role: Accessible.RadioButton
                    Accessible.name: card.modelData.title
                    Accessible.checked: card.picked

                    Keys.onReturnPressed: section.selected = card.modelData.id
                    Keys.onSpacePressed: section.selected = card.modelData.id

                    MouseArea {
                        id: cardMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            section.selected = card.modelData.id;
                            card.keyFocus.fromPointer();
                        }
                        onDoubleClicked: {
                            if (card.modelData.can_apply && !card.modelData.current && !section.busy)
                                section.ask(card.modelData.id);
                        }
                    }

                    ColumnLayout {
                        id: cardColumn
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.margins: 10
                        y: 10
                        spacing: 6

                        MenuPreview {
                            Layout.alignment: Qt.AlignHCenter
                            kind: card.modelData.preview
                            pal: section.pal
                        }

                        RexonText {
                            Layout.fillWidth: true
                            text: (card.picked ? "◉ " : "○ ") + card.modelData.title
                            color: section.pal.text_primary
                            font.bold: true
                            wrapMode: Text.WordWrap
                        }

                        // The menu on the panel now — the same mark as the current
                        // desktop in "Desktops".
                        RexonText {
                            objectName: "appMenuInUse_" + card.modelData.id
                            Layout.fillWidth: true
                            visible: card.modelData.current === true
                            text: "✓ " + qsTranslate("rexon", "In use")
                            color: section.pal.accent
                            font.weight: Font.DemiBold
                        }

                        RexonText {
                            Layout.fillWidth: true
                            text: card.modelData.description
                            color: section.pal.text_secondary
                            wrapMode: Text.WordWrap
                        }

                        RexonText {
                            Layout.fillWidth: true
                            visible: (card.modelData.note || "") !== ""
                            text: card.modelData.note || ""
                            color: card.modelData.can_apply ? section.pal.text_secondary : section.pal.state_warn
                            font.italic: true
                            wrapMode: Text.WordWrap
                        }
                    }
                }
            }
        }
    }

    // ── Confirmation ──────────────────────────────────────────────────────
    //
    // Inside the window; focus on opening is on "No": an accidental Enter will
    // not replace the menu.

    Popup {
        id: confirmDialog

        property string menuId: ""
        property string heading: ""
        property string question: ""

        parent: Overlay.overlay
        anchors.centerIn: parent
        modal: true
        focus: true
        closePolicy: Popup.CloseOnEscape
        width: Math.min((parent ? parent.width : 560) - 40, 560)
        padding: 16

        background: Rectangle {
            color: section.pal.bg_secondary
            border.color: section.pal.border
            border.width: 1
            radius: 8
        }

        Overlay.modal: Rectangle {
            color: section.pal.modal_dim
        }

        contentItem: ColumnLayout {
            spacing: 10

            RexonText {
                Layout.fillWidth: true
                text: confirmDialog.heading
                color: section.pal.text_primary
                font.bold: true
                font.pointSize: 14
                wrapMode: Text.WordWrap
            }

            RexonText {
                Layout.fillWidth: true
                text: confirmDialog.question
                color: section.pal.text_primary
                wrapMode: Text.WordWrap
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 8

                Item { Layout.fillWidth: true }

                RexonButton {
                    objectName: "appMenuConfirmYes"
                    pal: section.pal
                    highlighted: true
                    text: qsTranslate("rexon", "Yes")
                    onClicked: {
                        const id = confirmDialog.menuId;
                        confirmDialog.close();
                        section.busy = true;
                        section.resultText = "";
                        if (id === "")
                            actions.revertAsync();
                        else
                            actions.applyAsync(id);
                    }
                }

                RexonButton {
                    id: confirmNo
                    objectName: "appMenuConfirmNo"
                    pal: section.pal
                    text: qsTranslate("rexon", "No")
                    onClicked: confirmDialog.close()
                }
            }
        }

        onOpened: confirmNo.forceActiveFocus()
    }
}
