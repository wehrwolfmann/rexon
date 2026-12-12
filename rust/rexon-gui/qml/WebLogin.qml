// A site's sign-in page in an ordinary window: `rexon-wallpaper-host --mode
// web --login=<site> <profile dir>`.
//
// Why a browser window and not our own form: the person types the password
// into the site's real page (captcha and two-factor work as on the site), and
// Rexon never sees it. All the window gives back is the browser profile — the
// session cookies in `profilePath`, which Rexon reads after the process ends
// and then removes (`rexon-core::wallhaven_comments`).
//
// The exit code is the verdict: 0 — the site shows a signed-in page,
// `cancelCode` — the window was closed without signing in (a guest session
// cookie is in the profile too, so the cookies alone do not say it).
//
// All words and addresses come from the core as initial properties.

pragma ComponentBehavior: Bound

import QtQml
import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import QtWebEngine
import org.rexon.gui 1.0

Window {
    id: root

    property string loginUrl: ""
    /// Pages of the site start with this; everything else stays out of the
    /// main frame.
    property string siteRoot: ""
    property string profilePath: ""
    property string titleText: ""
    property string hintText: ""
    property string doneText: ""
    property int cancelCode: 9
    property bool signedIn: false

    LayoutMirroring.enabled: Qt.application.layoutDirection === Qt.RightToLeft
    LayoutMirroring.childrenInherit: true

    width: 980
    height: 780
    visible: true
    title: root.titleText
    color: sysPalette.window

    SystemPalette {
        id: sysPalette
        colorGroup: SystemPalette.Active
    }

    // The window lives as long as the person needs; closing it without
    // signing in is an answer too.
    onClosing: Qt.exit(root.signedIn ? 0 : root.cancelCode)

    // A disk profile ONLY in the given directory (the runtime directory of
    // the session), cookies kept even when the site makes them session ones:
    // otherwise there is nothing to take after the window closes. The page
    // cache stays in memory.
    WebEngineProfile {
        id: loginProfile
        storageName: "rexon-login"
        offTheRecord: false
        persistentStoragePath: root.profilePath
        cachePath: root.profilePath
        httpCacheType: WebEngineProfile.MemoryHttpCache
        persistentCookiesPolicy: WebEngineProfile.ForcePersistentCookies
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        RexonText {
            Layout.fillWidth: true
            Layout.margins: 12
            text: root.signedIn ? root.doneText : root.hintText
            color: sysPalette.windowText
            wrapMode: Text.WordWrap
            font.pointSize: 11
        }

        WebEngineView {
            id: view
            Layout.fillWidth: true
            Layout.fillHeight: true
            profile: loginProfile
            url: root.loginUrl

            // The main frame stays on the site: a link to another site is
            // not followed here (captcha frames are subframes and are not
            // touched).
            onNavigationRequested: function (request) {
                const u = request.url.toString();
                if (request.isMainFrame && root.siteRoot !== ""
                        && !u.startsWith(root.siteRoot) && u !== "about:blank")
                    request.reject();
            }

            // Pop-up windows are not opened: a request nobody takes
            // (`openIn`) is dropped.
            onNewWindowRequested: function (request) {}

            onLoadingChanged: function (info) {
                if (info.status === WebEngineView.LoadSucceededStatus)
                    root.check(info.url.toString());
            }
        }
    }

    // Signed in = a page of the site that is not a sign-in/registration page
    // and has no "Log in" link left.
    function check(url) {
        if (root.signedIn || !url.startsWith(root.siteRoot))
            return;
        const path = url.substring(root.siteRoot.length);
        if (/^(login|join|register|password|auth)/.test(path))
            return;
        // A page of the site itself (it carries the form token; a bot check
        // in front of the site does not) with no link to sign in.
        view.runJavaScript(
            "document.querySelector('meta[name=\"csrf-token\"]') !== null"
            + " && document.querySelector('a[href$=\"/login\"]') === null",
            function (signedInPage) {
                if (signedInPage === true) {
                    root.signedIn = true;
                    closeLater.start();
                }
            });
    }

    Timer {
        id: closeLater
        interval: 1200
        onTriggered: Qt.exit(0)
    }
}
