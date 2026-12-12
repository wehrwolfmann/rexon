// The «Translation» section of «Settings»: the translation models on this
// computer — the built-in one (no «Delete») and the downloaded ones with
// their size, «Update» for an outdated one and «Delete» behind an inline
// confirmation; plus the «without asking» check box.
//
// Markup only: the rows, the words, removal and download belong to the core
// (`translator_models`) through `TranslateModelActions`
// (rust/rexon-gui/src/translate_models_actions.rs).

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.rexon.gui 1.0

ColumnLayout {
    id: section

    property var pal: ({})
    property var sty: ({})

    /// A line for the person (the page shows it as a toast).
    signal message(string text)

    readonly property var t: JSON.parse(actions.texts())
    property var st: ({ rows: [], busy: "" })
    /// The pair whose «Delete» is waiting for «Yes, delete».
    property string confirming: ""

    function reload() {
        section.st = JSON.parse(actions.models());
    }

    TranslateModelActions {
        id: actions
        objectName: "translateModelsSettings"
        onModelsChanged: text => {
            if (text)
                section.message(text);
            section.confirming = "";
            section.reload();
        }
    }

    Component.onCompleted: section.reload()
    onVisibleChanged: if (visible) section.reload()

    spacing: 8

    readonly property var builtinRows: section.st.rows.filter(r => r.builtin)
    readonly property var downloadedRows: section.st.rows.filter(r => !r.builtin)

    // The model shipped with Rexon: its own group above the downloaded ones.
    RexonText {
        Layout.fillWidth: true
        visible: section.builtinRows.length > 0
        text: section.t.builtinTitle || ""
        color: section.pal.text_primary
        font.bold: true
    }

    Repeater {
        model: section.builtinRows
        delegate: rowDelegate
    }

    RexonText {
        Layout.fillWidth: true
        Layout.topMargin: section.builtinRows.length > 0 ? 8 : 0
        text: section.t.listTitle || ""
        color: section.pal.text_primary
        font.bold: true
    }

    RexonText {
        Layout.fillWidth: true
        visible: section.downloadedRows.length === 0
        text: section.t.listEmpty || ""
        color: section.pal.text_secondary
    }

    Repeater {
        model: section.downloadedRows
        delegate: rowDelegate
    }

    Component {
        id: rowDelegate

        ColumnLayout {
            id: row
            required property var modelData
            Layout.fillWidth: true
            spacing: 4

            // «Update» / «Delete» right after the model's line, in one
            // column for all models (`RexonListRow.qml`).
            RexonListRow {
                alignIn: row.parent
                spacing: 10

                RexonText {
                    objectName: "translateModelRow"
                    Layout.fillWidth: true
                    text: row.modelData.label + " · "
                          + (section.t.size || "%1").replace("%1", row.modelData.sizeMb)
                          + (row.modelData.updatable ? " · " + (section.t.outdated || "") : "")
                    color: section.pal.text_primary
                    wrapMode: Text.WordWrap
                }

                RexonButton {
                    visible: row.modelData.updatable
                    enabled: section.st.busy === ""
                    pal: section.pal
                    text: section.t.update || ""
                    Accessible.name: text + " " + row.modelData.name
                    onClicked: actions.download(row.modelData.pair)
                }

                // The built-in model ships with Rexon: it is not deleted here.
                RexonDangerButton {
                    visible: !row.modelData.builtin
                    enabled: section.st.busy !== row.modelData.pair
                    pal: section.pal
                    tone: section.sty.danger
                    text: section.t.remove || ""
                    // Several rows have «Delete»: the name says which model.
                    Accessible.name: text + " " + row.modelData.name
                    onClicked: section.confirming = row.modelData.pair
                }
            }

            // Inline confirmation instead of a dialog (Big Picture rule).
            RexonListRow {
                alignIn: null
                visible: section.confirming === row.modelData.pair
                spacing: 10

                RexonText {
                    Layout.fillWidth: true
                    text: (section.t.removeConfirm || "").replace("%1", row.modelData.name)
                    color: section.pal.text_secondary
                    wrapMode: Text.WordWrap
                }

                RexonDangerButton {
                    objectName: "translateModelRemoveYes"
                    pal: section.pal
                    tone: section.sty.danger
                    text: section.t.removeYes || ""
                    onClicked: actions.remove(row.modelData.pair)
                }

                RexonButton {
                    pal: section.pal
                    text: section.t.cancel || ""
                    onClicked: section.confirming = ""
                }
            }
        }
    }

    RexonCheckBox {
        id: autoBox
        pal: section.pal
        text: section.t.auto || ""
        checked: actions.autoEnabled()
        onToggled: {
            section.message(actions.setAuto(autoBox.checked));
            autoBox.checked = Qt.binding(function () { return actions.autoEnabled(); });
        }
    }
}
