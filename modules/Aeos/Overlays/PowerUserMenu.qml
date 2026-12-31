pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku.services as S
import Aeos.Theme
import Aeos.Settings
import Aeos.Services
import Aeos.Ui
import "windowsTools.js" as WindowsTools

ShellOverlay {
    id: root
    name: "poweruser"
    // waku only dismisses a menu on blur if it first received focus.
    onShown: contentItem.Window.window?.requestActivate()
    signal agentStatusRequested
    implicitWidth: Tokens.popupWidth
    implicitHeight: Math.min(entries.implicitHeight + 2 * Tokens.spacing, (shownScreen?.height ?? Tokens.overlayHeight) - 4 * Tokens.spacing - Tokens.barHeight)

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
            label: "Keyboard shortcuts",
            action: "shortcuts"
        },
        {
            label: "Aeos settings",
            action: "settings"
        }
    ]

    function run(entry: var): void {
        if (entry.elevated)
            elevated.start(entry.elevated);
        else if (entry.target)
            S.Shell.open(entry.target);
        else if (entry.desktopTool)
            DesktopTools.open(entry.desktopTool);
        else if (entry.action === "reload")
            S.QuickshellSingleton.reload(false);
        else if (entry.action === "agent")
            agentStatusRequested();
        else if (entry.action === "settings" || entry.action === "shortcuts")
            Surfaces.toggle(entry.action);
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
        text: modelData.label
        onClicked: root.run(modelData)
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
                text: "Windows Tools"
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
}
