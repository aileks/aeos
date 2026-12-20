import QtQuick
import waku.services as S
import Aeos.Settings

S.Process {
    id: root
    property var answer: null
    readonly property string status: !checked ? "Checking" : reachable ? "Running" : "Unavailable"
    property bool checked: false
    property string detail: ""
    /** Every action with id, category, action, keys, and default, from `aeosctl keys`. */
    property var actions: []
    /** Keys that remaps and optional changes take, with keys and action. */
    property var extras: []
    property string modifier: ""
    /** Why custom shortcuts are off, so the defaults are in use. */
    property string bindingError: ""
    property bool canRestart: false
    property bool reachable: false
    property string restartError: ""
    property bool reloadPending: false
    signal finished

    /** Reload returns the same shortcut list as a status check. */
    function reload(): void {
        if (!Preferences.installed)
            return;
        if (running) {
            reloadPending = true;
            return;
        }
        startQuery(["reload"]);
    }

    function check(verb = ""): void {
        if (verb && !Preferences.installed)
            return;
        if (running)
            return;
        startQuery(verb ? ["keys", verb] : ["keys"]);
    }

    function startQuery(args: var): void {
        answer = null;
        command = [Preferences.aeosctl].concat(args, ["--json"]);
        timeout.restart();
        running = true;
    }

    stdout: S.SplitParser {
        onRead: line => {
            try {
                root.answer = JSON.parse(line);
            } catch (e) {
                root.answer = null;
            }
        }
    }
    /** A missing executable can fail before the process emits exited. */
    readonly property Timer timeout: Timer {
        interval: 6000
        onTriggered: {
            root.running = false;
            root.complete(null);
        }
    }
    onExited: if (timeout.running) {
        timeout.stop();
        complete(answer);
    }

    function complete(reply: var): void {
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
            modifier = reply.modifier ?? "";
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
