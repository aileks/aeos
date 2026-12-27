pragma ComponentBehavior: Bound
import QtQuick
import Aeos.Ui
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import "../Settings/settings.js" as Settings
import "../Bar/layouts.js" as Layouts
import "windowsTools.js" as WindowsTools

Column {
    id: root
    spacing: Tokens.pillSpacing
    readonly property var tiling: Preferences.current.tiling
    readonly property string retired: Settings.retiredLayout(tiling)
    /** Rule being edited: its index, or -1 for a new one. Null when no rule is open. */
    property var editing: null
    property var draft: ({})
    required property WindowsStatus agent
    readonly property var changes: agent.changes
    readonly property bool snapDisabled: changes.some(change => change.change === "edge-arrange" && change.applied)
    readonly property var focusChanges: ["focus-follows-mouse", "focus-raise", "focus-delay"].map(name => changes.find(change => change.change === name)).filter(change => change && !change.unavailable)
    readonly property bool usesFloat: tiling.layout === "float" || WorkspaceState.monitors.some(monitor => monitor.workspaces.some(workspace => workspace.layout === "float"))
    readonly property bool draftValid: Settings.validRule(cleaned(draft))
    property string titleError: ""
    onDraftChanged: titleError = ""

    /** Drops empty matchers. Only workspace rules keep a workspace. */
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
        titleCheck.rule = null;
        draft = index < 0 ? {
            action: "float"
        } : Object.assign({}, tiling.rules[index]);
        editing = index;
    }

    /** The agent's regex engine accepts other patterns than JavaScript, so aeosctl checks them. */
    function saveRule(rule: var): void {
        if (!rule.title) {
            storeRule(rule);
            return;
        }
        titleError = "";
        titleCheck.rule = rule;
        titleCheck.request(["check-title", "--pattern=" + rule.title]);
    }

    function storeRule(rule: var): void {
        const saved = Preferences.change("tiling", {
            rules: Settings.withRule(tiling.rules, editing, rule)
        });
        if (saved)
            editing = null;
    }

    function describe(rule: var): string {
        const parts = Settings.matchers.filter(key => rule[key]).map(key => key + " " + rule[key]);
        const action = rule.action === "workspace" ? "workspace " + rule.workspace : rule.action;
        return parts.join(", ") + ": " + action;
    }

    AgentProcess {
        id: titleCheck
        /** The rule to save if its title pattern works. Null once the user cancels. */
        property var rule: null
        timeoutMode: AgentProcess.Start
        onStartFailed: message => {
            running = false;
            rule = null;
            root.titleError = message;
        }
        onExited: {
            const checked = rule;
            rule = null;
            if (!checked)
                return;
            if (reply?.ok)
                root.storeRule(checked);
            else
                root.titleError = reply?.error ?? "Couldn't check the title pattern.";
        }
    }

    Caption {
        visible: root.retired !== ""
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.warning
        text: "The " + root.retired + " layout was removed. The Main + Stack layout is used until you pick a layout."
    }
    Notice {
        text: WorkspaceState.error
    }
    SectionTitle {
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
    SaveNotice {
        settings: ["tiling.layout"]
    }
    Caption {
        visible: root.usesFloat && root.snapDisabled
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.warning
        text: "Window Snap is disabled. Enable it if you want Windows' default window management."
    }
    SectionTitle {
        text: "Spacing"
    }
    IntegerSetting {
        label: "Gap in pixels"
        value: root.tiling.gap
        minimum: 0
        maximum: 200
        onEdited: number => Preferences.change("tiling", {
                gap: number
            })
    }
    IntegerSetting {
        label: "Main + Stack main area in percent"
        value: Math.round(root.tiling.ratio * 100)
        minimum: 10
        maximum: 90
        onEdited: number => Preferences.change("tiling", {
                ratio: number / 100
            })
    }
    SaveNotice {
        settings: ["tiling.gap", "tiling.ratio"]
    }
    SectionTitle {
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
    Notice {
        visible: root.agent.error !== "" && Preferences.installed
        text: root.agent.error
    }
    Repeater {
        model: root.focusChanges
        delegate: Row {
            id: focusRow
            required property var modelData
            readonly property bool isDelay: modelData.change === "focus-delay"
            readonly property string verb: WindowsTools.verb(modelData)
            spacing: Tokens.pillSpacing
            height: Tokens.rowHeight
            Caption {
                width: Tokens.popupWidth * 2 / 3
                height: parent.height
                text: WindowsTools.label(focusRow.modelData.change, true)
            }
            FocusDelayField {
                visible: focusRow.isDelay
                agent: root.agent
                change: focusRow.modelData
            }
            Caption {
                visible: !focusRow.isDelay
                height: parent.height
                color: Colors.textMuted
                text: WindowsTools.state(focusRow.modelData, true)
            }
            Segment {
                visible: focusRow.verb !== ""
                anchors.verticalCenter: parent.verticalCenter
                text: WindowsTools.action(focusRow.modelData, true)
                enabled: Preferences.installed && !root.agent.running
                onClicked: root.agent.run([focusRow.verb, focusRow.modelData.change])
            }
        }
    }
    SectionTitle {
        text: "Window Rules"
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
            Notice {
                width: root.width
                text: root.titleError
            }
            Row {
                spacing: Tokens.pillSpacing
                Segment {
                    text: "Save rule"
                    enabled: root.draftValid && !titleCheck.running
                    onClicked: root.saveRule(root.cleaned(root.draft))
                }
                Segment {
                    text: "Cancel"
                    onClicked: {
                        titleCheck.rule = null;
                        root.editing = null;
                    }
                }
            }
        }
    }
    SaveNotice {
        settings: ["tiling.rules"]
    }
}
