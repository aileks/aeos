pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Settings
import Aeos.Ui
import "windowsTools.js" as WindowsTools

// Win+X: Windows' admin tools, Aeos's own tools, and Windows Settings pages. Power actions stay
// in the power menu.
ShellOverlay {
    id: root
    name: "poweruser"
    signal agentStatusRequested
    implicitWidth: Tokens.popupWidth
    implicitHeight: entries.implicitHeight + 2 * Tokens.spacing
    // Revert all asks for a second click, like the power menu's actions.
    property bool confirmingRevert: false
    onVisibleChanged: confirmingRevert = false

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
        if (entry.action === "revert" && !confirmingRevert) {
            confirmingRevert = true;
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
        else if (entry.action === "revert")
            revertAll.running = true;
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
        command: [Preferences.aeosctl, "revert-all", "--json"]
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
        text: modelData.action === "revert" && root.confirmingRevert ? "Confirm revert all" : modelData.label
        selected: modelData.action === "revert" && root.confirmingRevert
        enabled: modelData.action !== "revert" || Preferences.installed
        onClicked: root.run(modelData)
    }

    Column {
        id: entries
        anchors.centerIn: parent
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
        Heading {
            text: "Windows Settings"
        }
        Repeater {
            model: WindowsTools.settingsPages
            delegate: Entry {}
        }
    }
}
