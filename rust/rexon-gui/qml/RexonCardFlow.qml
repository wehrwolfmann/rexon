// A wrapping row of cards of one width whose rows are even: every card of a
// row is as tall as the tallest one, so the frames end on one line and an
// action button pinned to the bottom of a card stands level with its
// neighbours' (the owner's screenshots of "Panel Applets" and "Application
// Menu", 06.12.2026: a card with an extra italic note pushed its button lower
// and its frame further down than the cards next to it).
//
// A plain Flow sizes every card by its own content. This one asks each card
// for its natural height and gives back the height of its row:
//
//     RexonCardFlow {
//         id: cards
//         cards: cardRepeater
//         cardWidth: 260
//         Repeater {
//             id: cardRepeater
//             delegate: Rectangle {
//                 required property int index
//                 readonly property real naturalHeight: column.implicitHeight + 20
//                 width: cards.cardWidth
//                 height: Math.max(naturalHeight, cards.rowHeight(index))
//                 onNaturalHeightChanged: cards.remeasure()
//             }
//         }
//     }
//
// The rows are counted the way Flow fills them: as many cards of `cardWidth`
// with `spacing` between them as fit into the width.

import QtQuick

Flow {
    id: cardFlow

    /// The Repeater that makes the cards (its items carry `naturalHeight`).
    property Repeater cards: null
    /// The width of every card.
    property real cardWidth: 260
    /// Bumped whenever a card's natural height changes: the rows are measured again.
    property int revision: 0

    function remeasure() {
        cardFlow.revision += 1;
    }

    /// The cards per row at the current width.
    function perRow() {
        return Math.max(1, Math.floor((cardFlow.width + cardFlow.spacing) / (cardFlow.cardWidth + cardFlow.spacing)));
    }

    /// A card's own `naturalHeight` (not a member of Item), undefined without one.
    function naturalOf(card) {
        return card ? card.naturalHeight : undefined;
    }

    /// The height of the row of card `index`: the natural height of its tallest card.
    function rowHeight(index) {
        const rep = cardFlow.cards;
        if (cardFlow.revision < 0 || !rep)
            return 0;
        const per = cardFlow.perRow();
        const start = index - index % per;
        const end = Math.min(start + per, rep.count);
        let h = 0;
        for (let i = start; i < end; ++i) {
            // `naturalHeight` is the card's own property, not QQuickItem's.
            const natural = cardFlow.naturalOf(rep.itemAt(i));
            if (natural !== undefined)
                h = Math.max(h, natural);
        }
        return h;
    }
}
