pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Settings
import Aeos.Services
import Aeos.Ui
import "../Settings/settings.js" as Settings
import "windowsTools.js" as WindowsTools

/** Settings > Windows: changes Aeos makes to Windows, by category, with a search across them. */
Column {
    id: windows
    spacing: Tokens.pillSpacing
    /** Errors show at the top of the page, so the page asks to scroll there. */
    signal scrollToTop
    property string category: "required"
    property string query: ""
    readonly property bool searching: query.trim() !== ""

    /** A null group holds the changes every installation makes. */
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
    /** Windows turns diagnostic data fully off only on Enterprise and Education. */
    property bool diagnosticDataOff: true
    /** A removal request waiting for the user to confirm. */
    property var confirming: null
    /** A removed app the agent couldn't register again, so the Store must bring it back. */
    property string storeChange: ""
    /** Aeos takes Windows' own Win keys only with Win as the keys modifier. */
    readonly property bool winModifier: Preferences.current?.keys.modifier === "win"
    property string failure: ""
    /** Caps Lock is two exclusive agent changes, shown here as one choice. */
    readonly property string capsChoice: changes.some(c => c.change === "caps-ctrl" && c.applied) ? "ctrl" : changes.some(c => c.change === "caps-escape" && c.applied) ? "escape" : "off"

    function setCaps(choice: string): void {
        if (choice === "off")
            run(["revert", capsChoice === "ctrl" ? "caps-ctrl" : "caps-escape"]);
        else
            run(["apply", choice === "ctrl" ? "caps-ctrl" : "caps-escape"]);
    }

    function scope(change: var): string {
        return change.allAccounts && change.change !== "automatic-sign-in" ? "All accounts" : "";
    }

    function matches(change: var): bool {
        return Settings.matchesSearch(query, [WindowsTools.label(change.change, diagnosticDataOff), scope(change)]);
    }

    /**
     * Removals run only after the user confirms them here. The agent removes only the changes named,
     * so one that became available while the prompt was open stays.
     */
    function confirmFirst(args: var, removals: var): void {
        if (removals.length === 0) {
            run(args);
            return;
        }
        confirming = {
            args: args.concat(["--confirm-removal=" + removals.map(change => change.change).join(",")]),
            names: removals.map(change => WindowsTools.label(change.change, diagnosticDataOff))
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
            if (command[1] === "revert-all")
                ThemeSync.stopWallpaperSync();
            if (!result?.ok) {
                windows.failure = result?.error ?? "Agent unavailable";
                windows.scrollToTop();
                if (command[1] !== "status" && (command.includes("--group") || command[1] === "revert-all")) {
                    command = [Preferences.aeosctl, "status", "--json"];
                    running = true;
                }
                return;
            }
            windows.storeChange = "";
            if (result.changes) {
                Surfaces.notificationSettingsChanged();
                windows.changes = result.changes;
                windows.diagnosticDataOff = result.diagnosticDataOff;
                WindowCorners.update(result.changes);
            } else {
                // A Theme Sync change just turned on takes the theme's colors.
                ThemeSync.send();
                windows.run(["status"]);
            }
        }
    }

    SectionTitle {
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
        visible: windows.searching && !windows.changes.some(change => windows.matches(change))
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
            /** A search shows matches from every category, under their category's title. */
            readonly property var members: windows.searching ? inGroup.filter(change => windows.matches(change)) : windows.category === (section.modelData.group ?? "required") ? inGroup : []
            readonly property var offered: inGroup.filter(change => !change.unavailable)
            /** Apply all leaves out changes the group doesn't turn on, such as raising on focus. */
            readonly property bool allOn: offered.filter(change => change.inGroupDefault !== false).every(change => change.change === "caps-escape" ? windows.capsChoice !== "off" : change.applied)
            visible: members.length > 0
            spacing: Tokens.pillSpacing
            bottomPadding: Tokens.spacing

            Row {
                width: windows.width
                spacing: Tokens.pillSpacing
                height: Tokens.rowHeight
                Caption {
                    width: parent.width - groupAction.width - parent.spacing
                    height: parent.height
                    text: section.modelData.title
                    font.bold: true
                }
                Segment {
                    id: groupAction
                    anchors.verticalCenter: parent.verticalCenter
                    visible: section.modelData.group !== null && section.modelData.group !== "sign-in" && !windows.searching
                    text: section.allOn ? "Restore all" : "Apply all"
                    enabled: Preferences.installed && !agent.running
                    onClicked: section.allOn ? windows.run(["revert", "--group", section.modelData.group]) : windows.confirmFirst(["apply", "--group", section.modelData.group], section.offered.filter(change => change.confirm && !change.applied))
                }
            }
            Caption {
                visible: section.modelData.group === "panels" && text !== ""
                width: windows.width
                wrapMode: Text.Wrap
                color: Colors.error
                text: Surfaces.notificationWarning
            }
            Repeater {
                model: section.members
                delegate: Column {
                    id: changeEntry
                    required property var modelData
                    width: windows.width
                    spacing: Tokens.pillSpacing

                    Row {
                        id: changeRow
                        readonly property var modelData: changeEntry.modelData
                        /**
                         * Windows can already match Aeos's value without a recorded change. Aeos
                         * only reverts what it recorded, so that row has nothing to turn off.
                         */
                        readonly property bool fromWindows: modelData.applied && !modelData.recorded
                        readonly property bool isCaps: modelData.change === "caps-escape"
                        readonly property bool isDelay: modelData.change === "focus-delay"
                        width: windows.width
                        spacing: Tokens.pillSpacing
                        height: Math.max(Tokens.rowHeight, changeLabel.implicitHeight, changeState.implicitHeight)
                        Caption {
                            id: changeLabel
                            width: Math.max(0, changeRow.width - controls.width - changeRow.spacing)
                            height: parent.height
                            text: WindowsTools.label(changeRow.modelData.change, windows.diagnosticDataOff)
                            elide: Text.ElideNone
                            wrapMode: Text.Wrap
                        }
                        Row {
                            id: controls
                            spacing: Tokens.spacing
                            anchors.verticalCenter: parent.verticalCenter
                            Row {
                                visible: changeRow.isCaps
                                spacing: Tokens.pillSpacing
                                anchors.verticalCenter: parent.verticalCenter
                                Repeater {
                                    model: [
                                        {
                                            value: "off",
                                            label: "Default"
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
                                visible: text !== ""
                                anchors.verticalCenter: parent.verticalCenter
                                text: windows.scope(changeRow.modelData)
                                color: Colors.textMuted
                                font.pixelSize: Tokens.smallFontPixelSize
                            }
                            EntryField {
                                visible: changeRow.isDelay
                                width: Tokens.popupWidth / 3
                                anchors.verticalCenter: parent.verticalCenter
                                text: String(changeRow.modelData.value ?? 0)
                                enabled: Preferences.installed && !agent.running
                                validator: IntValidator {
                                    bottom: 0
                                    top: WindowsTools.focusDelayMaxMs
                                }
                                onEditingFinished: if (acceptableInput && Number(text) !== changeRow.modelData.value)
                                    windows.run(["focus-delay", text])
                            }
                            Caption {
                                id: changeState
                                visible: !changeRow.isCaps && !changeRow.isDelay
                                width: Math.min(implicitWidth, changeRow.width / 3)
                                anchors.verticalCenter: parent.verticalCenter
                                text: WindowsTools.state(changeRow.modelData, windows.diagnosticDataOff)
                                color: Colors.textMuted
                                elide: Text.ElideNone
                                wrapMode: Text.Wrap
                            }
                            Segment {
                                anchors.verticalCenter: parent.verticalCenter
                                visible: !changeRow.fromWindows && !changeRow.isCaps && !changeRow.modelData.unavailable && (!changeRow.isDelay || changeRow.modelData.recorded)
                                text: WindowsTools.action(changeRow.modelData, windows.diagnosticDataOff)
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
                        visible: changeEntry.modelData.change === "automatic-sign-in"
                        width: parent.width
                        wrapMode: Text.Wrap
                        color: Colors.warning
                        text: "Automatic sign-in gives anyone with this PC access to your account. Administrators can recover the saved password."
                    }
                    Segment {
                        visible: changeEntry.modelData.change === "sign-in-background" && changeEntry.modelData.unavailable
                        text: "Open Windows lock screen settings"
                        onClicked: S.Shell.open("ms-settings:lockscreen")
                    }
                }
            }
            Caption {
                visible: section.modelData.group === "theme-sync" && text !== ""
                width: windows.width
                wrapMode: Text.Wrap
                color: Colors.warning
                text: ThemeSync.message
            }
        }
    }
    Segment {
        text: "Revert all"
        hint: "Restore every Windows setting Aeos changed"
        enabled: Preferences.installed && !agent.running
        onClicked: windows.run(["revert-all"])
    }
    SectionTitle {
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
