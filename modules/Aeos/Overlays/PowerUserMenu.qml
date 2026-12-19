pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Settings
import Aeos.Services
import Aeos.Ui
import "windowsTools.js" as WindowsTools

/**
 * Win+X: Windows admin tools, Aeos tools, and Windows Settings pages. Power actions stay in the
 * power menu.
 */
ShellOverlay {
    id: root
    name: "poweruser"
    // waku only dismisses a menu on blur if it first received focus.
    onShown: contentItem.Window.window?.requestActivate()
    signal agentStatusRequested
    implicitWidth: Tokens.popupWidth
    readonly property var shownScreen: screen ?? ScreenList.screens.find(entry => entry.primary)
    implicitHeight: Math.min(entries.implicitHeight + 2 * Tokens.spacing, (shownScreen?.height ?? Tokens.overlayHeight) - 4 * Tokens.spacing - Tokens.barHeight)
    /** Revert all asks for a second click, like the power menu's actions. */
    property bool confirmingRevert: false
    property bool reverting: false
    property string revertError: ""
    onVisibleChanged: if (!visible) {
        confirmingRevert = false;
        revertError = "";
    }

    readonly property var aeosTools: [
        {
            label: "Reload the shell",
            action: "reload"
        },
        {
            label: "Agent status",
            action: "agent"
        },
        {
            label: "Revert all Windows changes",
            action: "revert"
        },
        {
            label: "Aeos settings",
            action: "settings"
        }
    ]

    function run(entry: var): void {
        if (entry.action === "revert") {
            if (!Preferences.installed || reverting || revertAll.running)
                return;
            if (!confirmingRevert) {
                confirmingRevert = true;
                return;
            }
            confirmingRevert = false;
            revertError = "";
            reverting = true;
            revertAll.output = "";
            startTimeout.restart();
            revertAll.running = true;
            return;
        }
        if (entry.elevated)
            elevated.start(entry.elevated);
        else if (entry.target)
            S.Shell.open(entry.target);
        else if (entry.action === "reload")
            S.QuickshellSingleton.reload(false);
        else if (entry.action === "agent")
            agentStatusRequested();
        else if (entry.action === "settings")
            Surfaces.toggle("settings");
        hide();
    }

    S.Process {
        id: elevated
        elevated: true
        function start(program: string): void {
            command = [program];
            startDetached();
        }
    }
    S.Process {
        id: revertAll
        property string output: ""
        command: [Preferences.aeosctl, "revert-all", "--json"]
        stdout: S.SplitParser {
            onRead: line => revertAll.output += line + "\n"
        }
        onStarted: startTimeout.stop()
        onExited: (exitCode, exitStatus) => {
            if (!root.reverting)
                return;
            startTimeout.stop();
            root.reverting = false;
            ThemeSync.stopWallpaperSync();
            root.revertError = WindowsTools.revertFailure(output, exitCode, exitStatus === S.Process.NormalExit);
            if (!root.revertError)
                root.hide();
        }
    }
    // A missing executable can fail without emitting exited. Recovery itself can take minutes.
    Timer {
        id: startTimeout
        interval: 6000
        onTriggered: {
            root.reverting = false;
            revertAll.running = false;
            root.revertError = "Couldn't start aeosctl. Check your Aeos installation and try again.";
        }
    }

    component Heading: Caption {
        color: Colors.textMuted
        font.pixelSize: Tokens.smallFontPixelSize
        topPadding: Tokens.pillSpacing
    }
    component Entry: Segment {
        required property var modelData
        width: Tokens.popupWidth - 2 * Tokens.spacing
        height: Tokens.rowHeight
        flat: true
        alignment: Qt.AlignLeft
        text: {
            if (modelData.action !== "revert")
                return modelData.label;
            if (root.reverting)
                return "Reverting...";
            return root.confirmingRevert ? "Confirm revert all" : modelData.label;
        }
        selected: modelData.action === "revert" && root.confirmingRevert
        enabled: modelData.action !== "revert" || (Preferences.installed && !root.reverting)
        onClicked: root.run(modelData)
    }

    Rectangle {
        anchors.fill: parent
        color: "transparent"
        border.color: Colors.border
        radius: Tokens.radius
    }
    Flickable {
        anchors.fill: parent
        anchors.margins: Tokens.spacing
        clip: true
        contentHeight: entries.implicitHeight
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar {}
        Column {
            id: entries
            opacity: reveal.progress
            transform: Reveal {
                id: reveal
                shown: root.visible
            }
            spacing: Tokens.pillSpacing
            Heading {
                text: "Windows tools"
            }
            Repeater {
                model: WindowsTools.adminTools
                delegate: Entry {}
            }
            Heading {
                text: "Aeos"
            }
            Repeater {
                model: root.aeosTools
                delegate: Entry {}
            }
            Caption {
                visible: root.revertError !== ""
                width: Tokens.popupWidth - 2 * Tokens.spacing
                text: root.revertError
                color: Colors.error
                wrapMode: Text.Wrap
                elide: Text.ElideNone
            }
            Heading {
                text: "Windows Settings"
            }
            Repeater {
                model: WindowsTools.settingsPages
                delegate: Entry {}
            }
        }
    }
}
