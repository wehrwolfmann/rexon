// The "Light and dark" block above the "Global themes" (Plasma) and
// "Colour schemes" grids: "Light", "Dark" or "Automatic" — by time or from
// sunset to sunrise — and what to switch (theme pairs, wallpaper, the
// application mode).
//
// Markup only: snapshot, labels, validation, writing and applying —
// `DayNightActions` (rust/rexon-gui/src/day_night_actions.rs →
// rexon_core::day_night).

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import org.rexon.gui 1.0

Rectangle {
    id: section

    property var pal: ({})
    property var sty: ({})

    property var st: ({})
    // Working copy of the setting: edits accumulate here until "Save".
    property var cfg: ({})
    property string message: ""
    property bool failed: false
    // Whether the block is expanded — from the core snapshot; a click on the
    // header changes and remembers it.
    property bool expanded: false
    // The part the file picker is open for, and the side (light/dark).
    property string pickPart: ""
    property string pickSide: ""

    function reload() {
        try {
            section.st = JSON.parse(actions.state());
        } catch (e) {
            section.st = ({});
        }
        const c = JSON.parse(JSON.stringify(section.st.config || {}));
        // Suggested pairs (by name) — into the working copy.
        for (const p of (section.st.parts || [])) {
            if (c[p.id] === undefined)
                c[p.id] = ({ on: false, light: "", dark: "" });
            if ((c[p.id].light || "") === "" && (c[p.id].dark || "") === "") {
                c[p.id].light = p.light;
                c[p.id].dark = p.dark;
            }
        }
        section.cfg = c;
        section.expanded = section.st.expanded === true;
    }

    function toggle() {
        section.expanded = !section.expanded;
        actions.setExpanded(section.expanded);
    }

    function edit(change) {
        const c = JSON.parse(JSON.stringify(section.cfg));
        change(c);
        section.cfg = c;
    }

    function save() {
        let r = ({});
        try {
            r = JSON.parse(actions.save(JSON.stringify(section.cfg)));
        } catch (e) {
            r = ({});
        }
        section.failed = r.ok !== true;
        section.message = r.message || "";
        if (r.ok === true)
            section.reload();
    }

    DayNightActions {
        id: actions
        objectName: "dayNightActions"
    }

    FileDialog {
        id: wallpaperDialog
        fileMode: FileDialog.OpenFile
        nameFilters: ["*.png *.jpg *.jpeg *.webp *.bmp *.svg"]
        onAccepted: {
            const url = selectedFile.toString();
            const path = decodeURIComponent(url.replace(/^file:\/\//, ""));
            if (path !== "")
                section.edit(c => { c[section.pickPart][section.pickSide] = path; });
        }
    }

    Component.onCompleted: section.reload()
    // Re-read after the handler, not inside it: the section's `visible` on the
    // page itself depends on `st`, and a new `st` in the middle of a `visible`
    // change gave "Binding loop detected for property "visible"".
    onVisibleChanged: if (section.visible) Qt.callLater(section.reload)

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

        // Header: when collapsed, the block is one line showing what is selected
        // now, plus an arrow; a click (or Enter/Space) expands it. Whether it is
        // expanded is remembered by the core (`settings.json`); collapsed by
        // default so the theme grid does not slide down.
        Item {
            id: header
            objectName: "dayNightHeader"
            Layout.fillWidth: true
            implicitHeight: headerRow.implicitHeight
            activeFocusOnTab: true
            readonly property RexonKeyFocus keyFocus: RexonKeyFocus { target: header }
            Accessible.role: Accessible.Button
            Accessible.name: headerText.text

            Keys.onReturnPressed: section.toggle()
            Keys.onEnterPressed: section.toggle()
            Keys.onSpacePressed: section.toggle()

            RowLayout {
                id: headerRow
                width: parent.width
                spacing: 8

                RexonText {
                    // Collapsed — chevron towards the end of the line: "◂" for right to left.
                    readonly property RexonArrows arrows: RexonArrows {
                        mirrored: headerRow.LayoutMirroring.enabled
                    }
                    text: section.expanded ? "▾" : arrows.collapsed
                    color: section.pal.text_primary
                    font.pointSize: 13
                }

                RexonText {
                    id: headerText
                    Layout.fillWidth: true
                    text: section.expanded ? (section.st.title || "") : (section.st.summary || section.st.title || "")
                    color: section.pal.text_primary
                    font.bold: true
                    font.pointSize: 13
                    font.underline: header.keyFocus.shown
                    wrapMode: Text.WordWrap
                }
            }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: section.toggle()
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            visible: section.expanded
            spacing: section.sty.group.spacing


            // Light / Dark / Automatic.
            Flow {
                Layout.fillWidth: true
                spacing: 8

                Repeater {
                    model: section.st.modes || []

                    delegate: RexonButton {
                        id: modeButton
                        required property var modelData
                        objectName: "dayNightMode_" + modeButton.modelData.id
                        pal: section.pal
                        checkable: true
                        checked: section.cfg.mode === modeButton.modelData.id
                        font.bold: checked
                        text: modeButton.modelData.label
                        onClicked: {
                            const id = modeButton.modelData.id;
                            section.edit(c => { c.mode = id; });
                            // "Light" and "Dark" apply at once; "Automatic" needs a schedule first.
                            if (id !== "auto")
                                section.save();
                        }
                    }
                }
            }

            // ── Schedule ─────────────────────────────────────────────────────
            ColumnLayout {
                Layout.fillWidth: true
                visible: section.cfg.mode === "auto"
                spacing: 8

                Flow {
                    Layout.fillWidth: true
                    spacing: 8

                    Repeater {
                        model: section.st.schedules || []

                        delegate: RexonButton {
                            id: scheduleButton
                            required property var modelData
                            objectName: "dayNightSchedule_" + scheduleButton.modelData.id
                            pal: section.pal
                            checkable: true
                            checked: section.cfg.schedule === scheduleButton.modelData.id
                            font.bold: checked
                            text: scheduleButton.modelData.label
                            onClicked: section.edit(c => { c.schedule = scheduleButton.modelData.id; })
                        }
                    }
                }

                RowLayout {
                    visible: section.cfg.schedule === "times"
                    spacing: 8

                    RexonText {
                        text: section.st.light_from_label || ""
                        color: section.pal.text_primary
                    }
                    RexonTextField {
                        id: lightAt
                        objectName: "dayNightLightAt"
                        pal: section.pal
                        Layout.preferredWidth: 80
                        text: section.cfg.light_at || ""
                        inputMask: "99:99"
                        onEditingFinished: section.edit(c => { c.light_at = lightAt.text; })
                    }
                    RexonText {
                        text: section.st.dark_from_label || ""
                        color: section.pal.text_primary
                    }
                    RexonTextField {
                        id: darkAt
                        objectName: "dayNightDarkAt"
                        pal: section.pal
                        Layout.preferredWidth: 80
                        text: section.cfg.dark_at || ""
                        inputMask: "99:99"
                        onEditingFinished: section.edit(c => { c.dark_at = darkAt.text; })
                    }
                }

                ColumnLayout {
                    visible: section.cfg.schedule === "sun"
                    spacing: 6

                    RexonCheckBox {
                        id: autoLocation
                        objectName: "dayNightAutoLocation"
                        pal: section.pal
                        text: section.st.auto_location_label || ""
                        checked: section.cfg.auto_location === true
                        onToggled: section.edit(c => { c.auto_location = autoLocation.checked; })
                    }

                    RexonText {
                        visible: section.cfg.auto_location === true && (section.st.place || "") !== ""
                        text: section.st.place || ""
                        color: section.pal.text_secondary
                    }

                    RowLayout {
                        visible: section.cfg.auto_location !== true
                        spacing: 8

                        RexonText {
                            text: section.st.lat_label || ""
                            color: section.pal.text_primary
                        }
                        RexonTextField {
                            id: latField
                            objectName: "dayNightLat"
                            pal: section.pal
                            Layout.preferredWidth: 90
                            text: section.cfg.lat === null || section.cfg.lat === undefined ? "" : String(section.cfg.lat)
                            onEditingFinished: section.edit(c => {
                                const v = parseFloat(latField.text.replace(",", "."));
                                c.lat = isNaN(v) ? null : v;
                            })
                        }
                        RexonText {
                            text: section.st.lon_label || ""
                            color: section.pal.text_primary
                        }
                        RexonTextField {
                            id: lonField
                            objectName: "dayNightLon"
                            pal: section.pal
                            Layout.preferredWidth: 90
                            text: section.cfg.lon === null || section.cfg.lon === undefined ? "" : String(section.cfg.lon)
                            onEditingFinished: section.edit(c => {
                                const v = parseFloat(lonField.text.replace(",", "."));
                                c.lon = isNaN(v) ? null : v;
                            })
                        }
                    }
                }
            }

            // ── What to switch ───────────────────────────────────────────────
            Repeater {
                model: section.st.parts || []

                delegate: RowLayout {
                    id: partRow
                    required property var modelData
                    readonly property var pair: section.cfg[partRow.modelData.id] || ({})
                    Layout.fillWidth: true
                    spacing: 8

                    RexonCheckBox {
                        id: partOn
                        objectName: "dayNightPart_" + partRow.modelData.id
                        Layout.preferredWidth: 200
                        pal: section.pal
                        text: partRow.modelData.label
                        checked: partRow.pair.on === true
                        onToggled: section.edit(c => { c[partRow.modelData.id].on = partOn.checked; })
                    }

                    Repeater {
                        model: ["light", "dark"]

                        delegate: RowLayout {
                            id: side
                            required property string modelData
                            Layout.fillWidth: true
                            enabled: partRow.pair.on === true
                            spacing: 4

                            RexonText {
                                text: side.modelData === "light" ? (section.st.light_label || "") : (section.st.dark_label || "")
                                color: section.pal.text_secondary
                            }

                            RexonComboBox {
                                id: pick
                                objectName: "dayNight_" + partRow.modelData.id + "_" + side.modelData
                                visible: partRow.modelData.file !== true
                                Layout.fillWidth: true
                                pal: section.pal
                                textRole: "label"
                                valueRole: "id"
                                model: partRow.modelData.items || []
                                selectedValue: partRow.pair[side.modelData] || ""
                                onActivated: section.edit(c => { c[partRow.modelData.id][side.modelData] = pick.currentValue; })
                            }

                            RexonButton {
                                objectName: "dayNightPick_" + partRow.modelData.id + "_" + side.modelData
                                visible: partRow.modelData.file === true
                                Layout.fillWidth: true
                                // A file picker stands in for the combo box of the
                                // other rows: the same form cap (RexonComboBox).
                                Layout.maximumWidth: 420
                                pal: section.pal
                                text: {
                                    const path = partRow.pair[side.modelData] || "";
                                    return path !== "" ? path.substring(path.lastIndexOf("/") + 1) : (section.st.pick_label || "");
                                }
                                onClicked: {
                                    section.pickPart = partRow.modelData.id;
                                    section.pickSide = side.modelData;
                                    wallpaperDialog.open();
                                }
                            }
                        }
                    }
                }
            }

            RexonCheckBox {
                id: portalOn
                objectName: "dayNightPortal"
                pal: section.pal
                text: section.st.portal_label || ""
                checked: section.cfg.portal === true
                onToggled: section.edit(c => { c.portal = portalOn.checked; })
            }

            RexonText {
                Layout.fillWidth: true
                visible: section.cfg.mode === "auto" && (section.st.native_note || "") !== ""
                text: section.st.native_note || ""
                color: section.pal.text_secondary
                wrapMode: Text.WordWrap
            }

            RexonText {
                Layout.fillWidth: true
                visible: (section.st.status || "") !== ""
                text: section.st.status || ""
                color: section.pal.text_secondary
                wrapMode: Text.WordWrap
            }

            RexonText {
                Layout.fillWidth: true
                visible: section.message !== ""
                text: section.message
                color: section.failed && section.pal.state_warn !== undefined ? section.pal.state_warn
                                                                               : section.pal.text_secondary
                wrapMode: Text.WordWrap
            }

            RexonButton {
                objectName: "dayNightSave"
                pal: section.pal
                text: section.st.save_label || ""
                onClicked: section.save()
            }
        }
    }
}
