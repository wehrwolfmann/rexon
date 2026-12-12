#include "rexon_ext_dialogs.h"

#include <cstdint>

#include <QtCore/QCoreApplication>
#include <QtCore/QEventLoop>
#include <QtCore/QMetaMethod>
#include <QtCore/QMetaObject>
#include <QtCore/QPointer>
#include <QtCore/QStringList>
#include <QtCore/QUrl>
#include <QtCore/QVariant>
#include <QtGui/QDesktopServices>
#include <QtGui/QGuiApplication>
#include <QtGui/QWindow>
#include <QtQml/QQmlComponent>
#include <QtQml/QQmlEngine>

namespace {

/// A separate QML engine for the dialogs.
///
/// The page's engine is deliberately not used: the actions object may be
/// created outside QML too (by checks, by a test bench), and then
/// `qmlEngine(this)` would return nullptr and the dialog would silently not
/// open. Our own engine works the same in both cases and lives until the
/// end of the process — like the tray icon itself.
QQmlEngine* dialog_engine()
{
    static QQmlEngine* engine = nullptr;
    if (engine == nullptr && QCoreApplication::instance() != nullptr) {
        engine = new QQmlEngine(QCoreApplication::instance());
    }
    return engine;
}

/// The application window the dialog will become a child of. Without it the
/// dialog is not modal and on Wayland may open behind the main window.
QWindow* parent_window()
{
    const auto windows = QGuiApplication::topLevelWindows();
    for (QWindow* w : windows) {
        if (w != nullptr && w->isVisible())
            return w;
    }
    return windows.isEmpty() ? nullptr : windows.first();
}

/// Create an object from QML text and spin a nested loop until QML raises
/// the `finished` property.
///
/// Returns the object itself (owned by the caller) or nullptr if the QML
/// did not compile. Staying silent on an error is not allowed: the user
/// would take an empty dialog for a program breakage, so the reason goes to
/// a Qt warning.
QObject* run_dialog(const char* qml, const char* name,
                    const QList<QPair<const char*, QVariant>>& props)
{
    QQmlEngine* engine = dialog_engine();
    if (engine == nullptr)
        return nullptr;

    QQmlComponent component(engine);
    component.setData(QByteArray(qml), QUrl(QString("qrc:/rexon/ext_dialogs/%1.qml").arg(name)));
    if (component.isError()) {
        qWarning("rexon: диалог «%s» не скомпилировался: %s", name,
                 qPrintable(component.errorString()));
        return nullptr;
    }
    QObject* root = component.create();
    if (root == nullptr) {
        qWarning("rexon: диалог «%s» не создался", name);
        return nullptr;
    }
    QQmlEngine::setObjectOwnership(root, QQmlEngine::CppOwnership);
    for (const auto& p : props)
        root->setProperty(p.first, p.second);
    root->setProperty("win", QVariant::fromValue(parent_window()));

    // We wait for the `finished` property to change. The signal is taken as a
    // metamethod, not with the SIGNAL macro: the object type is known only at
    // run time (QML emitted it), and a lambda connection requires a
    // pointer-to-member.
    const QMetaObject* mo = root->metaObject();
    const int sig = mo->indexOfSignal("finishedChanged()");
    const int slot = QEventLoop::staticMetaObject.indexOfSlot("quit()");
    if (sig < 0 || slot < 0) {
        delete root;
        return nullptr;
    }

    QEventLoop loop;
    QPointer<QObject> guard(root);
    QObject::connect(root, mo->method(sig), &loop, QEventLoop::staticMetaObject.method(slot));
    if (!QMetaObject::invokeMethod(root, "start")) {
        delete root;
        return nullptr;
    }
    // `finished` may have been raised right in `start()` (the portal refused
    // at once) — then there is no loop left to spin, otherwise it would never
    // end.
    if (!root->property("finished").toBool())
        loop.exec();
    if (guard.isNull())
        return nullptr;
    return root;
}

}  // namespace

// ── choosing a file ───────────────────────────────────────────────────────

QString rexon_ext_pick_file(const QString& title, const QString& filter,
                            const QString& folder)
{
    static const char* kQml = R"QML(
import QtQuick
import QtQuick.Dialogs

QtObject {
    id: root
    property bool finished: false
    property bool ok: false
    property url chosen
    property string dlgTitle: ""
    property var dlgFilters: []
    property url dlgFolder
    property var win: null

    property FileDialog dlg: FileDialog {
        title: root.dlgTitle
        nameFilters: root.dlgFilters
        currentFolder: root.dlgFolder
        fileMode: FileDialog.OpenFile
        parentWindow: root.win
        onAccepted: { root.chosen = selectedFile; root.ok = true; root.finished = true; }
        onRejected: { root.ok = false; root.finished = true; }
    }

    function start() { dlg.open(); }
}
)QML";

    QStringList filters;
    for (const QString& part : filter.split(QStringLiteral(";;"), Qt::SkipEmptyParts))
        filters << part.trimmed();

    QList<QPair<const char*, QVariant>> props;
    props << qMakePair("dlgTitle", QVariant(title));
    props << qMakePair("dlgFilters", QVariant(filters));
    props << qMakePair("dlgFolder", QVariant(QUrl::fromLocalFile(folder)));

    QObject* root = run_dialog(kQml, "FilePick", props);
    if (root == nullptr)
        return QString();
    QString path;
    if (root->property("ok").toBool())
        path = root->property("chosen").toUrl().toLocalFile();
    delete root;
    return path;
}

// ── saving a file ─────────────────────────────────────────────────────────

QString rexon_ext_save_file(const QString& title, const QString& filter,
                            const QString& path)
{
    // The same dialog as for choosing a file, in save mode: the name is filled
    // in, and the dialog itself asks about replacing an existing file.
    static const char* kQml = R"QML(
import QtQuick
import QtQuick.Dialogs

QtObject {
    id: root
    property bool finished: false
    property bool ok: false
    property url chosen
    property string dlgTitle: ""
    property var dlgFilters: []
    property url dlgFolder
    property url dlgFile
    property var win: null

    property FileDialog dlg: FileDialog {
        title: root.dlgTitle
        nameFilters: root.dlgFilters
        currentFolder: root.dlgFolder
        selectedFile: root.dlgFile
        fileMode: FileDialog.SaveFile
        parentWindow: root.win
        onAccepted: { root.chosen = selectedFile; root.ok = true; root.finished = true; }
        onRejected: { root.ok = false; root.finished = true; }
    }

    function start() { dlg.open(); }
}
)QML";

    QStringList filters;
    for (const QString& part : filter.split(QStringLiteral(";;"), Qt::SkipEmptyParts))
        filters << part.trimmed();

    const QUrl file = QUrl::fromLocalFile(path);
    QList<QPair<const char*, QVariant>> props;
    props << qMakePair("dlgTitle", QVariant(title));
    props << qMakePair("dlgFilters", QVariant(filters));
    props << qMakePair("dlgFolder", QVariant(file.adjusted(QUrl::RemoveFilename)));
    props << qMakePair("dlgFile", QVariant(file));

    QObject* root = run_dialog(kQml, "FileSave", props);
    if (root == nullptr)
        return QString();
    QString chosen;
    if (root->property("ok").toBool())
        chosen = root->property("chosen").toUrl().toLocalFile();
    delete root;
    return chosen;
}

// ── a "yes/no" question ───────────────────────────────────────────────────

bool rexon_ext_confirm(const QString& title, const QString& text, const QString& skin)
{
    // The question window is drawn by Rexon itself, in its skin colours.
    // Previously it was the system `MessageDialog`: a light window of a
    // foreign style over the dark Rexon (acceptance 10.10.2026). The button
    // colours and labels arrive as the `skin` string
    // (`extensions_actions::confirm_skin`) — the shim has no decisions of its
    // own.
    static const char* kQml = R"QML(
import QtQuick
import QtQuick.Window

QtObject {
    id: root
    property bool finished: false
    property bool ok: false
    property string dlgTitle: ""
    property string dlgText: ""
    property var skin: []
    property var win: null

    function tone(i, fallback) { return (skin.length > i && skin[i] !== "") ? skin[i] : fallback; }
    readonly property color colBg: tone(0, "#1b2838")
    readonly property color colCard: tone(1, "#2a475e")
    readonly property color colText: tone(2, "#ffffff")
    readonly property color colAccent: tone(3, "#66c0f4")
    readonly property color colBorder: tone(4, "#3d4450")
    readonly property string yesText: tone(5, "Yes")
    readonly property string noText: tone(6, "No")

    // The answer is accepted — it does not change a second time. Closing the window itself calls
    // `answer(false)` (the close button means «Нет»); without this latch it
    // overwrote the «Да» just given.
    property bool answered: false

    function answer(yes) {
        if (root.answered)
            return;
        root.answered = true;
        root.ok = yes;
        dlg.close();
        root.finished = true;
    }

    property Window dlg: Window {
        title: root.dlgTitle
        transientParent: root.win
        modality: Qt.ApplicationModal
        flags: Qt.Dialog
        color: root.colBg
        // The height follows the text. The limits are bound to the same value, not to
        // `height`: the binding «limit = height» looped on itself, and
        // the window got stuck one line high.
        // The screen's free area less room for the title bar.
        readonly property int freeHeight: Screen.desktopAvailableHeight > 0
                                          ? Screen.desktopAvailableHeight - 60 : 700
        readonly property int wantHeight: Math.min(body.implicitHeight + 40, freeHeight)
        width: 480
        height: wantHeight
        minimumWidth: 480
        maximumWidth: 480
        minimumHeight: wantHeight
        maximumHeight: wantHeight
        // Closed with the close button — that is «Нет»: a silent «yes» is not allowed.
        onClosing: root.answer(false)

        Column {
            id: body
            x: 20
            y: 20
            width: parent.width - 40
            spacing: 18

            // Everything but the buttons scrolls: the window is never taller
            // than the screen's free area, so the buttons always stay on
            // screen (LMDE 7, 1366×768, a widget's commands unfolded,
            // 08.12.2026).
            Flickable {
                id: scroller
                width: parent.width
                height: Math.min(content.implicitHeight,
                                 Math.max(120, dlg.freeHeight - 40 - body.spacing - buttonRow.height))
                contentWidth: width
                contentHeight: content.implicitHeight
                boundsBehavior: Flickable.StopAtBounds
                clip: true

                Rectangle {
                    // A scroll mark: there is more below.
                    parent: scroller
                    visible: scroller.contentHeight > scroller.height
                    x: scroller.width - 4
                    width: 4
                    radius: 2
                    y: scroller.visibleArea.yPosition * scroller.height
                    height: scroller.visibleArea.heightRatio * scroller.height
                    color: root.colBorder
                }

                Column {
                    id: content
                    width: parent.width - 8
                    spacing: 18

            Text {
                width: parent.width
                text: root.dlgText
                textFormat: Text.PlainText
                wrapMode: Text.WordWrap
                color: root.colText
                font.pointSize: 11
                Accessible.role: Accessible.StaticText
                Accessible.name: text
            }

                }
            }

            Row {
                id: buttonRow
                anchors.right: parent.right
                spacing: 10

                Repeater {
                    model: [ { "yes": true, "label": root.yesText }, { "yes": false, "label": root.noText } ]

                    Rectangle {
                        id: btn
                        required property var modelData
                        width: Math.max(96, label.implicitWidth + 32)
                        height: 40
                        radius: 3
                        color: btn.modelData.yes ? root.colAccent
                                                 : (hover.hovered ? Qt.lighter(root.colCard, 1.15) : root.colCard)
                        border.color: btn.activeFocus ? root.colText : root.colBorder
                        border.width: btn.activeFocus ? 2 : 1
                        activeFocusOnTab: true
                        // Focus on opening — on «Нет»: an accidental Enter
                        // deletes nothing.
                        focus: !btn.modelData.yes
                        Keys.onReturnPressed: root.answer(btn.modelData.yes)
                        Keys.onEnterPressed: root.answer(btn.modelData.yes)
                        Keys.onSpacePressed: root.answer(btn.modelData.yes)
                        Keys.onEscapePressed: root.answer(false)
                        // Drawn buttons: published as buttons, or assistive
                        // technology sees an empty window.
                        Accessible.role: Accessible.Button
                        Accessible.name: btn.modelData.label
                        Accessible.focusable: true
                        Accessible.onPressAction: root.answer(btn.modelData.yes)

                        Text {
                            id: label
                            anchors.centerIn: parent
                            text: btn.modelData.label
                            color: btn.modelData.yes ? root.colBg : root.colText
                            font.bold: true
                        }
                        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: root.answer(btn.modelData.yes) }
                    }
                }
            }
        }
    }

    function start() { dlg.show(); dlg.requestActivate(); }
}
)QML";

    QList<QPair<const char*, QVariant>> props;
    props << qMakePair("dlgTitle", QVariant(title));
    props << qMakePair("dlgText", QVariant(text));
    props << qMakePair("skin", QVariant(skin.split(QChar(0x1f))));

    QObject* root = run_dialog(kQml, "Confirm", props);
    if (root == nullptr)
        return false;
    const bool ok = root->property("ok").toBool();
    delete root;
    return ok;
}

// ── a window with a choice ────────────────────────────────────────────────

QString rexon_ext_choose(const QString& title, const QString& text, const QString& spec, const QString& skin)
{
    // The same look as the "yes/no" window above; the content is described by
    // `spec` (see the header), so one window serves any such question.
    static const char* kQml = R"QML(
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Window

QtObject {
    id: root
    property bool finished: false
    property string result: ""
    property string dlgTitle: ""
    property string dlgText: ""
    property string specText: "{}"
    property var skin: []
    property var win: null

    readonly property var spec: {
        try { return JSON.parse(root.specText); } catch (e) { return ({}); }
    }
    readonly property var lines: spec.lines || []
    readonly property var choice: spec.choice || null
    readonly property string checkText: spec.check || ""
    readonly property var buttons: spec.buttons || []
    readonly property string detailsLabel: spec.details ? (spec.details.label || "") : ""
    readonly property string detailsText: spec.details ? (spec.details.text || "") : ""
    property bool detailsOpen: false
    readonly property int cancelIndex: spec.cancel !== undefined ? spec.cancel : buttons.length - 1
    readonly property int focusIndex: spec.focus !== undefined ? spec.focus : cancelIndex

    property int chosen: choice && choice.selected !== undefined ? choice.selected : 0
    property bool checked: false

    function tone(i, fallback) { return (skin.length > i && skin[i] !== "") ? skin[i] : fallback; }
    readonly property color colBg: tone(0, "#1b2838")
    readonly property color colCard: tone(1, "#2a475e")
    readonly property color colText: tone(2, "#ffffff")
    readonly property color colAccent: tone(3, "#66c0f4")
    readonly property color colBorder: tone(4, "#3d4450")

    // The answer is accepted once: closing the window calls `answer(cancel)`,
    // and without this latch it would overwrite the button just pressed.
    property bool answered: false

    function answer(index) {
        if (root.answered)
            return;
        root.answered = true;
        root.result = JSON.stringify({ "button": index, "choice": root.chosen, "check": root.checked });
        dlg.close();
        root.finished = true;
    }

    property Window dlg: Window {
        title: root.dlgTitle
        transientParent: root.win
        modality: Qt.ApplicationModal
        flags: Qt.Dialog
        color: root.colBg
        // The screen's free area less room for the title bar.
        readonly property int freeHeight: Screen.desktopAvailableHeight > 0
                                          ? Screen.desktopAvailableHeight - 60 : 700
        readonly property int wantHeight: Math.min(body.implicitHeight + 40, freeHeight)
        width: 520
        height: wantHeight
        minimumWidth: 520
        maximumWidth: 520
        minimumHeight: wantHeight
        maximumHeight: wantHeight
        // Closed with the close button — the cancel answer, never a silent "yes".
        onClosing: root.answer(root.cancelIndex)
        // A window that grows (the details unfolded) keeps its top edge under a
        // window manager — placed over the main window, it ran off the bottom
        // of a small screen and took its buttons along (Cinnamon, 1366×768,
        // 08.12.2026). Lift it so that its bottom stays in the free area.
        onHeightChanged: Qt.callLater(dlg.keepOnScreen)
        function keepOnScreen() {
            if (!dlg.visible)
                return;
            const top = Screen.virtualY;
            const bottom = Math.min(top + Screen.height, Screen.desktopAvailableHeight) - 8;
            if (dlg.y + dlg.height > bottom)
                dlg.y = Math.max(top + 36, bottom - dlg.height);
        }

        Column {
            id: body
            x: 20
            y: 20
            width: parent.width - 40
            spacing: 14

            // Everything but the buttons scrolls: the window is never taller
            // than the screen's free area, so the buttons always stay on
            // screen (LMDE 7, 1366×768, a widget's commands unfolded,
            // 08.12.2026).
            Flickable {
                id: scroller
                width: parent.width
                height: Math.min(content.implicitHeight,
                                 Math.max(120, dlg.freeHeight - 40 - body.spacing - buttonFlow.height))
                contentWidth: width
                contentHeight: content.implicitHeight
                boundsBehavior: Flickable.StopAtBounds
                clip: true

                Rectangle {
                    // A scroll mark: there is more below.
                    parent: scroller
                    visible: scroller.contentHeight > scroller.height
                    x: scroller.width - 4
                    width: 4
                    radius: 2
                    y: scroller.visibleArea.yPosition * scroller.height
                    height: scroller.visibleArea.heightRatio * scroller.height
                    color: root.colBorder
                }

                Column {
                    id: content
                    width: parent.width - 8
                    spacing: 14

            Text {
                width: parent.width
                text: root.dlgText
                textFormat: Text.PlainText
                wrapMode: Text.WordWrap
                color: root.colText
                font.pointSize: 11
                Accessible.role: Accessible.StaticText
                Accessible.name: text
            }

            Column {
                width: parent.width
                spacing: 4
                visible: root.lines.length > 0
                Repeater {
                    model: root.lines
                    Text {
                        required property var modelData
                        width: parent.width
                        text: "•  " + modelData
                        Accessible.role: Accessible.StaticText
                        Accessible.name: modelData
                        textFormat: Text.PlainText
                        wrapMode: Text.WordWrap
                        color: root.colText
                        font.pointSize: 11
                        font.bold: true
                    }
                }
            }

            // Folded details (the commands of a Conky widget as written): the
            // text above says what they do in words, the raw lines are for those
            // who want to read them. Scrolls inside, so the window stays on screen.
            Column {
                width: parent.width
                spacing: 6
                visible: root.detailsText !== ""

                Rectangle {
                    id: detailsToggle
                    width: toggleText.implicitWidth + 20
                    height: 30
                    radius: 3
                    color: toggleHover.hovered ? Qt.lighter(root.colCard, 1.15) : root.colCard
                    border.color: detailsToggle.activeFocus ? root.colText : root.colBorder
                    border.width: detailsToggle.activeFocus ? 2 : 1
                    activeFocusOnTab: parent.visible
                    Keys.onSpacePressed: root.detailsOpen = !root.detailsOpen
                    Keys.onReturnPressed: root.detailsOpen = !root.detailsOpen
                    Keys.onEscapePressed: root.answer(root.cancelIndex)
                    Accessible.role: Accessible.Button
                    Accessible.name: root.detailsLabel
                    Accessible.onPressAction: root.detailsOpen = !root.detailsOpen
                    Text {
                        id: toggleText
                        anchors.centerIn: parent
                        text: (root.detailsOpen ? "▾  " : "▸  ") + root.detailsLabel
                        textFormat: Text.PlainText
                        color: root.colText
                    }
                    HoverHandler { id: toggleHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.detailsOpen = !root.detailsOpen }
                }

                Rectangle {
                    visible: root.detailsOpen
                    width: parent.width
                    height: Math.min(detailsBody.implicitHeight + 16, 280)
                    color: root.colCard
                    border.color: root.colBorder
                    radius: 3
                    clip: true

                    Flickable {
                        id: detailsFlick
                        anchors.fill: parent
                        anchors.margins: 8
                        contentWidth: width
                        contentHeight: detailsBody.implicitHeight
                        boundsBehavior: Flickable.StopAtBounds
                        clip: true

                        TextEdit {
                            id: detailsBody
                            width: detailsFlick.width
                            text: root.detailsText
                            textFormat: TextEdit.PlainText
                            wrapMode: TextEdit.WrapAnywhere
                            readOnly: true
                            selectByMouse: true
                            color: root.colText
                            font.family: "monospace"
                            font.pointSize: 9
                        }
                    }
                }
            }

            Column {
                width: parent.width
                spacing: 6
                visible: root.choice !== null
                Text {
                    width: parent.width
                    text: root.choice ? root.choice.label : ""
                    Accessible.role: Accessible.StaticText
                    Accessible.name: text
                    textFormat: Text.PlainText
                    wrapMode: Text.WordWrap
                    color: root.colText
                    font.pointSize: 11
                }
                Repeater {
                    model: root.choice ? root.choice.options : []
                    Rectangle {
                        id: opt
                        required property var modelData
                        required property int index
                        width: parent.width
                        height: 36
                        radius: 3
                        color: optHover.hovered ? Qt.lighter(root.colCard, 1.15) : root.colCard
                        border.color: opt.activeFocus ? root.colText : root.colBorder
                        border.width: opt.activeFocus ? 2 : 1
                        activeFocusOnTab: true
                        Keys.onSpacePressed: root.chosen = opt.index
                        Keys.onEscapePressed: root.answer(root.cancelIndex)
                        // Drawn controls: published as what they are, or
                        // assistive technology sees an empty window.
                        Accessible.role: Accessible.RadioButton
                        Accessible.name: opt.modelData
                        Accessible.checkable: true
                        Accessible.checked: root.chosen === opt.index
                        Accessible.focusable: true
                        Accessible.onPressAction: root.chosen = opt.index
                        Rectangle {
                            id: dot
                            x: 10
                            anchors.verticalCenter: parent.verticalCenter
                            width: 16; height: 16; radius: 8
                            color: "transparent"
                            border.color: root.colText
                            border.width: 2
                            Rectangle {
                                anchors.centerIn: parent
                                width: 8; height: 8; radius: 4
                                color: root.colAccent
                                visible: root.chosen === opt.index
                            }
                        }
                        Text {
                            anchors.left: dot.right
                            anchors.leftMargin: 10
                            anchors.right: parent.right
                            anchors.verticalCenter: parent.verticalCenter
                            text: opt.modelData
                            textFormat: Text.PlainText
                            elide: Text.ElideRight
                            color: root.colText
                        }
                        HoverHandler { id: optHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: root.chosen = opt.index }
                    }
                }
            }

            Rectangle {
                id: box
                visible: root.checkText !== ""
                width: parent.width
                height: 32
                color: "transparent"
                border.color: box.activeFocus ? root.colText : "transparent"
                border.width: 1
                radius: 3
                activeFocusOnTab: visible
                Keys.onSpacePressed: root.checked = !root.checked
                Keys.onEscapePressed: root.answer(root.cancelIndex)
                Accessible.role: Accessible.CheckBox
                Accessible.name: root.checkText
                Accessible.checkable: true
                Accessible.checked: root.checked
                Accessible.focusable: true
                Accessible.onPressAction: root.checked = !root.checked
                Accessible.onToggleAction: root.checked = !root.checked
                Rectangle {
                    id: tick
                    x: 6
                    anchors.verticalCenter: parent.verticalCenter
                    width: 16; height: 16; radius: 2
                    color: root.checked ? root.colAccent : "transparent"
                    border.color: root.colText
                    border.width: 2
                    Text {
                        anchors.centerIn: parent
                        text: "✓"
                        visible: root.checked
                        color: root.colBg
                        font.bold: true
                    }
                }
                Text {
                    anchors.left: tick.right
                    anchors.leftMargin: 10
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    text: root.checkText
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    color: root.colText
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.checked = !root.checked }
            }

                }
            }

            Flow {
                id: buttonFlow
                width: parent.width
                layoutDirection: Qt.RightToLeft
                spacing: 10

                Repeater {
                    // Right to left: the last button stands at the right edge.
                    model: root.buttons.length
                    Rectangle {
                        id: btn
                        required property int index
                        readonly property int at: root.buttons.length - 1 - index
                        readonly property var info: root.buttons[at]
                        readonly property bool accent: info !== undefined && info.accent === true
                        width: Math.max(96, label.implicitWidth + 32)
                        height: 40
                        radius: 3
                        color: btn.accent ? root.colAccent
                                          : (hover.hovered ? Qt.lighter(root.colCard, 1.15) : root.colCard)
                        border.color: btn.activeFocus ? root.colText : root.colBorder
                        border.width: btn.activeFocus ? 2 : 1
                        activeFocusOnTab: true
                        focus: btn.at === root.focusIndex
                        Keys.onReturnPressed: root.answer(btn.at)
                        Keys.onEnterPressed: root.answer(btn.at)
                        Keys.onSpacePressed: root.answer(btn.at)
                        Keys.onEscapePressed: root.answer(root.cancelIndex)
                        Accessible.role: Accessible.Button
                        Accessible.name: btn.info !== undefined ? btn.info.label : ""
                        Accessible.focusable: true
                        Accessible.onPressAction: root.answer(btn.at)

                        Text {
                            id: label
                            anchors.centerIn: parent
                            text: btn.info !== undefined ? btn.info.label : ""
                            color: btn.accent ? root.colBg : root.colText
                            font.bold: true
                        }
                        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: root.answer(btn.at) }
                    }
                }
            }
        }
    }

    function start() { dlg.show(); dlg.requestActivate(); }
}
)QML";

    QList<QPair<const char*, QVariant>> props;
    props << qMakePair("dlgTitle", QVariant(title));
    props << qMakePair("dlgText", QVariant(text));
    props << qMakePair("specText", QVariant(spec));
    props << qMakePair("skin", QVariant(skin.split(QChar(0x1f))));

    QObject* root = run_dialog(kQml, "Choose", props);
    if (root == nullptr)
        return QString();
    const QString result = root->property("result").toString();
    delete root;
    return result;
}

// ── choosing a font ───────────────────────────────────────────────────────

QString rexon_ext_pick_font(const QString& title, const QString& family,
                            std::int32_t size, std::int32_t weight,
                            bool italic, std::int32_t& outcome)
{
    static const char* kQml = R"QML(
import QtQuick
import QtQuick.Dialogs

QtObject {
    id: root
    property bool finished: false
    property bool ok: false
    property string chosen: ""
    property string dlgTitle: ""
    property string famIn: ""
    property int sizeIn: 0
    property int weightIn: 0
    property bool italicIn: false
    property var win: null

    property FontDialog dlg: FontDialog {
        title: root.dlgTitle
        parentWindow: root.win
        // The family, size, weight and slant are joined here, while
        // the core parses them (`parse_font_spec`, `parse_font_face`): the shim does not get
        // its own font string parsing.
        onAccepted: {
            root.chosen = selectedFont.family + "," + selectedFont.pointSize
                + "," + selectedFont.weight + "," + (selectedFont.italic ? 1 : 0);
            root.ok = true;
            root.finished = true;
        }
        onRejected: { root.ok = false; root.finished = true; }
    }

    // The current face (weight on the Qt 6 scale, slant) — selected
    // on opening: otherwise the window would offer regular instead of bold.
    function start() {
        if (root.famIn !== "") {
            var spec = { family: root.famIn };
            if (root.sizeIn > 0)
                spec.pointSize = root.sizeIn;
            if (root.weightIn > 0)
                spec.weight = root.weightIn;
            if (root.italicIn)
                spec.italic = true;
            dlg.selectedFont = Qt.font(spec);
        }
        dlg.open();
    }
}
)QML";

    QList<QPair<const char*, QVariant>> props;
    props << qMakePair("dlgTitle", QVariant(title));
    props << qMakePair("famIn", QVariant(family));
    props << qMakePair("sizeIn", QVariant(static_cast<int>(size)));
    props << qMakePair("weightIn", QVariant(static_cast<int>(weight)));
    props << qMakePair("italicIn", QVariant(italic));

    QObject* root = run_dialog(kQml, "FontPick", props);
    if (root == nullptr) {
        // The window did not come up — this is NOT "changed their mind": the tab
        // must tell the user different things, otherwise the button reads as
        // broken.
        outcome = -1;
        return QString();
    }
    QString spec;
    if (root->property("ok").toBool()) {
        outcome = 1;
        spec = root->property("chosen").toString();
    } else {
        outcome = 0;
    }
    delete root;
    return spec;
}

// ── a directory in the file manager ───────────────────────────────────────

bool rexon_ext_open_folder(const QString& path)
{
    if (path.isEmpty())
        return false;
    return QDesktopServices::openUrl(QUrl::fromLocalFile(path));
}

// ── an item page in the browser ───────────────────────────────────────────

bool rexon_ext_open_url(const QString& url)
{
    if (url.isEmpty())
        return false;
    // Warning: not `QUrl::fromLocalFile` as for the directory above: what comes
    // here is a SITE address (a theme page on pling, a package page on
    // aur.archlinux.org). A local wrapper would turn "https://…" into a path to
    // a non-existent file, and the "Open page" button would silently do
    // nothing.
    const QUrl parsed(url);
    if (!parsed.isValid() || parsed.scheme().isEmpty())
        return false;
    return QDesktopServices::openUrl(parsed);
}
