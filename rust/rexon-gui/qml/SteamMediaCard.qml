// One showcase card of the "Steam" tab: a thumbnail, a title with an optional
// star and a source badge. Shared by the «🎬 Video splash» and «🌙 Screensaver»
// sub-tabs so that both grids look and behave the same.
//
// Markup only: colours come from the tab styling (`SteamModel.styles`), sizes
// and texts from the caller. Content placed inside the card (default
// property) is laid over the thumbnail — the screensaver sub-tab puts a live
// preview there.

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.rexon.gui 1.0

Item {
    id: card

    property var pal: ({})
    /// Tab styling (`SteamModel.styles`): card, thumb.
    property var sty: ({})
    property int thumbWidth: 176
    property int thumbHeight: 110
    /// Lines the title may take: 2 when the grid made room for a second line
    /// (some title of the grid does not fit one line of its card).
    property int titleLines: 1

    property string title: ""
    property string poster: ""
    /// Shown in the thumbnail while there is no picture.
    property string placeholder: ""
    property string badge: ""
    property color badgeBackground: "transparent"
    property color badgeColor: card.pal.text_secondary
    property string badgeTooltip: ""
    /// Empty — no star on the card.
    property string starGlyph: ""
    property color starColor: card.pal.text_secondary
    property string starTooltip: ""
    /// Marks the clip Steam itself plays (empty — no mark).
    property string choiceGlyph: ""
    property string choiceTooltip: ""
    /// Only the person's own clips can be deleted (empty — no delete mark);
    /// the caller asks first (rule #13).
    property string deleteGlyph: ""
    property string deleteTooltip: ""
    property bool selected: false
    /// Second line under the title (empty — none).
    property string note: ""

    /// A live preview lies over the thumbnail — no placeholder then.
    property bool live: false
    /// Content over the thumbnail.
    default property alias overlay: overlayHolder.data

    signal chosen()
    signal zoomed()
    signal starToggled()
    signal deleteRequested()
    /// Under the cursor or with the focus.
    signal hoverMoved(bool hovered)

    // The card is a stop of the focus chain: Tab, the arrows Steam Input
    // maps the D-pad to, Enter/Space choose it. Focus counts as hover (the
    // Steam Deck rule): a gamepad has no cursor, and the focused card is the
    // one being looked at.
    activeFocusOnTab: true
    Keys.onReturnPressed: card.chosen()
    Keys.onEnterPressed: card.chosen()
    Keys.onSpacePressed: card.chosen()
    // ← → follow the reading direction: for right to left → goes back.
    readonly property RexonArrows arrows: RexonArrows {
        mirrored: card.LayoutMirroring.enabled
    }
    Keys.onRightPressed: card.focusNeighbour(card.arrows.rightStep > 0)
    Keys.onLeftPressed: card.focusNeighbour(card.arrows.leftStep > 0)

    /// The focus is on the card or on its own magnifier (the next Tab stop):
    /// the card is still the one being looked at.
    readonly property bool focusInside: card.activeFocus || zoom.activeFocus
    /// The focus frame: the same, from the keyboard only (`RexonKeyFocus.qml`).
    readonly property RexonKeyFocus keyFocus: RexonKeyFocus { target: card }
    readonly property bool frameShown: card.keyFocus.shown || zoom.keyFocus.shown
    onFocusInsideChanged: card.hoverMoved(hover.hovered || card.focusInside)

    /// Whether `item` lies inside this card.
    function owns(item: Item): bool {
        for (let node = item; node; node = node.parent) {
            if (node === card)
                return true;
        }
        return false;
    }

    /// D-pad left/right go to the neighbouring card: the focus chain like
    /// Tab / Shift+Tab, past the card's own magnifier.
    function focusNeighbour(forward: bool) {
        let next = card.nextItemInFocusChain(forward);
        for (let guard = 0; next && next !== card && card.owns(next) && guard < 8; guard++)
            next = next.nextItemInFocusChain(forward);
        if (next && next !== card)
            next.forceActiveFocus(forward ? Qt.TabFocusReason : Qt.BacktabFocusReason);
    }

    Rectangle {
        anchors.fill: parent
        anchors.margins: card.sty.card.gap / 2
        radius: card.sty.card.radius
        color: card.selected ? card.sty.card.selectedBackground
                             : card.sty.card.background
        // The focus frame is the focus chain, not a decoration: always visible
        // while the keyboard has put the focus on the card.
        border.width: card.frameShown ? 2 : 1
        border.color: card.frameShown
                      ? card.pal.accent
                      : card.selected
                      ? (hover.hovered ? card.sty.card.selectedHover
                                       : card.sty.card.selectedBorder)
                      : (hover.hovered ? card.sty.card.hover
                                       : card.sty.card.border)

        // One card is one list item named by its title: a screen reader
        // announces it, and its badge, star and magnifier belong to it.
        Accessible.role: Accessible.ListItem
        Accessible.name: card.title
        // The source badge ("Steam", "Rexon"): two cards may share a title.
        Accessible.description: card.badge
        Accessible.selectable: true
        Accessible.selected: card.selected
        Accessible.onPressAction: card.chosen()

        HoverHandler {
            id: hover
            onHoveredChanged: card.hoverMoved(hover.hovered || card.focusInside)
        }
        TapHandler {
            onTapped: card.chosen()
        }

        ColumnLayout {
            id: cardBody
            anchors.fill: parent
            anchors.margins: card.sty.card.margin
            spacing: card.sty.card.spacing

            Rectangle {
                Layout.alignment: Qt.AlignHCenter
                implicitWidth: card.thumbWidth
                implicitHeight: card.thumbHeight
                radius: card.sty.thumb.radius
                color: card.sty.thumb.svBackground
                clip: true
                // The frame is FITTED whole, not cropped: a square poster sits in the
                // middle with margins on the sides.
                Image {
                    anchors.fill: parent
                    source: card.poster
                    fillMode: Image.PreserveAspectFit
                    asynchronous: true
                    visible: source !== ""
                }
                RexonText {
                    anchors.centerIn: parent
                    visible: card.poster === "" && !card.live
                    text: card.placeholder
                    font.pixelSize: 22
                }
                Item {
                    id: overlayHolder
                    anchors.fill: parent
                }
                // A click on the card is taken by the choice, so the large view is
                // opened with the magnifier.
                RexonZoomArea {
                    id: zoom
                    anchors.fill: parent
                    pal: card.pal
                    badgeOnly: true
                    radius: card.sty.thumb.radius
                    onActivated: card.zoomed()
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 4
                RexonText {
                    // The title takes the whole width of the card, the marks after it
                    // stand at its end: a wide window shows a long title whole. Only a
                    // card really too narrow cuts it — then the tool tip says it whole.
                    id: titleText
                    Layout.fillWidth: true
                    text: card.title
                    color: card.pal.text_primary
                    wrapMode: card.titleLines > 1 ? Text.Wrap : Text.NoWrap
                    maximumLineCount: card.titleLines
                    elide: Text.ElideRight
                    ToolTip.text: card.title
                    ToolTip.visible: nameHover.hovered && titleText.truncated
                    HoverHandler { id: nameHover }
                }
                RexonText {
                    visible: card.choiceGlyph !== ""
                    text: card.choiceGlyph
                    font.pixelSize: 13
                    ToolTip.text: card.choiceTooltip
                    ToolTip.visible: choiceHover.hovered && card.choiceTooltip !== ""
                    HoverHandler { id: choiceHover }
                }
                RexonText {
                    visible: card.deleteGlyph !== ""
                    text: card.deleteGlyph
                    Accessible.role: Accessible.Button
                    Accessible.name: card.deleteTooltip
                    Accessible.onPressAction: card.deleteRequested()
                    font.pixelSize: 13
                    ToolTip.text: card.deleteTooltip
                    ToolTip.visible: deleteHover.hovered && card.deleteTooltip !== ""
                    HoverHandler { id: deleteHover }
                    TapHandler {
                        onTapped: card.deleteRequested()
                    }
                }
                RexonText {
                    visible: card.starGlyph !== ""
                    text: card.starGlyph
                    Accessible.role: Accessible.Button
                    Accessible.name: card.starTooltip
                    Accessible.onPressAction: card.starToggled()
                    color: card.starColor
                    font.pixelSize: 15
                    ToolTip.text: card.starTooltip
                    ToolTip.visible: starHover.hovered && card.starTooltip !== ""
                    HoverHandler { id: starHover }
                    TapHandler {
                        onTapped: card.starToggled()
                    }
                }
            }

            RexonText {
                id: noteText
                Layout.fillWidth: true
                visible: card.note !== ""
                text: card.note
                color: card.pal.text_secondary
                font.pixelSize: 11
                elide: Text.ElideRight
                ToolTip.text: card.note
                ToolTip.visible: noteHover.hovered && noteText.truncated
                HoverHandler { id: noteHover }
            }

            Rectangle {
                Layout.fillWidth: false
                visible: card.badge !== ""
                // As wide as its text, up to the whole width of the card (not of
                // the picture): a sale's name is read whole wherever the card
                // has room; a card really too narrow cuts it, and the tool tip
                // says it whole.
                implicitWidth: Math.min(cardBody.width, badgeText.implicitWidth + 14)
                implicitHeight: badgeText.implicitHeight + 2
                radius: 7
                color: card.badgeBackground
                RexonText {
                    id: badgeText
                    anchors.centerIn: parent
                    width: parent.width - 14
                    text: card.badge
                    color: card.badgeColor
                    font.pixelSize: 11
                    elide: Text.ElideRight
                    ToolTip.text: badgeText.truncated ? card.badge : card.badgeTooltip
                    ToolTip.visible: badgeHover.hovered
                                     && (badgeText.truncated || card.badgeTooltip !== "")
                    HoverHandler { id: badgeHover }
                }
            }
            Item { Layout.fillHeight: true }
        }
    }
}
