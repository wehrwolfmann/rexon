// The "Panel applets" section of "Appearance" (MATE): a curated list of
// mate-panel applets in groups. Each card has one button: "Add to panel",
// "Install and add" or "Remove from panel"; the applets already on the panel
// carry the "On the panel" mark.
//
// The section is self-contained — its own actions object, its own
// confirmation window; from outside it needs only `pal` and `sty`. The title
// and the result stay pinned at the top, only the cards scroll.
//
// Markup only: snapshot, questions and changes — `MateAppletsActions`
// (rust/rexon-gui/src/mate_applets_actions.rs → rexon_core::mate_applets).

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

    /// The last result.
    property string resultText: ""
    property bool resultOk: true
    /// An action runs in the background: the buttons are locked.
    property bool busy: false
    /// The card whose action runs.
    property string busyId: ""

    function reload() {
        section.st = JSON.parse(actions.state());
    }

    /// Run `action` on applet `id`, asking first when the core wants it.
    function request(id, action) {
        const texts = JSON.parse(actions.question(id, action));
        if (texts.title) {
            confirmDialog.appletId = id;
            confirmDialog.action = action;
            confirmDialog.heading = texts.title;
            confirmDialog.question = texts.question;
            confirmDialog.open();
        } else {
            section.run(id, action);
        }
    }

    function run(id, action) {
        section.busy = true;
        section.busyId = id;
        section.resultText = "";
        actions.actAsync(id, action);
    }

    function buttonText(action) {
        if (action === "add")
            return qsTranslate("rexon", "Add to panel");
        if (action === "install")
            return qsTranslate("rexon", "Install and add");
        if (action === "remove")
            return qsTranslate("rexon", "Remove from panel");
        return "";
    }

    MateAppletsActions {
        id: actions
        objectName: "mateAppletsActions"
        onDone: function(result) {
            section.busy = false;
            section.busyId = "";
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

    // ── Pinned: title, explanation, result ────────────────────────────────

    ColumnLayout {
        id: head
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: section.sty.group.marginH + section.border.width
        y: section.sty.group.marginV + section.border.width
        spacing: section.sty.group.spacing

        RexonText {
            Layout.fillWidth: true
            text: qsTranslate("rexon", "Panel Applets", "appearance section")
            color: section.pal.text_primary
            font.bold: true
            font.pointSize: 13
            wrapMode: Text.WordWrap
        }

        RexonText {
            objectName: "mateAppletsIntro"
            Layout.fillWidth: true
            text: section.st.available ? (section.st.intro || "") : (section.st.reason || "")
            color: section.pal.text_secondary
            wrapMode: Text.WordWrap
        }

        RexonText {
            Layout.fillWidth: true
            visible: section.st.available === true && section.st.next_login === true
            text: qsTranslate("rexon", "MATE isn't running now: changes take effect the next time you log in to it.")
            color: section.pal.state_warn
            wrapMode: Text.WordWrap
        }

        RexonText {
            objectName: "mateAppletsWayland"
            Layout.fillWidth: true
            visible: (section.st.hidden_on_wayland || 0) > 0
            text: bidi.arg(qsTranslate("rexon", "This is a Wayland session: %1 applets that work only on X11 are not shown."),
                           String(section.st.hidden_on_wayland || 0))
            color: section.pal.text_secondary
            wrapMode: Text.WordWrap
        }

        RexonText {
            objectName: "mateAppletsResult"
            Layout.fillWidth: true
            visible: section.resultText !== "" || section.busy
            text: section.busy ? qsTranslate("rexon", "Changing the panel… If something has to be installed, this can take a few minutes.")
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

        Column {
            width: cardsView.availableWidth
            spacing: 14

            Repeater {
                model: section.st.shelves || []

                delegate: Column {
                    id: shelf
                    required property var modelData
                    width: cardsView.availableWidth
                    spacing: 8

                    RexonText {
                        width: parent.width
                        text: shelf.modelData.title
                        color: section.pal.text_primary
                        font.bold: true
                        wrapMode: Text.WordWrap
                    }

                    // One height per row, the buttons pinned to the bottom:
                    // a card with a note stands level with its neighbours.
                    RexonCardFlow {
                        id: shelfCards
                        width: parent.width
                        spacing: 12
                        cards: shelfRepeater
                        cardWidth: 260

                        Repeater {
                            id: shelfRepeater
                            model: shelf.modelData.cards

                            delegate: Rectangle {
                                id: card
                                required property var modelData
                                required property int index
                                readonly property real naturalHeight: cardColumn.implicitHeight + 20

                                objectName: "mateApplet_" + card.modelData.id
                                width: shelfCards.cardWidth
                                height: Math.max(card.naturalHeight, shelfCards.rowHeight(card.index))
                                onNaturalHeightChanged: shelfCards.remeasure()
                                Component.onCompleted: shelfCards.remeasure()
                                radius: 8
                                color: section.pal.bg_card
                                border.width: card.modelData.on_panel > 0 ? 2 : 1
                                border.color: card.modelData.on_panel > 0 ? section.pal.accent : section.pal.border

                                Accessible.role: Accessible.Grouping
                                Accessible.name: card.modelData.title

                                ColumnLayout {
                                    id: cardColumn
                                    anchors.fill: parent
                                    anchors.margins: 10
                                    spacing: 6

                                    RowLayout {
                                        Layout.fillWidth: true
                                        spacing: 10

                                        Item {
                                            Layout.preferredWidth: 40
                                            Layout.preferredHeight: 40

                                            Image {
                                                id: icon
                                                anchors.fill: parent
                                                visible: card.modelData.icon !== "" && icon.status === Image.Ready
                                                source: card.modelData.icon !== "" ? "file://" + card.modelData.icon : ""
                                                sourceSize.width: 40
                                                sourceSize.height: 40
                                                fillMode: Image.PreserveAspectFit
                                                asynchronous: true
                                            }

                                            // No icon in the theme: a neutral tile.
                                            Rectangle {
                                                anchors.fill: parent
                                                visible: !icon.visible
                                                radius: 8
                                                color: section.pal.bg_secondary
                                                border.color: section.pal.border
                                                border.width: 1

                                                RexonText {
                                                    anchors.centerIn: parent
                                                    text: "🧩"
                                                    font.pointSize: 16
                                                }
                                            }
                                        }

                                        ColumnLayout {
                                            Layout.fillWidth: true
                                            spacing: 2

                                            RexonText {
                                                Layout.fillWidth: true
                                                text: card.modelData.title
                                                color: section.pal.text_primary
                                                font.bold: true
                                                wrapMode: Text.WordWrap
                                            }

                                            // On the panel now — the same mark as the
                                            // menu in use in "Application Menu".
                                            RexonText {
                                                objectName: "mateAppletOnPanel_" + card.modelData.id
                                                Layout.fillWidth: true
                                                visible: card.modelData.on_panel > 0
                                                text: "✓ " + qsTranslate("rexon", "On the panel")
                                                color: section.pal.accent
                                                font.weight: Font.DemiBold
                                            }
                                        }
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
                                        color: card.modelData.warn ? section.pal.state_warn : section.pal.text_secondary
                                        font.italic: true
                                        wrapMode: Text.WordWrap
                                    }

                                    // Takes the room a taller neighbour gives the row.
                                    Item {
                                        Layout.fillHeight: true
                                    }

                                    RexonButton {
                                        objectName: "mateAppletAction_" + card.modelData.id
                                        Layout.alignment: Qt.AlignRight
                                        visible: card.modelData.action !== ""
                                        enabled: !section.busy
                                        pal: section.pal
                                        highlighted: card.modelData.action !== "remove"
                                        text: section.busy && section.busyId === card.modelData.id
                                              ? qsTranslate("rexon", "Working…")
                                              : section.buttonText(card.modelData.action)
                                        onClicked: section.request(card.modelData.id, card.modelData.action)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // ── Confirmation ──────────────────────────────────────────────────────
    //
    // Inside the window; focus on opening is on "No": an accidental Enter will
    // not remove the applet.

    Popup {
        id: confirmDialog

        property string appletId: ""
        property string action: ""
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
                    objectName: "mateAppletsConfirmYes"
                    pal: section.pal
                    highlighted: true
                    text: qsTranslate("rexon", "Yes")
                    onClicked: {
                        confirmDialog.close();
                        section.run(confirmDialog.appletId, confirmDialog.action);
                    }
                }

                RexonButton {
                    id: confirmNo
                    objectName: "mateAppletsConfirmNo"
                    pal: section.pal
                    text: qsTranslate("rexon", "No")
                    onClicked: confirmDialog.close()
                }
            }
        }

        onOpened: confirmNo.forceActiveFocus()
    }
}
