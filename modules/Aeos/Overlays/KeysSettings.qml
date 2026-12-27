pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku.services as S
import Aeos.Ui
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import "../Settings/bindings.js" as Bindings
import "../Settings/settings.js" as Settings

Column {
    id: root
    required property HotkeyStatus keyList
    spacing: Tokens.pillSpacing
    readonly property var keys: Preferences.current.keys
    readonly property var shellActions: Preferences.current.shellActions
    readonly property var actions: Bindings.withNames(keyList.actions, shellActions)
    property string category: "windows"
    property string query: ""
    readonly property var shown: Bindings.rows(actions, category, query)
    property var recording: null
    /** Recorded shortcut that replaces one of Windows' own, waiting for the user to confirm. */
    property var confirming: null
    property string failure: ""
    property var adding: null

    function isActionRemoved(action: var): bool {
        return !!action.name && !Object.prototype.hasOwnProperty.call(shellActions, action.id);
    }
    function saveBindings(action: var, bindings: var): void {
        if (isActionRemoved(action))
            return;
        failure = "";
        Preferences.change("keys", {
            bindings: bindings
        });
    }
    function setShortcut(action: var, shortcut: var): void {
        saveBindings(action, Bindings.withShortcut(keys.bindings, action, shortcut));
    }

    function record(action: var): void {
        if (recorder.running)
            return;
        failure = "";
        confirming = null;
        recording = action;
        recorder.request(["keys", "record", action.id]);
    }

    function recorded(reply: var): void {
        const action = recording;
        recording = null;
        if (reply?.canceled || isActionRemoved(action))
            return;
        if (!reply?.ok) {
            failure = reply?.error ?? "Couldn't record a shortcut.";
            return;
        }
        if (reply.replaces) {
            confirming = {
                action: action,
                keys: reply.keys,
                replaces: reply.replaces
            };
            return;
        }
        setShortcut(action, reply.keys);
    }

    function chooseModifier(modifier: string): void {
        if (modifier === keys.modifier || modifierCheck.running)
            return;
        failure = "";
        // The agent checked this shortcut with the earlier modifier.
        confirming = null;
        modifierCheck.choice = modifier;
        modifierCheck.request(["keys", "check-modifier", modifier]);
    }

    /** Saves apps and commands, and drops a removed one's shortcut. */
    function saveShellActions(next: var, removed: string): bool {
        return Preferences.update(previous => {
            const overrides = Object.assign({}, previous, {
                shellActions: next
            });
            if (removed)
                overrides.keys = Object.assign({}, overrides.keys, {
                    bindings: Bindings.withoutOverride(keys.bindings, removed)
                });
            return overrides;
        }, "shellActions");
    }

    function addShellAction(): void {
        const next = Object.assign({}, shellActions);
        const taken = keyList.actions.map(action => action.id).concat(Object.keys(shellActions));
        next[Settings.shellActionId(adding.name, taken)] = {
            name: adding.name.trim(),
            type: adding.type,
            target: adding.target.trim()
        };
        if (saveShellActions(next, ""))
            adding = null;
    }

    /** Drops an override, unless the default shortcut now belongs to another action. */
    function resetShortcut(action: var): void {
        const owner = Bindings.usedBy(actions.concat(keyList.extras), action.default, action.id);
        if (owner) {
            failure = action.default + " is used by " + (owner.name ?? owner.action) + ".";
            return;
        }
        saveBindings(action, Bindings.withoutOverride(keys.bindings, action.id));
    }

    function removeShellAction(id: string): void {
        const next = Object.assign({}, shellActions);
        delete next[id];
        if (confirming?.action.id === id)
            confirming = null;
        saveShellActions(next, id);
    }

    onShellActionsChanged: if (confirming && isActionRemoved(confirming.action))
        confirming = null
    AgentProcess {
        id: recorder
        timeoutMode: AgentProcess.Start
        onStartFailed: message => {
            running = false;
            root.recording = null;
            root.failure = message;
        }
        onExited: root.recorded(reply)
    }
    AgentProcess {
        id: modifierCheck
        property string choice: ""
        timeoutMode: AgentProcess.Start
        onStartFailed: message => {
            running = false;
            root.failure = message;
        }
        onExited: {
            // If the agent is offline, it will check the modifier when it loads settings.
            if (reply && !reply.ok) {
                root.failure = "Can't use " + choice + ": " + reply.error;
                return;
            }
            Preferences.change("keys", {
                modifier: choice
            });
        }
    }

    /** Creates only the rows on screen. Every built-in category fits without scrolling. */
    component Rows: ListView {
        width: parent.width
        height: Math.min(count * (Tokens.rowHeight + spacing) - spacing, 2 * Tokens.overlayHeight)
        visible: count > 0
        readonly property real rowWidth: width - (interactive ? Tokens.spacing : 0)
        spacing: Tokens.pillSpacing
        interactive: contentHeight > height
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar {}
    }

    Row {
        spacing: Tokens.spacing
        height: Tokens.rowHeight
        Caption {
            height: parent.height
            text: "Agent"
        }
        Caption {
            height: parent.height
            text: "● " + root.keyList.status
            color: !root.keyList.checked ? Colors.textMuted : root.keyList.reachable ? Colors.success : Colors.error
        }
        Segment {
            anchors.verticalCenter: parent.verticalCenter
            text: "Restart hotkeys"
            enabled: Preferences.installed && root.keyList.canRestart && !root.keyList.running
            onClicked: root.keyList.check("restart")
        }
    }
    Caption {
        visible: text !== ""
        text: root.keyList.detail
        color: Colors.warning
        width: parent.width
        wrapMode: Text.Wrap
    }
    Notice {
        text: root.keyList.bindingError
    }
    Caption {
        text: "Win+Ctrl+Alt+Backspace disables hotkeys until your next sign-in."
        color: Colors.textMuted
        width: parent.width
        wrapMode: Text.Wrap
    }
    SectionTitle {
        text: "Modifier"
    }
    Row {
        spacing: Tokens.pillSpacing
        Repeater {
            model: [
                {
                    value: "win",
                    label: "Win"
                },
                {
                    value: "alt",
                    label: "Alt"
                },
                {
                    value: "ctrl + alt",
                    label: "Ctrl+Alt"
                }
            ]
            delegate: Segment {
                required property var modelData
                text: modelData.label
                selected: root.keys.modifier === modelData.value
                enabled: !modifierCheck.running
                onClicked: root.chooseModifier(modelData.value)
            }
        }
    }
    SaveNotice {
        settings: ["keys.modifier"]
    }
    SectionTitle {
        text: "Shortcuts"
    }
    EntryField {
        width: Tokens.popupWidth
        placeholderText: "Search shortcuts"
        onTextEdited: root.query = text
    }
    Row {
        visible: root.query.trim() === ""
        spacing: Tokens.pillSpacing
        Repeater {
            model: Bindings.categories
            delegate: Segment {
                required property var modelData
                text: modelData.name
                selected: root.category === modelData.id
                onClicked: root.category = modelData.id
            }
        }
    }
    Notice {
        text: root.failure
    }
    SaveNotice {
        settings: ["keys.bindings"]
    }
    Caption {
        visible: root.recording !== null
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.accent
        text: "Press the new shortcut for \"" + (root.recording?.name ?? root.recording?.action ?? "") + "\". Esc cancels."
    }
    ConfirmationBox {
        visible: root.confirming !== null
        message: (root.confirming?.keys ?? "") + " " + (root.confirming?.replaces ?? "") + " in Windows. Use it here instead?"
        action: "Replace"
        onCanceled: root.confirming = null
        onConfirmed: {
            const choice = root.confirming;
            root.confirming = null;
            root.setShortcut(choice.action, choice.keys);
        }
    }
    Caption {
        visible: root.keyList.checked && root.actions.length === 0
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.textMuted
        text: "The agent lists shortcuts once it is running."
    }
    Rows {
        id: actionRows
        model: root.shown
        delegate: Item {
            id: actionRow
            required property var modelData
            readonly property bool overridden: Object.prototype.hasOwnProperty.call(root.keys.bindings, modelData.id)
            width: actionRows.rowWidth
            height: Tokens.rowHeight
            Row {
                width: Math.max(0, parent.width - actionButtons.width - Tokens.pillSpacing)
                height: parent.height
                spacing: Tokens.pillSpacing
                Caption {
                    id: actionName
                    width: Math.min(Tokens.popupWidth * 2 / 3, Math.max(0, parent.width - parent.spacing) / 2)
                    height: parent.height
                    text: actionRow.modelData.name ?? actionRow.modelData.action
                }
                Caption {
                    id: actionKeys
                    width: Math.min(Tokens.popupWidth / 2, Math.max(0, parent.width - actionName.width - parent.spacing))
                    height: parent.height
                    text: actionRow.modelData.keys ?? "Disabled"
                    color: actionRow.modelData.keys ? Colors.text : Colors.textMuted
                }
                Caption {
                    width: Math.max(0, parent.width - actionName.width - actionKeys.width - 2 * parent.spacing)
                    height: parent.height
                    color: Colors.textMuted
                    text: root.query.trim() ? Bindings.categoryName(actionRow.modelData.category) : ""
                }
            }
            Row {
                id: actionButtons
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                spacing: Tokens.pillSpacing
                Segment {
                    text: "Change"
                    enabled: root.keyList.reachable && !recorder.running
                    onClicked: root.record(actionRow.modelData)
                }
                Segment {
                    text: "Clear"
                    visible: !!actionRow.modelData.keys
                    enabled: !recorder.running
                    onClicked: root.setShortcut(actionRow.modelData, null)
                }
                Segment {
                    text: "Reset"
                    hint: "Default " + (actionRow.modelData.default || "Disabled")
                    visible: actionRow.overridden
                    enabled: !recorder.running
                    onClicked: root.resetShortcut(actionRow.modelData)
                }
            }
        }
    }
    Repeater {
        model: root.query.trim() ? root.keyList.extras.filter(entry => Bindings.matches(entry, root.query)) : root.category === "panels" ? root.keyList.extras : []
        delegate: Row {
            id: extraRow
            required property var modelData
            spacing: Tokens.pillSpacing
            height: Tokens.rowHeight
            Caption {
                width: Tokens.popupWidth * 2 / 3
                height: parent.height
                text: extraRow.modelData.action
            }
            Caption {
                width: Tokens.popupWidth / 2
                height: parent.height
                text: extraRow.modelData.keys
            }
            Caption {
                height: parent.height
                color: Colors.textMuted
                text: "Set in Settings > Windows"
            }
        }
    }
    Column {
        visible: root.query.trim() === "" && root.category === "apps"
        width: parent.width
        spacing: Tokens.pillSpacing
        SectionTitle {
            text: "Apps and Commands"
        }
        Rows {
            id: shellRows
            model: Object.keys(root.shellActions)
            delegate: Row {
                id: shellRow
                width: shellRows.rowWidth
                required property string modelData
                readonly property var action: root.shellActions[modelData]
                spacing: Tokens.pillSpacing
                height: Tokens.rowHeight
                Caption {
                    id: commandName
                    width: Math.min(parent.width / 2, Tokens.popupWidth * 2 / 3)
                    height: parent.height
                    text: shellRow.action.name
                }
                Caption {
                    width: Math.max(0, parent.width - commandName.width - deleteButton.width - 2 * parent.spacing)
                    height: parent.height
                    color: Colors.textMuted
                    text: (shellRow.action.type === "app" ? "App " : "Command ") + shellRow.action.target
                }
                Segment {
                    id: deleteButton
                    anchors.verticalCenter: parent.verticalCenter
                    text: "Delete"
                    onClicked: root.removeShellAction(shellRow.modelData)
                }
            }
        }
        Segment {
            visible: root.adding === null
            text: "Add app or command"
            onClicked: root.adding = {
                name: "",
                type: "app",
                target: ""
            }
        }
        Loader {
            active: root.adding !== null
            width: parent.width
            sourceComponent: Column {
                spacing: Tokens.pillSpacing
                property string appQuery: ""
                readonly property var apps: root.adding?.type === "app" && appQuery.trim() && S.AppsService.ready ? S.AppsService.search(appQuery).slice(0, 6) : []
                Row {
                    spacing: Tokens.pillSpacing
                    Repeater {
                        model: [
                            {
                                value: "app",
                                label: "App"
                            },
                            {
                                value: "command",
                                label: "Command"
                            }
                        ]
                        delegate: Segment {
                            required property var modelData
                            text: modelData.label
                            selected: root.adding?.type === modelData.value
                            onClicked: root.adding = {
                                name: "",
                                type: modelData.value,
                                target: ""
                            }
                        }
                    }
                }
                EntryField {
                    visible: root.adding?.type === "app"
                    width: Tokens.popupWidth
                    placeholderText: "Search apps"
                    onTextEdited: parent.appQuery = text
                    onAccepted: {
                        const apps = parent.apps;
                        const app = apps.find(entry => entry.id === root.adding?.target) ?? apps[0];
                        if (!app)
                            return;
                        root.adding = Object.assign({}, root.adding, {
                            name: app.name,
                            target: app.id
                        });
                        root.addShellAction();
                    }
                }
                Repeater {
                    model: parent.apps
                    delegate: Segment {
                        required property var modelData
                        width: Tokens.popupWidth
                        flat: true
                        alignment: Qt.AlignLeft
                        text: modelData.name
                        selected: root.adding?.target === modelData.id
                        onClicked: root.adding = Object.assign({}, root.adding, {
                            name: modelData.name,
                            target: modelData.id
                        })
                    }
                }
                EntryField {
                    visible: root.adding?.type === "command"
                    width: Tokens.popupWidth
                    placeholderText: "Name"
                    onTextEdited: root.adding = Object.assign({}, root.adding, {
                        name: text
                    })
                }
                EntryField {
                    visible: root.adding?.type === "command"
                    width: Tokens.popupWidth * 4 / 3
                    placeholderText: "Command line"
                    onTextEdited: root.adding = Object.assign({}, root.adding, {
                        target: text
                    })
                }
                Row {
                    spacing: Tokens.pillSpacing
                    Segment {
                        text: "Add"
                        enabled: !!root.adding?.name.trim() && !!root.adding?.target.trim()
                        onClicked: root.addShellAction()
                    }
                    Segment {
                        text: "Cancel"
                        onClicked: root.adding = null
                    }
                }
            }
        }
    }
    SaveNotice {
        settings: ["shellActions"]
    }
}
