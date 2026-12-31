import QtQuick
import Aeos.Settings

AgentProcess {
    timeoutMode: AgentProcess.Reply
    readonly property string status: !checked ? "Checking" : reachable ? "Running" : "Unavailable"
    property bool checked: false
    property string detail: ""
    /** Every action with id, category, action, keys, and default, from `aeosctl keys`. */
    property var actions: []
    /** Keys that remaps and optional changes take, with keys and action. */
    property var extras: []
    property string bindingError: ""
    property bool canRestart: false
    property bool reachable: false
    /** Setup stops the agent while it replaces files. */
    property bool isSetupRunning: false
    /** The supervisor restarts an agent that stopped, and shows its own pop-up. */
    property bool isSupervised: false
    property string restartError: ""
    property bool reloadPending: false
    signal finished

    function reload(): void {
        if (!Preferences.installed)
            return;
        if (running) {
            reloadPending = true;
            return;
        }
        request(["reload"]);
    }

    function check(verb = ""): void {
        if (verb && !Preferences.installed)
            return;
        if (running)
            return;
        request(verb ? ["keys", verb] : ["keys"]);
    }

    onAnswered: reply => {
        if (reloadPending) {
            reloadPending = false;
            reload();
            return;
        }
        if (command[2] === "restart" && !reply?.ok) {
            restartError = reply?.error ?? "Couldn't restart hotkeys.";
            Qt.callLater(check);
            return;
        }
        checked = true;
        reachable = reply?.ok === true;
        isSetupRunning = reply?.setupRunning === true;
        isSupervised = reply?.supervised === true;
        if (!reply?.ok) {
            detail = "Check the Aeos agent in Task Scheduler.";
            canRestart = false;
            actions = [];
            extras = [];
            bindingError = "";
        } else {
            if (JSON.stringify(actions) !== JSON.stringify(reply.actions))
                actions = reply.actions ?? [];
            if (JSON.stringify(extras) !== JSON.stringify(reply.extras))
                extras = reply.extras ?? [];
            bindingError = reply.bindingError ?? "";
            canRestart = reply.canRestart === true;
            detail = [reply.disabledReason, reply.hookError || restartError, reply.journalError, reply.commandError].filter(Boolean).join("\n");
            if (!reply.active && !detail)
                detail = "Hotkeys are disabled.";
        }
        restartError = "";
        finished();
    }
}
