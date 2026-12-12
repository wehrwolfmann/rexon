// The "Screensaver" sub-tab of the "Steam" tab: the screensavers of the Steam
// Big Picture idle screen (Steam Deck, Steam Machine, a TV, an ordinary
// computer) as cards with a preview — the same grid, large card and
// «Watch Full Screen» as in the «Video splash» sub-tab:
//   * the built-in screensavers of the installed Steam and the person's own
//     ones from `uioverrides` — Steam shows them itself; the card only shows
//     them and says where to choose them;
//   * the Rexon bouncing logo — «Install Screensaver» puts it into Steam;
//   * the Steam game slideshow carries the Rexon extra settings (clock,
//     speed, what to show). With Steam's own values nothing is installed;
//     once one differs, the card offers to install a Rexon copy of the
//     slideshow with them. Steam holds one Rexon screensaver at a time — the
//     buttons and the note say what is installed and what gets replaced
//     (`ss::install_plan`).
// Without Steam only the Rexon card is there.
//
// Markup only. The catalog, options, limits, all phrases, the snapshots and
// the installation itself — the core `rexon_core::steam_screensaver`; the
// executor is `SteamScreensaverActions`
// (rust/rexon-gui/src/steam_screensaver_actions.rs).
//
// Never: Rexon does not touch the screensaver choice in Steam: it only reads
// it to mark the card «Selected in Steam»; the user picks it themselves in the
// Big Picture settings, and the hint at the bottom says where. Rexon ships no
// Steam logo: the built-in Steam pages are only read from the installed Steam.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.rexon.gui 1.0

Rectangle {
    id: section
    RexonBidi { id: bidi }

    property var pal: ({})
    /// Tab styling (`SteamModel.styles`): group, inset, card, thumbnails, buttons.
    property var sty: ({})
    /// Error colour — ready from the tab core (`SteamModel.goldColor`).
    property color warnColor: section.pal.text_primary

    signal message(string text)
    /// Open the shared large view of the tab (`RexonImageViewer`).
    signal zoomRequested(var items, int index)

    // ── State ──────────────────────────────────────────────────────────

    /// Answer of `actions.choices()`: options, limits, hints, card sizes.
    property var ch: ({ modes: [], logos: [], intervalMin: 4, intervalMax: 60, howTo: "", restartHint: "",
                        thumbWidth: 176, thumbHeight: 110, cardWidth: 200, heroWidth: 400, heroHeight: 250,
                        showText: "", slideshowKey: "steam-gameslideshow",
                        bounceKey: "rexon:bounce", steamInterval: 20 })
    /// Answer of `actions.status()`.
    property var st: ({ steamFound: false, installed: false, foreign: false, text: "", options: {}, updated: 0, roots: [],
                        slideshowOptions: {}, bounceOptions: {} })
    /// Answer of `actions.catalog()`.
    property var cards: []
    /// Key of the selected card.
    property string selectedKey: ""
    /// Snapshots of the HTML screensavers: card key → picture.
    property var snapshots: ({})
    property string snapshotNote: ""
    /// Pictures of the Rexon slide show (with the settings below) and of the
    /// Steam game slideshow — for the thumbnails and the large view.
    property var pictures: []
    property var steamPictures: []
    /// Live preview of the Rexon bouncing-logo card with «Logos of your games»
    /// chosen — from the same scan as the pictures (`gamesBounce`).
    property var gamesBounce: null

    property string mode: "slideshow"
    property string logo: "rexon"
    property bool gameArt: true
    property bool screenshots: true
    property bool clock: true
    property int interval: 20

    property bool busy: false
    property bool showBusy: false
    property string jobError: ""
    property bool scanBusy: false
    property string foundText: ""
    /// The first press of "Delete" only arms it: a second press within a few
    /// seconds deletes. There is no question window — it is awkward in Big
    /// Picture.
    property bool confirmRemove: false

    readonly property var selected: section.cards.find(c => c.key === section.selectedKey) || null
    /// The selected card has Rexon settings: the bouncing logo or the Steam
    /// game slideshow (its extras).
    readonly property bool selectedHasSettings: section.selectedKey === section.ch.bounceKey
                                                || section.selectedKey === section.ch.slideshowKey
    /// Buttons and lines of the large card for the settings on screen
    /// (`ss::InstallPlan`); re-asked whenever the settings, the state or the
    /// cards change.
    readonly property var plan: section.planFor(section.selectedKey, section.options(), section.st, section.cards)

    function planFor(key, opts, st, cards) {
        const none = { action: "none", extras: false, button: "", remove: "", hint: "", note: "" };
        if (key === "" || !st || !cards)
            return none;
        return JSON.parse(actions.installPlan(key, JSON.stringify(opts))) || none;
    }

    function options() {
        return { mode: section.mode, logo: section.logo, gameArt: section.gameArt,
                 screenshots: section.screenshots, clock: section.clock, interval: section.interval };
    }

    function takeOptions(o) {
        if (!o)
            return;
        section.mode = o.mode || "slideshow";
        section.logo = o.logo || "rexon";
        section.gameArt = o.gameArt !== false;
        section.screenshots = o.screenshots !== false;
        section.clock = o.clock !== false;
        section.interval = o.interval || section.ch.steamInterval;
    }

    /// The card draws a live bouncing logo (`bounce` from the core).
    function isLive(c) {
        return c !== null && c !== undefined && !!c.bounce;
    }

    /// What the live card draws: the Rexon bouncing-logo card follows the logo
    /// choice — the one on screen when it is selected, otherwise the one it
    /// starts with — so the preview shows what the screensaver will show.
    function bounceOf(c, logo) {
        if (!c || c.key !== section.ch.bounceKey || !section.gamesBounce)
            return c ? c.bounce : null;
        return logo === "games" ? section.gamesBounce : c.bounce;
    }

    function logoOf(key) {
        return key === section.selectedKey ? section.logo : (section.st.bounceOptions.logo || "rexon");
    }

    /// Picture of a card: a page snapshot, the first slide-show picture or none
    /// (the bouncing logos are drawn live).
    function thumbOf(c) {
        if (!c || section.isLive(c))
            return "";
        if (c.preview === "html")
            return section.snapshots[c.key] || c.thumb || "";
        if (c.preview === "slideshow") {
            const list = section.picturesOf(c);
            return list.length > 0 ? list[0].thumb : "";
        }
        return "";
    }

    /// The slideshow card with extras shows what the Rexon copy will show.
    function picturesOf(c) {
        if (!c || c.preview !== "slideshow")
            return [];
        return c.key === section.selectedKey && section.plan.extras ? section.pictures : section.steamPictures;
    }

    /// Choosing a card loads its settings: those of the installed Rexon
    /// screensaver of the same kind, otherwise Steam's own.
    function select(key) {
        if (key === section.selectedKey)
            return;
        section.selectedKey = key;
        section.confirmRemove = false;
        if (key === section.ch.bounceKey)
            section.takeOptions(section.st.bounceOptions);
        else if (key === section.ch.slideshowKey)
            section.takeOptions(section.st.slideshowOptions);
    }

    function zoom(c) {
        // A live card has no still picture to enlarge: its large view is the
        // full-screen show itself.
        if (section.isLive(c)) {
            section.select(c.key);
            section.showFullScreen();
            return;
        }
        const items = section.picturesOf(c);
        if (items.length > 0) {
            section.zoomRequested(items, 0);
            return;
        }
        const pic = section.thumbOf(c);
        if (pic !== "") {
            section.zoomRequested([{ key: c.key, title: c.title, thumb: pic, source: pic }], 0);
            return;
        }
        // Nothing to enlarge (no artwork and no screenshots found): the
        // magnifier must not silently do nothing — show the screensaver itself.
        section.select(c.key);
        section.showFullScreen(true);
    }

    function reloadCatalog() {
        section.cards = JSON.parse(actions.catalog());
        if (!section.cards.some(c => c.key === section.selectedKey)) {
            const pick = section.cards.find(c => c.installed) || section.cards.find(c => c.current)
                         || section.cards[0];
            if (pick)
                section.select(pick.key);
        }
        actions.startSnapshots();
        poll.start();
    }

    function rescan() {
        actions.startScan(JSON.stringify(section.options()));
        section.scanBusy = true;
        poll.start();
    }

    function install() {
        const err = actions.startInstall(JSON.stringify(section.options()));
        if (err !== "") {
            section.jobError = err;
            return;
        }
        section.jobError = "";
        section.busy = true;
        poll.start();
    }

    function remove() {
        if (!section.confirmRemove) {
            section.confirmRemove = true;
            disarm.restart();
            return;
        }
        section.confirmRemove = false;
        const err = actions.startRemove();
        if (err !== "") {
            section.jobError = err;
            return;
        }
        section.jobError = "";
        section.busy = true;
        poll.start();
    }

    /// «Watch Full Screen». The Steam game slideshow is drawn by Steam itself —
    /// its pictures are shown in the large view instead; with extras the Rexon
    /// copy is built and shown, as it will look in Steam.
    function showFullScreen(direct) {
        const c = section.selected;
        if (!c)
            return;
        // `direct`: called by the magnifier when it has no picture of its own —
        // going back to the magnifier would loop.
        if (c.preview === "slideshow" && !section.plan.extras && !direct) {
            section.zoom(c);
            return;
        }
        const err = actions.startShow(c.key, JSON.stringify(section.options()));
        if (err !== "") {
            section.message(err);
            return;
        }
        if (c.origin === "rexon" || c.preview === "slideshow") {
            section.showBusy = true;
            poll.start();
        }
    }

    // What goes into the slide show depends on two check boxes — recompute.
    onGameArtChanged: rescanSoon.restart()
    onScreenshotsChanged: rescanSoon.restart()

    SteamScreensaverActions {
        id: actions
        objectName: "steamScreensaverActions"
    }

    Timer {
        id: rescanSoon
        interval: 300
        onTriggered: section.rescan()
    }

    Timer {
        id: disarm
        interval: 4000
        onTriggered: section.confirmRemove = false
    }

    Timer {
        id: poll
        interval: 150
        repeat: true
        onTriggered: {
            const p = JSON.parse(actions.poll());
            if (section.scanBusy && p.scan.done) {
                section.scanBusy = false;
                section.foundText = p.scan.text;
                section.pictures = p.scan.pictures || [];
                section.steamPictures = p.scan.steamPictures || [];
                // A rescan of the same games must not restart the flying logo.
                if (JSON.stringify(p.scan.gamesBounce || null) !== JSON.stringify(section.gamesBounce))
                    section.gamesBounce = p.scan.gamesBounce || null;
            }
            if (section.busy && p.job.done) {
                section.busy = false;
                section.st = p.job.status;
                if (p.job.ok)
                    section.message(p.job.message);
                else
                    section.jobError = p.job.message;
                // «Installed» / «Selected in Steam» marks follow the new state.
                section.cards = JSON.parse(actions.catalog());
            }
            if (section.showBusy && p.show.done) {
                section.showBusy = false;
                if (!p.show.ok)
                    section.message(p.show.message);
            }
            if (JSON.stringify(p.snapshots.shots) !== JSON.stringify(section.snapshots))
                section.snapshots = p.snapshots.shots;
            section.snapshotNote = p.snapshots.note;
            if (!section.scanBusy && !section.busy && !section.showBusy && !p.snapshots.busy)
                poll.stop();
        }
    }

    Component.onCompleted: {
        section.ch = JSON.parse(actions.choices());
        section.st = JSON.parse(actions.status());
        section.reloadCatalog();
        section.rescan();
    }

    // ── A live bouncing logo — the preview of the bouncing-logo screensavers ──
    // The Rexon «Bouncing logo» mode and the built-in Steam one. How the logo
    // looks, how fast it flies and how big it is comes from the core
    // (`ss::BounceLook`, the card's `bounce`), from the same source the
    // full-screen page uses, so the preview behaves like the screensaver: it
    // flies in straight lines, bounces off every edge and takes its next look
    // (tint or colour) on every hit. It stands still whenever it is not on
    // screen (another sub-tab or tab, a minimised window).
    component BounceLogo: Item {
        id: bl
        /// `{frames, travelS, travelOverFree, boxShare, aspect, diagonal, randomFirst}`.
        property var look: null
        readonly property var frames: bl.look ? bl.look.frames : []
        property int frame: 0
        /// Direction of the flight; the speed is applied per frame.
        property real dx: 1
        property real dy: 1
        property bool placed: false
        readonly property real box: Math.max(12, Math.min(bl.width, bl.height) * (bl.look ? bl.look.boxShare : 0.26))
        /// Game logos each have their own shape: the logo bounces with the edges
        /// of the look on screen.
        readonly property real aspect: {
            if (!bl.look)
                return 1;
            const each = bl.look.aspects || [];
            const a = bl.frame < each.length ? each[bl.frame] : bl.look.aspect;
            return a > 0 ? a : 1;
        }
        readonly property bool shown: bl.visible && bl.width > 0 && bl.height > 0 && bl.frames.length > 0
                                      && bl.Window.window !== null
                                      && bl.Window.window.visibility !== Window.Minimized
                                      && bl.Window.window.visibility !== Window.Hidden
        clip: true
        // Another look (the logo choice changed): start it afresh, its first
        // frame and its size are not those of the previous one.
        onLookChanged: {
            bl.frame = 0;
            bl.placed = false;
        }

        Item {
            id: logo
            width: bl.aspect >= 1 ? bl.box : bl.box * bl.aspect
            height: bl.aspect >= 1 ? bl.box / bl.aspect : bl.box
            // Every look is loaded once and only switched: no blink on a hit.
            Repeater {
                model: bl.frames
                delegate: Image {
                    required property string modelData
                    required property int index
                    anchors.fill: parent
                    source: modelData
                    sourceSize.width: Math.ceil(logo.width * Screen.devicePixelRatio)
                    sourceSize.height: Math.ceil(logo.height * Screen.devicePixelRatio)
                    fillMode: Image.PreserveAspectFit
                    smooth: true
                    visible: index === bl.frame
                }
            }
        }

        // The start is set once, when the size is known: the motion below moves
        // the logo by hand, and a physical bounce has no reading direction to
        // mirror.
        function place() {
            const sx = Math.random() < 0.5 ? -1 : 1;
            const sy = Math.random() < 0.5 ? -1 : 1;
            if (bl.look.diagonal) {
                bl.dx = sx;
                bl.dy = sy;
            } else {
                const a = Math.PI / 6 + Math.random() * Math.PI / 6;
                bl.dx = sx * Math.cos(a);
                bl.dy = sy * Math.sin(a);
            }
            logo.x = (bl.width - logo.width) * (0.2 + Math.random() * 0.6);
            logo.y = (bl.height - logo.height) * (0.2 + Math.random() * 0.6);
            bl.frame = bl.look.randomFirst ? Math.floor(Math.random() * bl.frames.length) : 0;
            bl.placed = true;
        }

        FrameAnimation {
            running: bl.shown
            onTriggered: {
                if (!bl.placed)
                    bl.place();
                const maxX = Math.max(0, bl.width - logo.width);
                const maxY = Math.max(0, bl.height - logo.height);
                const span = bl.look.travelOverFree ? Math.min(maxX, maxY) : Math.min(bl.width, bl.height);
                const step = Math.min(frameTime, 0.1) * span / bl.look.travelS;
                let nx = logo.x + bl.dx * step;
                let ny = logo.y + bl.dy * step;
                let hit = false;
                if (nx <= 0 || nx >= maxX) {
                    bl.dx = nx <= 0 ? Math.abs(bl.dx) : -Math.abs(bl.dx);
                    nx = Math.max(0, Math.min(maxX, nx));
                    hit = true;
                }
                if (ny <= 0 || ny >= maxY) {
                    bl.dy = ny <= 0 ? Math.abs(bl.dy) : -Math.abs(bl.dy);
                    ny = Math.max(0, Math.min(maxY, ny));
                    hit = true;
                }
                if (hit)
                    bl.frame = (bl.frame + 1) % bl.frames.length;
                logo.x = nx;
                logo.y = ny;
            }
        }
    }

    color: section.sty.group.background
    border.color: section.sty.group.border
    border.width: 1
    radius: section.sty.group.radius
    implicitHeight: body.implicitHeight + 2 * (section.sty.group.marginV + border.width)

    /// Width of the middle column of the large card when the settings
    /// stand to its right.
    readonly property real infoWidth: 380
    readonly property var logoInfo: section.ch.logos.find(m => m.key === section.logo) || {}

    ColumnLayout {
        id: body
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: section.sty.group.marginH + section.border.width
        y: section.sty.group.marginV + section.border.width
        spacing: section.sty.group.spacing

        RexonText {
            Layout.fillWidth: true
            text: qsTranslate("rexon", "🌙 Screensaver")
            color: section.pal.text_primary
            font.bold: true
            font.pointSize: 13
        }
        RexonText {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            color: section.pal.text_secondary
            text: qsTranslate("rexon", "Steam shows a screensaver when you leave your Steam Deck, Steam Machine, TV or computer idle in Big Picture. Here are the screensavers of your Steam and the ones Rexon can make for it.")
        }

        // ── State ─────────────────────────────────────────────────────
        // The date stands on the line of the state: one line less, so the
        // page fits the window.
        RowLayout {
            Layout.fillWidth: true
            spacing: 16
            RexonText {
                objectName: "screensaverStatus"
                Layout.fillWidth: !updatedLabel.visible
                Layout.maximumWidth: implicitWidth
                wrapMode: Text.WordWrap
                color: section.pal.text_primary
                font.bold: true
                text: section.st.text
            }
            RexonText {
                id: updatedLabel
                visible: section.st.installed && section.st.updated > 0
                color: section.pal.text_secondary
                text: bidi.arg(qsTranslate("rexon", "Updated: %1"), new Date(section.st.updated * 1000).toLocaleDateString(Qt.locale(), Locale.ShortFormat))
            }
            Item { Layout.fillWidth: true }
        }

        // ── Large card of the selected screensaver ────────────────────
        // Three columns, so the whole page fits a maximized window on a
        // 1920×1080 screen without scrolling (the settings used to stand
        // under the card and pushed the page to ~125 % of the height):
        // the picture; the name, the state, the hint and the buttons one
        // under another; on the right the Rexon settings of the card (the
        // game slideshow's extras, the bouncing logo's choice, the clock).
        // A card without settings gives the middle column the whole width.
        Rectangle {
            objectName: "screensaverHero"
            Layout.fillWidth: true
            visible: section.selected !== null
            implicitHeight: heroRow.implicitHeight + 28
            color: section.sty.card.background
            radius: section.sty.card.radius
            border.color: heroHover.hovered ? section.sty.card.hover : section.sty.card.border
            border.width: 1
            HoverHandler { id: heroHover }

            RowLayout {
                id: heroRow
                anchors.fill: parent
                anchors.margins: 14
                spacing: 16

                Rectangle {
                    Layout.alignment: Qt.AlignTop
                    implicitWidth: section.ch.heroWidth
                    implicitHeight: section.ch.heroHeight
                    radius: section.sty.thumb.heroRadius
                    color: section.sty.thumb.heroBackground
                    clip: true

                    Image {
                        anchors.fill: parent
                        source: section.thumbOf(section.selected)
                        fillMode: Image.PreserveAspectFit
                        asynchronous: true
                        visible: source !== ""
                    }
                    Loader {
                        anchors.fill: parent
                        active: section.isLive(section.selected)
                        sourceComponent: BounceLogo { look: section.bounceOf(section.selected, section.logoOf(section.selectedKey)) }
                    }
                    RexonText {
                        anchors.centerIn: parent
                        visible: section.selected !== null && !section.isLive(section.selected)
                                 && section.thumbOf(section.selected) === ""
                        text: "🌙"
                        font.pixelSize: 40
                    }
                    RexonZoomArea {
                        anchors.fill: parent
                        pal: section.pal
                        radius: section.sty.thumb.heroRadius
                        enabled: section.thumbOf(section.selected) !== ""
                        visible: enabled
                        onActivated: section.zoom(section.selected)
                    }
                }

                // ── Name, state, hint, buttons ──────────────────────────
                ColumnLayout {
                    // Left: a column narrower than its cell is centred otherwise.
                    Layout.alignment: Qt.AlignTop | Qt.AlignLeft
                    Layout.fillWidth: !section.selectedHasSettings
                    Layout.preferredWidth: section.selectedHasSettings ? section.infoWidth : -1
                    Layout.maximumWidth: section.selectedHasSettings ? section.infoWidth : Number.POSITIVE_INFINITY
                    spacing: 7

                    RexonText {
                        Layout.fillWidth: true
                        text: section.selected ? section.selected.title : ""
                        color: section.pal.text_primary
                        font.pointSize: 17
                        font.bold: true
                        wrapMode: Text.WordWrap
                    }
                    RexonText {
                        Layout.fillWidth: true
                        visible: text !== ""
                        text: section.selected ? section.selected.state : ""
                        color: section.pal.text_primary
                        wrapMode: Text.WordWrap
                    }
                    RexonText {
                        objectName: "screensaverHint"
                        Layout.fillWidth: true
                        horizontalAlignment: Text.AlignLeft
                        text: section.plan.hint !== "" ? section.plan.hint
                              : section.selected ? section.selected.hint : ""
                        color: section.pal.text_secondary
                        wrapMode: Text.WordWrap
                    }
                    RexonText {
                        Layout.fillWidth: true
                        visible: text !== "" && section.selected !== null && section.selected.preview === "html"
                                 && !section.isLive(section.selected) && section.thumbOf(section.selected) === ""
                        text: section.snapshotNote
                        color: section.pal.text_secondary
                        wrapMode: Text.WordWrap
                    }

                    // One under another, at the start of the column.
                    ColumnLayout {
                        Layout.topMargin: 4
                        spacing: 8
                        RexonButton {
                            objectName: "screensaverShow"
                            pal: section.pal
                            // Nothing chosen — nothing to show: the press did nothing at all.
                            enabled: !section.showBusy && !!section.selected
                            text: section.ch.showText
                            onClicked: section.showFullScreen()
                        }
                        RexonButton {
                            objectName: "screensaverInstall"
                            visible: section.plan.button !== ""
                            pal: section.pal
                            tone: section.sty.primaryButton
                            enabled: section.st.steamFound && !section.busy
                            text: section.plan.button
                            ToolTip.visible: hovered && section.plan.action === "update"
                            ToolTip.text: qsTranslate("rexon", "Collects fresh artwork and screenshots and applies these settings.")
                            onClicked: section.install()
                        }
                        RexonDangerButton {
                            objectName: "screensaverRemove"
                            visible: section.plan.remove !== ""
                            enabled: !section.busy
                            pal: section.pal
                            text: section.confirmRemove ? qsTranslate("rexon", "Click again to remove")
                                                        : section.plan.remove
                            onClicked: section.remove()
                        }
                    }

                    RexonText {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        visible: text !== ""
                        color: section.jobError !== "" ? section.warnColor : section.pal.text_secondary
                        text: section.busy || section.showBusy ? qsTranslate("rexon", "Preparing the pictures…")
                              : section.jobError !== "" ? section.jobError
                              : section.plan.note
                    }
                }

                Rectangle {
                    visible: section.selectedHasSettings
                    Layout.fillHeight: true
                    implicitWidth: 1
                    color: section.sty.card.border
                }

                // ── Rexon settings of the card ──────────────────────────
                ColumnLayout {
                    objectName: "screensaverSettings"
                    Layout.alignment: Qt.AlignTop | Qt.AlignLeft
                    Layout.fillWidth: true
                    visible: section.selectedHasSettings
                    enabled: !section.busy
                    spacing: section.sty.group.spacing

                    // The Steam game slideshow: extras Steam's own slideshow
                    // lacks — what to show, how often to change the picture.
                    ColumnLayout {
                        Layout.fillWidth: true
                        visible: section.selectedKey === section.ch.slideshowKey
                        spacing: section.sty.group.spacing

                        RexonText {
                            Layout.fillWidth: true
                            text: qsTranslate("rexon", "Extra settings from Rexon")
                            color: section.pal.text_primary
                            font.bold: true
                        }
                        RexonText {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: section.pal.text_secondary
                            text: bidi.arg(qsTranslate("rexon", "Steam's own slideshow has none of these. With Steam's values — a new picture every %1 s, the clock on, game artwork and screenshots — Rexon installs nothing. Change any of them and Rexon makes its own copy of the slideshow for Steam."), section.ch.steamInterval)
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 16
                            RexonCheckBox {
                                objectName: "screensaverGameArt"
                                pal: section.pal
                                text: qsTranslate("rexon", "Game artwork")
                                // Something has to be shown: the last one stays on.
                                enabled: !section.gameArt || section.screenshots
                                checked: section.gameArt
                                onToggled: section.gameArt = checked
                            }
                            RexonCheckBox {
                                objectName: "screensaverShots"
                                pal: section.pal
                                text: qsTranslate("rexon", "My screenshots")
                                enabled: !section.screenshots || section.gameArt
                                checked: section.screenshots
                                onToggled: section.screenshots = checked
                            }
                            Item { Layout.fillWidth: true }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 8
                            RexonText {
                                text: qsTranslate("rexon", "Next picture every:")
                                color: section.pal.text_primary
                            }
                            RexonSlider {
                                // The label is the text before the slider, not its own.
                                Accessible.name: qsTranslate("rexon", "Next picture every:")
                                objectName: "screensaverInterval"
                                Layout.fillWidth: true
                                pal: section.pal
                                from: section.ch.intervalMin
                                to: section.ch.intervalMax
                                stepSize: 1
                                value: section.interval
                                onMoved: section.interval = Math.round(value)
                            }
                            RexonText {
                                Layout.preferredWidth: 140
                                text: section.interval === section.ch.steamInterval
                                      ? bidi.arg(qsTranslate("rexon", "%1 s (as in Steam)"), section.interval)
                                      : bidi.arg(qsTranslate("rexon", "%1 s"), section.interval)
                                color: section.pal.text_secondary
                            }
                        }
                        RexonText {
                            Layout.fillWidth: true
                            visible: text !== ""
                            wrapMode: Text.WordWrap
                            color: section.pal.text_secondary
                            text: section.scanBusy ? qsTranslate("rexon", "Looking for pictures in Steam…") : section.foundText
                        }
                    }

                    // Bouncing logo: whose.
                    RowLayout {
                        Layout.fillWidth: true
                        visible: section.selectedKey === section.ch.bounceKey
                        spacing: 8
                        RexonText {
                            text: qsTranslate("rexon", "Logo:")
                            color: section.pal.text_primary
                        }
                        RexonComboBox {
                            id: logoCombo
                            objectName: "screensaverLogo"
                            Layout.fillWidth: true
                            pal: section.pal
                            textRole: "label"
                            valueRole: "key"
                            model: section.ch.logos
                            selectedValue: section.logo
                            onActivated: section.logo = logoCombo.currentValue
                        }
                    }
                    RexonText {
                        Layout.fillWidth: true
                        visible: section.selectedKey === section.ch.bounceKey && text !== ""
                        wrapMode: Text.WordWrap
                        color: section.pal.text_secondary
                        text: section.logoInfo.hint || ""
                    }

                    RexonCheckBox {
                        objectName: "screensaverClock"
                        pal: section.pal
                        text: qsTranslate("rexon", "Show the clock")
                        checked: section.clock
                        onToggled: section.clock = checked
                    }
                }
            }
        }

        // ── Card grid ─────────────────────────────────────────────────
        GridView {
            id: grid
            objectName: "screensaverGrid"
            Layout.fillWidth: true
            Layout.preferredHeight: Math.max(cellHeight, cellHeight * Math.ceil(count / columns))
            interactive: false
            // As many cards as fit; the remaining width is shared among them — the
            // same rule as the «Video splash» grid.
            readonly property int columns: Math.max(1, Math.floor(width / (section.ch.cardWidth + section.sty.card.gap)))
            cellWidth: Math.max(section.ch.cardWidth + section.sty.card.gap, Math.floor(width / columns))
            // A title too long for one line of its card gets a second one: the
            // whole row grows by a line then, so the cards keep one height.
            readonly property int titleRoom: cellWidth - section.sty.card.gap - 2 * section.sty.card.margin
            readonly property bool twoLineTitles: section.cards.some(
                c => titleMetrics.advanceWidth(c.title) > grid.titleRoom)
            cellHeight: section.ch.thumbHeight + 96 + (twoLineTitles ? Math.ceil(titleMetrics.height) : 0)
            model: section.cards

            // The font of the card titles (RexonText's, the application one).
            FontMetrics { id: titleMetrics }

            delegate: SteamMediaCard {
                id: ssCard
                required property var modelData

                width: grid.cellWidth
                height: grid.cellHeight
                pal: section.pal
                sty: section.sty
                thumbWidth: section.ch.thumbWidth
                thumbHeight: section.ch.thumbHeight
                titleLines: grid.twoLineTitles ? 2 : 1
                title: ssCard.modelData.title
                note: ssCard.modelData.state
                poster: section.thumbOf(ssCard.modelData)
                placeholder: "🌙"
                live: section.isLive(ssCard.modelData)
                badge: ssCard.modelData.badge
                badgeBackground: ssCard.modelData.badgeBackground
                badgeColor: ssCard.modelData.badgeColor
                selected: ssCard.modelData.key === section.selectedKey

                onChosen: section.select(ssCard.modelData.key)
                onZoomed: section.zoom(ssCard.modelData)

                Loader {
                    anchors.fill: parent
                    active: ssCard.live
                    sourceComponent: BounceLogo { look: section.bounceOf(ssCard.modelData, section.logoOf(ssCard.modelData.key)) }
                }
            }
        }

        // ── How to enable it in Steam ─────────────────────────────────
        Rectangle {
            Layout.fillWidth: true
            Layout.topMargin: 8
            implicitHeight: howCol.implicitHeight + section.sty.pitch.marginV * 2
            color: section.sty.pitch.background
            radius: section.sty.pitch.radius
            Rectangle {
                width: section.sty.pitch.barWidth
                height: parent.height
                color: section.sty.pitch.bar
            }
            ColumnLayout {
                id: howCol
                anchors.fill: parent
                anchors.margins: section.sty.pitch.marginV
                anchors.leftMargin: section.sty.pitch.marginH
                anchors.rightMargin: section.sty.pitch.marginH
                spacing: 4
                RexonText {
                    Layout.fillWidth: true
                    text: qsTranslate("rexon", "How to turn it on in Steam")
                    color: section.pal.text_primary
                    font.bold: true
                }
                RexonText {
                    objectName: "screensaverHowTo"
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    color: section.pal.text_primary
                    text: section.ch.howTo
                }
                RexonText {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    color: section.pal.text_secondary
                    text: section.ch.restartHint
                }
            }
        }
    }
}
