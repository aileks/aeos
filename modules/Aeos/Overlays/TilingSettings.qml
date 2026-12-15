pragma ComponentBehavior: Bound
import QtQuick
import Aeos.Ui
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import "../Settings/settings.js" as Settings
import "../Bar/layouts.js" as Layouts

// Settings > Tiling: the default layout, the gap, the main area, and window rules.
Column {
    id: root
    spacing: Tokens.pillSpacing
    readonly property var tiling: Preferences.current.tiling
    readonly property string retired: Settings.retiredLayout(tiling)
    // The rule being edited: its index, or -1 for a new one. Null when no rule is open.
    property var editing: null
    property var draft: ({})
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
