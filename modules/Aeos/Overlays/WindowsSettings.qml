pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Settings
import Aeos.Services
import Aeos.Ui
import "../Settings/settings.js" as Settings
import "windowsTools.js" as WindowsTools

// Settings > Windows: the changes Aeos makes to Windows, by category, with a search across them.
Column {
    id: windows
    spacing: Tokens.pillSpacing
    // Errors show at the top of the page, so the page asks to be scrolled there.
    signal scrollToTop
    property string category: "required"
    property string query: ""
    readonly property bool searching: query.trim() !== ""

    component Heading: Caption {
        color: Colors.textMuted
        font.pixelSize: Tokens.smallFontPixelSize
        topPadding: Tokens.spacing
    }

    // Each label names what Aeos does, so "On" always means Aeos's change is in place.
    readonly property var labels: ({
            "snap-flyout": "No Snap Layouts flyout",
            "snap-bar": "No Snap bar",
            "snap-assist": "No Snap Assist",
            "animations": "No window animations",
            "shortcuts": "No Explorer Win shortcuts",
            "focus-follows-mouse": "Focus follows the mouse",
            "mouse-acceleration": "No mouse acceleration",
            "sticky-keys-prompt": "No Sticky Keys prompt",
            "filter-keys-prompt": "No Filter Keys prompt",
            "aero-shake": "No Aero Shake",
            "edge-arrange": "No arranging at screen edges",
            "alt-tab-tabs": "Alt+Tab without Edge tabs",
            "super-drag": "Mod+drag moves and resizes windows",
            "quick-settings-key": "Win+A opens quick settings",
            "notifications-key": "Win+N opens notifications",
            "power-user-key": "Win+X opens the power-user menu",
            "switcher-key": "Alt+Tab opens the Aeos window switcher",
            "overview-key": "Win+Tab opens the Aeos workspace overview",
            "classic-menu": "Full right-click menu (after you sign in again)",
            "caps-escape": "Caps Lock",
            "copilot-key": "Copilot key opens the launcher",
            "copilot-app": "Remove the Copilot app",
            "recall": "Turn off and remove Recall (after a restart)",
            "click-to-do": "No Click to Do",
            "paint-ai": "No AI in Paint",
            "notepad-ai": "No AI in Notepad",
            "edge-copilot": "No Copilot in Edge",
            "start-recommendations": "No Start recommendations",
            "settings-suggestions": "No suggestions in Settings",
            "setup-reminders": "No \"finish setting up\" reminders",
            "windows-tips": "No Windows tips",
            "lock-screen-tips": "No tips on the lock screen",
            "web-search": "No web results in Search",
            "widgets": "No Widgets or news feed",
            "widgets-app": "Remove Widgets",
            "onedrive-startup": "OneDrive doesn't start at sign-in",
            "edge-prompts": "No Edge prompts or background running",
            "diagnostic-data": "Diagnostic data off",
            "tailored-experiences": "No tailored experiences",
            "advertising-id": "No advertising ID",
            "feedback-prompts": "No feedback prompts",
            "activity-history": "No activity history",
            "windows-mode": "Windows' dark or light mode follows the theme",
            "accent-color": "Windows' accent color follows the theme",
            "transparency": "No transparency effects",
            "focus-border": "Focus border in the theme's colors",
            "square-corners": "Square window corners",
            "themed-title-bars": "Match title bars to the theme",
            "skip-lock-screen": "Skip the lock screen",
            "sign-in-background": "Show lock screen picture at sign-in",
            "automatic-sign-in": "Sign in automatically"
        })
    // A null group holds the changes every installation makes.
    readonly property var groups: [
        {
            group: null,
            id: "required",
            title: "Required"
        },
        {
            group: "sign-in",
            title: "Sign-In"
        },
        {
            group: "remaps",
            title: "Keyboard Remaps"
        },
        {
            group: "pointer",
            title: "Mouse and Pointer"
        },
        {
            group: "window-behavior",
            title: "Window Behavior"
        },
        {
            group: "panels",
            title: "Aeos Panels"
        },
        {
            group: "ai",
            title: "AI"
        },
        {
            group: "ads",
            title: "Ads and Suggestions"
        },
        {
            group: "web-and-cloud",
            title: "Web and Cloud"
        },
        {
            group: "privacy",
            title: "Privacy"
        },
        {
            group: "theme-sync",
            title: "Theme Sync"
        }
    ]
    property var changes: []
    // Windows turns diagnostic data fully off only on Enterprise and Education.
    property bool diagnosticDataOff: true
    // A request that removes something, waiting for the user to confirm it.
    property var confirming: null
    // A removed app the agent couldn't register again, so the Store has to bring it back.
    property string storeChange: ""
    // Aeos takes Windows' own Win keys only with Win as the keys modifier.
    readonly property bool winModifier: Preferences.current?.keys.modifier === "win"
    property string failure: ""
    // Caps Lock is two exclusive changes in the agent, shown here as one choice.
    readonly property string capsChoice: changes.some(c => c.change === "caps-ctrl" && c.applied) ? "ctrl" : changes.some(c => c.change === "caps-escape" && c.applied) ? "escape" : "off"

    function setCaps(choice: string): void {
        if (choice === "off")
            run(["revert", capsChoice === "ctrl" ? "caps-ctrl" : "caps-escape"]);
        else
            run(["apply", choice === "ctrl" ? "caps-ctrl" : "caps-escape"]);
    }

    function label(change: var): string {
        const name = change.change === "diagnostic-data" && !diagnosticDataOff ? "Diagnostic data at Required only" : labels[change.change] ?? change.change;
        return change.allAccounts && change.change !== "automatic-sign-in" ? name + " (all accounts)" : name;
    }

    // Removals run only after the user confirms them here.
    function confirmFirst(args: var, removals: var): void {
        if (removals.length === 0) {
            run(args);
            return;
        }
        confirming = {
            args: args.concat(["--confirm-removal"]),
            names: removals.map(change => labels[change.change] ?? change.change)
        };
    }

    function run(args: var): void {
        if (agent.running)
            return;
        failure = "";
        storeChange = args[0] === "revert" && WindowsTools.storePages[args[1]] ? args[1] : "";
        agent.command = [Preferences.aeosctl].concat(args, ["--json"]);
        agent.running = true;
    }
    Component.onCompleted: run(["status"])

    S.Process {
        id: agent
        property var answer: null
        stdout: S.SplitParser {
            onRead: line => {
                try {
                    agent.answer = JSON.parse(line);
                } catch (e) {
                    agent.answer = null;
                }
            }
        }
        onExited: {
            const result = answer;
            answer = null;
            if (!result?.ok) {
                windows.failure = result?.error ?? "Agent unavailable";
                windows.scrollToTop();
                return;
            }
            windows.storeChange = "";
            if (result.changes) {
                windows.changes = result.changes;
                windows.diagnosticDataOff = result.diagnosticDataOff;
            } else {
                // A Theme Sync change just turned on takes the theme's colors.
                ThemeSync.send();
                windows.run(["status"]);
            }
        }
    }

    Heading {
        text: "Changes to Windows"
    }
    EntryField {
        width: Tokens.popupWidth
        placeholderText: "Search changes"
        onTextEdited: windows.query = text
    }
    Flow {
        visible: !windows.searching
        width: parent.width
        spacing: Tokens.pillSpacing
        Repeater {
            model: windows.groups.filter(entry => windows.changes.some(change => change.group === entry.group))
            delegate: Segment {
                required property var modelData
                text: modelData.title
                selected: windows.category === (modelData.group ?? "required")
                onClicked: windows.category = modelData.group ?? "required"
            }
        }
    }
    Caption {
        visible: windows.searching && windows.changes.every(change => !Settings.matchesSearch(windows.query, [windows.label(change)]))
        text: "No matches"
        color: Colors.textMuted
    }
    Caption {
        visible: !Preferences.installed
        width: parent.width
        text: "Windows settings are read-only in development."
        color: Colors.textMuted
        wrapMode: Text.Wrap
    }
    Caption {
        visible: windows.failure !== ""
        width: parent.width
        text: windows.failure
        color: Colors.error
        wrapMode: Text.Wrap
    }
    Segment {
        visible: windows.storeChange !== "" && windows.failure !== ""
        text: "Get it from the Microsoft Store"
        onClicked: S.Shell.open(WindowsTools.storePages[windows.storeChange])
    }
    Rectangle {
        visible: windows.confirming !== null
        width: parent.width
        height: confirmColumn.implicitHeight + 2 * Tokens.padding
        radius: Tokens.radius
        color: Colors.surface
        border.color: Colors.error
        onVisibleChanged: if (visible)
            cancelRemoval.forceActiveFocus()
        Column {
            id: confirmColumn
            x: Tokens.padding
            y: Tokens.padding
            width: parent.width - 2 * Tokens.padding
            spacing: Tokens.pillSpacing
            Caption {
                width: parent.width
                wrapMode: Text.Wrap
                font.bold: true
                text: "Remove: " + (windows.confirming?.names.join(", ") ?? "")
            }
            Caption {
                width: parent.width
                wrapMode: Text.Wrap
                color: Colors.textMuted
                text: "Removal permanently deletes app settings and any selected Recall snapshots. You may need the Microsoft Store to reinstall apps."
            }
            Row {
                spacing: Tokens.pillSpacing
                Segment {
                    id: cancelRemoval
                    text: "Cancel"
                    onClicked: windows.confirming = null
                }
                Segment {
                    text: "Remove"
                    onClicked: {
                        const args = windows.confirming.args;
                        windows.confirming = null;
                        windows.run(args);
                    }
                }
            }
        }
    }
    Repeater {
        model: windows.groups
        delegate: Column {
            id: section
            required property var modelData
            readonly property var inGroup: windows.changes.filter(change => change.group === section.modelData.group && change.change !== "caps-ctrl" && (!change.windowsKey || windows.winModifier))
            // A search shows matches from every category under their category's title.
            readonly property var members: windows.searching ? inGroup.filter(change => Settings.matchesSearch(windows.query, [windows.label(change)])) : windows.category === (section.modelData.group ?? "required") ? inGroup : []
            readonly property var offered: inGroup.filter(change => !change.unavailable)
            readonly property bool allOn: offered.every(change => change.change === "caps-escape" ? windows.capsChoice !== "off" : change.applied)
            visible: members.length > 0
            spacing: Tokens.pillSpacing

            Row {
                spacing: Tokens.pillSpacing
                height: Tokens.rowHeight
                Caption {
                    width: Tokens.popupWidth
                    height: parent.height
                    text: section.modelData.title
                    font.bold: true
                }
                Segment {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: section.modelData.group !== null && section.modelData.group !== "sign-in" && !windows.searching
                    text: section.allOn ? "Turn all off" : "Turn all on"
                    enabled: Preferences.installed && !agent.running
                    onClicked: section.allOn ? windows.run(["revert", "--group", section.modelData.group]) : windows.confirmFirst(["apply", "--group", section.modelData.group], section.offered.filter(change => change.confirm && !change.applied))
                }
            }
            Caption {
                visible: section.modelData.group === "sign-in"
                width: windows.width
                wrapMode: Text.Wrap
                color: Colors.textMuted
                text: "To match the theme, enable wallpaper and lock screen sync in Settings > Wallpaper."
            }
            Repeater {
                model: section.members
                delegate: Row {
                    id: changeRow
                    required property var modelData
                    // Windows can already match Aeos's value without a recorded change. Aeos
                    // only reverts what it recorded, so that row has nothing to turn off.
                    readonly property bool fromWindows: modelData.applied && !modelData.recorded
                    readonly property bool isCaps: modelData.change === "caps-escape"
                    spacing: Tokens.pillSpacing
                    height: Math.max(Tokens.rowHeight, changeLabel.implicitHeight, changeState.implicitHeight)
                    Caption {
                        id: changeLabel
                        width: Tokens.popupWidth * 2 / 3
                        height: parent.height
                        text: windows.label(changeRow.modelData)
                        wrapMode: Text.Wrap
                    }
                    Row {
                        visible: changeRow.isCaps
                        spacing: Tokens.pillSpacing
                        anchors.verticalCenter: parent.verticalCenter
                        Repeater {
                            model: [
                                {
                                    value: "off",
                                    label: "Off"
                                },
                                {
                                    value: "escape",
                                    label: "Escape"
                                },
                                {
                                    value: "ctrl",
                                    label: "Ctrl"
                                }
                            ]
                            delegate: Segment {
                                required property var modelData
                                selected: windows.capsChoice === modelData.value
                                text: modelData.label
                                enabled: Preferences.installed && !agent.running
                                onClicked: windows.setCaps(modelData.value)
                            }
                        }
                    }
                    Caption {
                        id: changeState
                        visible: !changeRow.isCaps
                        width: Tokens.popupWidth / 3
                        height: parent.height
                        text: changeRow.modelData.unavailable ?? (changeRow.fromWindows ? "Set in Windows" : changeRow.modelData.applied ? "On" : changeRow.modelData.recorded ? "Changed" : "Off")
                        color: Colors.textMuted
                        wrapMode: Text.Wrap
                    }
                    Segment {
                        anchors.verticalCenter: parent.verticalCenter
                        visible: !changeRow.fromWindows && !changeRow.isCaps && !changeRow.modelData.unavailable
                        text: changeRow.modelData.recorded ? (changeRow.modelData.applied ? "Turn off" : "Restore") : changeRow.modelData.change === "automatic-sign-in" ? "Set up" : "Turn on"
                        enabled: Preferences.installed && !agent.running
                        onClicked: {
                            const change = changeRow.modelData;
                            if (change.recorded)
                                windows.run(["revert", change.change]);
                            else if (change.change === "automatic-sign-in")
                                windows.run(["configure-sign-in"]);
                            else
                                windows.confirmFirst(["apply", change.change], change.confirm ? [change] : []);
                        }
                    }
                }
            }
            Caption {
                visible: section.modelData.group === "sign-in"
                width: windows.width
                wrapMode: Text.Wrap
                color: Colors.warning
                text: "Automatic sign-in gives anyone with this PC access to your account. Administrators can recover the saved password."
            }
            Segment {
                visible: section.modelData.group === "sign-in" && section.members.some(change => change.change === "sign-in-background" && change.unavailable)
                text: "Open Windows lock screen settings"
                onClicked: S.Shell.open("ms-settings:lockscreen")
            }
            Caption {
                visible: section.modelData.group === "theme-sync"
                width: windows.width
                wrapMode: Text.Wrap
                color: ThemeSync.message ? Colors.warning : Colors.textMuted
                text: ThemeSync.message || "Wallpaper and lock screen sync are in Settings > Wallpaper."
            }
        }
    }
    Segment {
        text: "Revert all"
        hint: "Restore every Windows setting Aeos changed"
        enabled: Preferences.installed && !agent.running
        onClicked: windows.run(["revert-all"])
    }
    Heading {
        visible: !windows.searching
        text: "Windows Settings"
    }
    Flow {
        visible: !windows.searching
        width: parent.width
        spacing: Tokens.pillSpacing
        Repeater {
            model: WindowsTools.settingsPages
            delegate: Segment {
                required property var modelData
                text: modelData.label
                onClicked: S.Shell.open(modelData.target)
            }
        }
    }
    Caption {
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.textMuted
        text: "Manage AI in Photos and Snipping Tool settings. Uninstall OneDrive from Installed apps."
    }
    Flow {
        width: parent.width
        spacing: Tokens.pillSpacing
        Repeater {
            model: WindowsTools.appsWithoutAiPolicy.concat([
                {
                    label: "Installed apps",
                    target: "ms-settings:appsfeatures"
                }
            ])
            delegate: Segment {
                required property var modelData
                text: modelData.label
                onClicked: S.Shell.open(modelData.target)
            }
        }
    }
}
