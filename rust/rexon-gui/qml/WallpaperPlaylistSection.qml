// The "Wallpaper playlist" block in "⚙️ Settings" of the "HD Wallpapers"
// section: one list for all of Rexon's own wallpapers — video, web, Flash,
// "HD Wallpapers" pictures and Razer Axon wallpapers mixed together; order,
// interval, change on login, "Next/Previous", pause. Wallpaper Engine
// wallpapers are handled by their own tab.
//
// Markup only: labels, snapshot and edits — the core (`wallpaper_playlist`)
// through `WallpaperPlaylistActions` (rust/rexon-gui/src/wallpaper_playlist_actions.rs).

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import org.rexon.gui 1.0

Rectangle {
    id: section

    property var pal: ({})
    property var sty: ({})

    signal message(string text)
    /// Open the page's shared large view (`RexonImageViewer`) on these items.
    signal openViewer(var items, int index)

    readonly property var t: JSON.parse(actions.texts())
    property var st: ({ enabled: false, items: [], orders: [], intervals: [], line: "" })
    property bool confirmClear: false

    function reload() {
        section.st = JSON.parse(actions.state());
        // Thumbnails not in the cache yet are made in the background; the
        // rows show "⏳" meanwhile and are re-read on `thumbsReady`.
        if (section.st.items.some(it => it.thumbState === "wait"))
            actions.makeThumbs();
    }

    // The large view pages through the rows that have something to show.
    function showLarge(index) {
        const items = [];
        let at = 0;
        for (let i = 0; i < section.st.items.length; i++) {
            const it = section.st.items[i];
            if (!it.viewable)
                continue;
            if (i === index)
                at = items.length;
            items.push({
                "key": it.key,
                "title": it.title,
                "subtitle": it.kind,
                "thumb": it.thumb,
                "source": it.full || it.thumb,
                "video": it.video
            });
        }
        if (items.length > 0)
            section.openViewer(items, at);
    }

    function edit(op) {
        const answer = JSON.parse(actions.edit(JSON.stringify(op)));
        if (answer.message)
            section.message(answer.message);
        section.reload();
    }

    WallpaperPlaylistActions {
        id: actions
        objectName: "wallpaperPlaylistActions"
        onFinished: text => {
            if (text)
                section.message(text);
            section.reload();
        }
        onThumbsReady: section.reload()
    }

    Component.onCompleted: section.reload()

    // The timer runs by itself — we refresh the "now / next in" line while the
    // block is visible.
    Timer {
        interval: 5000
        repeat: true
        running: section.visible
        onTriggered: section.reload()
    }

    FileDialog {
        id: fileDialog
        title: section.t.addFilesTitle || ""
        fileMode: FileDialog.OpenFiles
        onAccepted: section.edit({ op: "addFiles", paths: selectedFiles.map(u => u.toString()) })
    }

    color: section.sty.group.background
    border.color: section.sty.group.border
    border.width: 1
    radius: section.sty.group.radius
    implicitHeight: body.implicitHeight + 2 * (section.sty.group.marginV + border.width)

    ColumnLayout {
        id: body
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: section.sty.group.marginH + section.border.width
        y: section.sty.group.marginV + section.border.width
        height: implicitHeight
        spacing: section.sty.group.spacing

        RexonText {
            Layout.fillWidth: true
            text: section.t.title || ""
            color: section.pal.text_primary
            font.bold: true
            font.pointSize: 13
            wrapMode: Text.WordWrap
        }

        RexonText {
            Layout.fillWidth: true
            text: section.t.description || ""
            color: section.pal.text_secondary
            wrapMode: Text.WordWrap
        }

        RexonCheckBox {
            id: enabledBox
            objectName: "playlistEnabled"
            pal: section.pal
            text: section.t.enabled || ""
            checked: section.st.enabled === true
            onToggled: {
                section.edit({ op: "enabled", on: enabledBox.checked });
                enabledBox.checked = Qt.binding(function () { return section.st.enabled === true; });
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            RexonText {
                text: section.t.order || ""
                color: section.pal.text_primary
            }

            RexonComboBox {
                id: orderBox
                objectName: "playlistOrder"
                pal: section.pal
                textRole: "label"
                valueRole: "id"
                model: section.st.orders || []
                selectedValue: section.st.order
                onActivated: section.edit({ op: "order", value: orderBox.currentValue })
            }

            RexonText {
                text: section.t.interval || ""
                color: section.pal.text_primary
            }

            RexonComboBox {
                id: intervalBox
                objectName: "playlistInterval"
                pal: section.pal
                textRole: "label"
                valueRole: "id"
                model: section.st.intervals || []
                selectedValue: section.st.interval
                onActivated: section.edit({ op: "interval", value: intervalBox.currentValue })
            }

            Item { Layout.fillWidth: true }
        }

        RexonCheckBox {
            id: loginBox
            objectName: "playlistOnLogin"
            pal: section.pal
            text: section.t.onLogin || ""
            checked: section.st.onLogin === true
            onToggled: {
                section.edit({ op: "onLogin", on: loginBox.checked });
                loginBox.checked = Qt.binding(function () { return section.st.onLogin === true; });
            }
        }

        RexonText {
            objectName: "playlistLine"
            Layout.fillWidth: true
            visible: text !== ""
            text: section.st.line || ""
            color: section.pal.text_secondary
            wrapMode: Text.WordWrap
        }

        RexonText {
            Layout.fillWidth: true
            visible: section.st.dayNightNote === true
            text: section.t.dayNightNote || ""
            color: section.pal.text_secondary
            wrapMode: Text.WordWrap
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            visible: section.st.items.length > 0

            RexonButton {
                objectName: "playlistPrev"
                pal: section.pal
                text: section.t.prev || ""
                onClicked: actions.command("prev")
            }

            RexonButton {
                objectName: "playlistNext"
                pal: section.pal
                highlighted: true
                text: section.t.next || ""
                onClicked: actions.command("next")
            }

            RexonButton {
                objectName: "playlistPause"
                pal: section.pal
                visible: section.st.enabled === true
                text: section.st.paused ? (section.t.resume || "") : (section.t.pause || "")
                onClicked: actions.command("pause")
            }

            Item { Layout.fillWidth: true }
        }

        RexonText {
            Layout.fillWidth: true
            visible: section.st.items.length === 0
            text: section.t.empty || ""
            color: section.pal.text_secondary
            wrapMode: Text.WordWrap
        }

        // Widths of the columns every row shares: the kind (the widest kind
        // of the list) and the "On screen now" mark (kept in every row while
        // one row has it), so ▲ ▼ ✕ of all rows stand in one column.
        // A hidden copy of the mark: its width is the mark's column.
        RexonText {
            id: onScreenProbe
            visible: false
            font.bold: true
            text: "▶ " + (section.t.onScreen || "")
        }
        readonly property real kindColumn: {
            let widest = 0;
            for (let i = 0; i < rowsRepeater.count; ++i) {
                const r = rowsRepeater.itemAt(i);
                if (r)
                    widest = Math.max(widest, r.kindNeed);
            }
            return widest;
        }
        readonly property real onScreenColumn: section.st.items.some(it => it.current === true)
                                               ? onScreenProbe.implicitWidth : 0

        // List: thumbnail, title, "on screen now", kind, ▲ ▼ ✕.
        Repeater {
            id: rowsRepeater
            model: section.st.items

            // Every row is as wide as the reading column (800 px, the width of
            // `RexonText`; narrower in a narrow window): the title takes what
            // the fixed columns leave and elides, the full name is in its
            // tooltip. The layout mirrors itself for a right-to-left language
            // (the thumbnail at the right, ✕ at the left edge).
            delegate: Rectangle {
                id: row
                required property var modelData
                required property int index
                readonly property real readingWidth: 800
                readonly property real kindNeed: kindText.implicitWidth
                Layout.fillWidth: true
                Layout.maximumWidth: readingWidth
                implicitWidth: readingWidth
                implicitHeight: line.implicitHeight + 8
                radius: 4
                color: row.modelData.current ? section.pal.bg_card : "transparent"
                border.color: row.modelData.current ? (section.pal.accent || section.pal.border) : section.pal.border
                border.width: 1
                // A row is one list item named by its wallpaper: a screen
                // reader reads it as such, and the robot judges the row as a
                // card (`no_overlap`).
                Accessible.role: Accessible.ListItem
                Accessible.name: row.modelData.title

                RowLayout {
                    id: line
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.leftMargin: 4
                    anchors.rightMargin: 4
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 6

                    // Thumbnail: 16:9, the picture cut to cover it. While it is
                    // being made — "⏳", without a picture — the kind's icon.
                    Rectangle {
                        id: thumbBox
                        readonly property bool ready: row.modelData.thumbState === "ready"
                                                      && thumbImage.status === Image.Ready
                        Layout.preferredWidth: 96
                        Layout.preferredHeight: 54
                        Layout.alignment: Qt.AlignVCenter
                        radius: 3
                        color: section.pal.bg_card
                        border.color: section.pal.border
                        border.width: thumbBox.ready ? 0 : 1
                        clip: true

                        Image {
                            id: thumbImage
                            anchors.fill: parent
                            visible: thumbBox.ready
                            source: row.modelData.thumb || ""
                            fillMode: Image.PreserveAspectCrop
                            sourceSize: Qt.size(192, 108)
                            asynchronous: true
                            smooth: true
                        }

                        RexonText {
                            anchors.centerIn: parent
                            visible: !thumbBox.ready
                            text: row.modelData.thumbState === "wait" ? "⏳" : row.modelData.icon
                            font.pointSize: 18
                            color: section.pal.text_secondary
                            // Only "⏳" says something; the kind's icon repeats
                            // the kind label of the row and stays silent.
                            Accessible.name: section.t.loading || ""
                            Accessible.ignored: row.modelData.thumbState !== "wait"
                        }

                        RexonZoomArea {
                            anchors.fill: parent
                            pal: section.pal
                            radius: thumbBox.radius
                            visible: row.modelData.viewable === true
                            tooltip: row.modelData.openName
                            // The robot finds the row's picture by this id
                            // (`card_picture_sources`, rust/rexon-robot).
                            Accessible.id: "playlist:" + row.modelData.key
                            onActivated: section.showLarge(row.index)
                        }
                    }

                    RexonText {
                        id: titleText
                        Layout.fillWidth: true
                        text: row.modelData.title
                        color: section.pal.text_primary
                        elide: Text.ElideMiddle
                        HoverHandler { id: titleHover }
                        ToolTip.text: row.modelData.tooltip || ""
                        ToolTip.visible: titleHover.hovered && ToolTip.text !== ""
                        ToolTip.delay: 600
                    }

                    // The mark's place is kept in every row (empty but for
                    // the current one) while some row has it.
                    Item {
                        Layout.preferredWidth: body.onScreenColumn
                        Layout.preferredHeight: onScreenText.implicitHeight
                        visible: body.onScreenColumn > 0

                        RexonText {
                            id: onScreenText
                            objectName: "playlistOnScreen"
                            anchors.fill: parent
                            visible: row.modelData.current === true
                            text: onScreenProbe.text
                            color: section.pal.accent || section.pal.text_primary
                            font.bold: true
                        }
                    }

                    RexonText {
                        id: kindText
                        Layout.preferredWidth: Math.max(implicitWidth, body.kindColumn)
                        text: row.modelData.kind
                        color: section.pal.text_secondary
                    }

                    RexonButton {
                        pal: section.pal
                        text: "▲"
                        enabled: row.index > 0
                        ToolTip.text: section.t.up || ""
                        ToolTip.visible: hovered
                        onClicked: section.edit({ op: "move", key: row.modelData.key, delta: -1 })
                    }

                    RexonButton {
                        pal: section.pal
                        text: "▼"
                        enabled: row.index < section.st.items.length - 1
                        ToolTip.text: section.t.down || ""
                        ToolTip.visible: hovered
                        onClicked: section.edit({ op: "move", key: row.modelData.key, delta: 1 })
                    }

                    RexonButton {
                        pal: section.pal
                        text: "✕"
                        ToolTip.text: section.t.remove || ""
                        ToolTip.visible: hovered
                        onClicked: section.edit({ op: "remove", key: row.modelData.key })
                    }
                }
            }
        }

        Flow {
            Layout.fillWidth: true
            spacing: 8

            RexonButton {
                objectName: "playlistAddFiles"
                pal: section.pal
                text: section.t.addFiles || ""
                onClicked: fileDialog.open()
            }

            RexonButton {
                objectName: "playlistAddHd"
                pal: section.pal
                text: section.t.addHd || ""
                onClicked: section.edit({ op: "addHd" })
            }

            RexonButton {
                objectName: "playlistImportAxon"
                pal: section.pal
                visible: section.st.axonQueue === true
                text: section.t.importAxon || ""
                ToolTip.text: section.t.importAxonTooltip || ""
                ToolTip.visible: hovered
                ToolTip.delay: 600
                onClicked: section.edit({ op: "importAxon" })
            }

            RexonDangerButton {
                objectName: "playlistClear"
                pal: section.pal
                visible: section.st.items.length > 0
                text: section.confirmClear ? (section.t.clearConfirm || "") : (section.t.clear || "")
                onClicked: {
                    if (section.confirmClear) {
                        section.confirmClear = false;
                        section.edit({ op: "clear" });
                    } else {
                        section.confirmClear = true;
                    }
                }
            }
        }
    }
}
