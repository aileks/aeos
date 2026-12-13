import QtQuick
import waku.services as S
import Aeos.Settings

S.Process {
    id: root
    property var answer: null
    property string message: ""
    property var bindings: []
    property bool canRestart: false
    property bool reachable: false
    signal finished

    function check(verb = ""): void {
        if (running || (verb && !Preferences.installed))
            return;
        answer = null;
        message = "Checking agent status...";
        command = verb ? [Preferences.aeosctl, "keys", verb, "--json"] : [Preferences.aeosctl, "keys", "--json"];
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
    // A missing executable can fail before the process emits exited.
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
        reachable = reply?.ok === true;
        if (!reply?.ok) {
            message = command[2] === "restart" && reply?.error ? reply.error : "The Aeos agent didn't answer. Check the Aeos agent task in Task Scheduler.";
            if (command[2] !== "restart") {
                canRestart = false;
                bindings = [];
            }
        } else {
            bindings = reply.bindings;
            canRestart = reply.canRestart === true;
            const modifier = ({
                    "win": "Win",
                    "alt": "Alt",
                    "ctrl + alt": "Ctrl+Alt"
                })[reply.modifier];
            const status = reply.active ? (command[2] === "restart" ? "Hotkeys restarted" : "Hotkeys active") : "Hotkeys inactive";
            message = ["Agent running. " + status + ". Modifier is " + modifier + ".", reply.disabledReason, reply.hookError, reply.commandError].filter(Boolean).join("\n");
        }
        finished();
    }
}
