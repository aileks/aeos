pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Ui
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import "../Settings/settings.js" as Settings
import "../Bar/layouts.js" as Layouts
import "windowsTools.js" as WindowsTools

// Settings > Tiling: the default layout, the gap, the main area, focus follows mouse, and window
// rules.
Column {
    id: root
    spacing: Tokens.pillSpacing
    readonly property var tiling: Preferences.current.tiling
    readonly property string retired: Settings.retiredLayout(tiling)
    // The rule being edited: its index, or -1 for a new one. Null when no rule is open.
    property var editing: null
    property var draft: ({})
    // The agent's Windows changes, as `aeosctl status` reports them.
    property var changes: []
    property string agentError: ""
    // The agent's edge-arrange change turns off Windows' Snap at screen edges.
    readonly property bool snapDisabled: changes.some(change => change.change === "edge-arrange" && change.applied)
    readonly property var focusChanges: ["focus-follows-mouse", "focus-raise", "focus-delay"].map(name => changes.find(change => change.change === name)).filter(change => change && !change.unavailable)
    readonly property bool usesFloat: tiling.layout === "float" || WorkspaceState.monitors.some(monitor => monitor.workspaces.some(workspace => workspace.layout === "float"))
    readonly property bool draftValid: Settings.validRule(cleaned(draft)) && titleError === ""
    readonly property string titleError: {
        try {
            new RegExp(draft.title ?? "");
            return "";
        } catch (e) {
            return "The title pattern isn't a valid regular expression.";
        }
    }

    component Heading: Caption {
        color: Colors.textMuted
        font.pixelSize: Tokens.smallFontPixelSize
        topPadding: Tokens.spacing
    }

    // Empty matchers are left out, and only workspace rules keep a workspace.
    function cleaned(rule: var): var {
        const result = {
            action: rule.action
        };
        for (const key of Settings.matchers) {
            const value = (rule[key] ?? "").trim();
            if (value)
                result[key] = value;
        }
        if (rule.action === "workspace")
            result.workspace = rule.workspace ?? 1;
        return result;
    }

    function edit(index: int): void {
        draft = index < 0 ? {
            action: "float"
        } : Object.assign({}, tiling.rules[index]);
        editing = index;
    }

    function saveRule(rule: var): void {
        Preferences.change("tiling", {
            rules: Settings.withRule(tiling.rules, editing, rule)
        });
        editing = null;
    }

    function describe(rule: var): string {
        const parts = Settings.matchers.filter(key => rule[key]).map(key => key + " " + rule[key]);
        const action = rule.action === "workspace" ? "workspace " + rule.workspace : rule.action;
        return parts.join(", ") + ": " + action;
    }

    // Asks the agent for its status, or makes a change and then asks again.
    function run(args: var): void {
        if (agent.running)
            return;
        agentError = "";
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
            const asked = command[1];
            if (!result?.ok) {
                // Without an agent there is nothing to change, so only a failed change shows.
                if (asked !== "status")
                    root.agentError = result?.error ?? "Agent unavailable";
                return;
            }
            if (result.changes)
                root.changes = result.changes;
            else
                root.run(["status"]);
        }
    }

    Caption {
        visible: root.retired !== ""
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.warning
        text: "The " + root.retired + " layout was removed. The Default layout is used until you pick a layout."
    }
    Caption {
        visible: WorkspaceState.error !== ""
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.error
        text: WorkspaceState.error
    }
    Heading {
        text: "Default Layout"
    }
    Row {
        spacing: Tokens.pillSpacing
        Repeater {
            model: Layouts.layouts
            delegate: Segment {
                required property var modelData
                text: modelData.name
                selected: root.tiling.layout === modelData.id
                onClicked: Preferences.change("tiling", {
                    layout: modelData.id
                })
            }
        }
    }
    Caption {
        visible: root.usesFloat && root.snapDisabled
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.warning
        text: "Window Snap is disabled. Enable it if you want Windows' default window management."
    }
    Caption {
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.textMuted
        text: "Each workspace keeps the layout you pick there with Mod+[ and Mod+]."
    }
    Heading {
        text: "Spacing"
    }
    Row {
        Caption {
            width: Tokens.popupWidth * 2 / 3
            height: Tokens.pillHeight
            text: "Gap in pixels"
        }
        EntryField {
            width: Tokens.popupWidth / 3
            text: String(root.tiling.gap)
            validator: IntValidator {
                bottom: 0
                top: 200
            }
            onEditingFinished: if (acceptableInput && Number(text) !== root.tiling.gap)
                Preferences.change("tiling", {
                    gap: Number(text)
                })
        }
    }
    Row {
        Caption {
            width: Tokens.popupWidth * 2 / 3
            height: Tokens.pillHeight
            text: "Main area in percent"
        }
        EntryField {
            width: Tokens.popupWidth / 3
            text: String(Math.round(root.tiling.ratio * 100))
            validator: IntValidator {
                bottom: 10
                top: 90
            }
            onEditingFinished: if (acceptableInput && Number(text) / 100 !== root.tiling.ratio)
                Preferences.change("tiling", {
                    ratio: Number(text) / 100
                })
        }
    }
    Heading {
        visible: root.focusChanges.length > 0
        text: "Focus Follows Mouse"
    }
    Caption {
        visible: root.focusChanges.length > 0 && !Preferences.installed
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.textMuted
        text: "Windows settings are read-only in development."
    }
    Caption {
        visible: root.agentError !== ""
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.error
        text: root.agentError
    }
    Repeater {
        model: root.focusChanges
        delegate: Row {
            id: focusRow
            required property var modelData
            readonly property bool isDelay: modelData.change === "focus-delay"
            // Windows already has Aeos's value, and Aeos only reverts what it recorded.
            readonly property bool fromWindows: modelData.applied && !modelData.recorded
            spacing: Tokens.pillSpacing
            height: Tokens.rowHeight
            Caption {
                width: Tokens.popupWidth * 2 / 3
                height: parent.height
                text: WindowsTools.label(focusRow.modelData.change, true)
            }
            EntryField {
                visible: focusRow.isDelay
                width: Tokens.popupWidth / 3
                anchors.verticalCenter: parent.verticalCenter
                text: String(focusRow.modelData.value ?? 0)
                enabled: Preferences.installed && !agent.running
                validator: IntValidator {
                    bottom: 0
                    top: WindowsTools.focusDelayMaxMs
                }
                onEditingFinished: if (acceptableInput && Number(text) !== focusRow.modelData.value)
                    root.run(["focus-delay", text])
            }
            Caption {
                visible: !focusRow.isDelay
                height: parent.height
                color: Colors.textMuted
                text: WindowsTools.state(focusRow.modelData, true)
            }
            Segment {
                visible: !focusRow.fromWindows && (!focusRow.isDelay || focusRow.modelData.recorded)
                anchors.verticalCenter: parent.verticalCenter
                text: WindowsTools.action(focusRow.modelData, true)
                enabled: Preferences.installed && !agent.running
                onClicked: root.run([focusRow.modelData.recorded ? "revert" : "apply", focusRow.modelData.change])
            }
        }
    }
    Caption {
        visible: root.focusChanges.length > 0
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.textMuted
        text: "The delay and raising apply only while focus follows mouse is enabled."
    }
    Heading {
        text: "Window Rules"
    }
    Caption {
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.textMuted
        text: "The first matching rule applies. Process and class match exactly, the title as a regular expression, ignoring case."
    }
    Repeater {
        model: root.tiling.rules
        delegate: Row {
            id: ruleRow
            required property var modelData
            required property int index
            spacing: Tokens.pillSpacing
            height: Tokens.rowHeight
            Caption {
                width: Tokens.popupWidth * 4 / 3
                height: parent.height
                text: root.describe(ruleRow.modelData)
            }
            Segment {
                anchors.verticalCenter: parent.verticalCenter
                text: "Edit"
                enabled: root.editing === null
                onClicked: root.edit(ruleRow.index)
            }
            Segment {
                anchors.verticalCenter: parent.verticalCenter
                text: "Delete"
                enabled: root.editing === null
                onClicked: Preferences.change("tiling", {
                    rules: Settings.withRule(root.tiling.rules, ruleRow.index, null)
                })
            }
        }
    }
    Segment {
        visible: root.editing === null
        text: "Add rule"
        onClicked: root.edit(-1)
    }
    // Made again for each rule, so the fields start from that rule.
    Loader {
        active: root.editing !== null
        sourceComponent: Column {
            spacing: Tokens.pillSpacing
            Repeater {
                model: [
                    {
                        key: "process",
                        label: "Process",
                        hint: "notepad.exe"
                    },
                    {
                        key: "class",
                        label: "Class",
                        hint: "Notepad"
                    },
                    {
                        key: "title",
                        label: "Title",
                        hint: "^Untitled"
                    }
                ]
                delegate: Row {
                    id: field
                    required property var modelData
                    Caption {
                        width: Tokens.popupWidth / 3
                        height: Tokens.pillHeight
                        text: field.modelData.label
                    }
                    EntryField {
                        width: Tokens.popupWidth
                        placeholderText: field.modelData.hint
                        Component.onCompleted: text = root.draft[field.modelData.key] ?? ""
                        onTextEdited: {
                            const next = Object.assign({}, root.draft);
                            next[field.modelData.key] = text;
                            root.draft = next;
                        }
                    }
                }
            }
            Row {
                spacing: Tokens.pillSpacing
                Caption {
                    width: Tokens.popupWidth / 3
                    height: Tokens.pillHeight
                    text: "Action"
                }
                Repeater {
                    model: [
                        {
                            value: "float",
                            label: "Float"
                        },
                        {
                            value: "ignore",
                            label: "Ignore"
                        },
                        {
                            value: "workspace",
                            label: "Workspace"
                        }
                    ]
                    delegate: Segment {
                        required property var modelData
                        text: modelData.label
                        selected: root.draft.action === modelData.value
                        onClicked: root.draft = Object.assign({}, root.draft, {
                            action: modelData.value
                        })
                    }
                }
            }
            Row {
                visible: root.draft.action === "workspace"
                spacing: Tokens.pillSpacing
                Caption {
                    width: Tokens.popupWidth / 3
                    height: Tokens.pillHeight
                    text: "Workspace"
                }
                Repeater {
                    model: 9
                    delegate: Segment {
                        required property int index
                        text: String(index + 1)
                        selected: (root.draft.workspace ?? 1) === index + 1
                        onClicked: root.draft = Object.assign({}, root.draft, {
                            workspace: index + 1
                        })
                    }
                }
            }
            Caption {
                visible: text !== ""
                width: root.width
                wrapMode: Text.Wrap
                color: Colors.error
                text: root.titleError
            }
            Row {
                spacing: Tokens.pillSpacing
                Segment {
                    text: "Save rule"
                    enabled: root.draftValid
                    onClicked: root.saveRule(root.cleaned(root.draft))
                }
                Segment {
                    text: "Cancel"
                    onClicked: root.editing = null
                }
            }
        }
    }
}
