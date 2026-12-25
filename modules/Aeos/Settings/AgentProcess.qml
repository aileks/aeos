import QtQuick
import waku.services as S

/** One request to aeosctl, or another Aeos program, at a time. Long Windows changes can limit just the startup wait. */
S.Process {
    id: root
    enum Timeout {
        NoTimeout,
        Start,
        Reply
    }
    property string program: Preferences.aeosctl
    property int timeoutMode: AgentProcess.NoTimeout
    property var reply: null
    signal startFailed(string message)
    signal answered(var result)
    /** The last failure in the shell's log. Repeated checks fail the same way while the agent is down. */
    property string loggedFailure: ""
    function logFailure(): void {
        const name = program.split(/[\\/]/).pop().replace(/\.exe$/, "") + " " + command[1];
        // Errors about shortcuts can name the user's apps.
        const reason = command[1] === "keys" ? "" : ": " + (reply?.error ?? "no answer");
        const failure = reply?.ok || reply?.canceled ? "" : name + " failed" + reason;
        if (failure && failure !== loggedFailure)
            console.warn(failure);
        loggedFailure = failure;
    }

    // A missing executable can fail without emitting exited.
    readonly property Timer requestTimeout: Timer {
        interval: 6000
        onTriggered: {
            if (root.timeoutMode === AgentProcess.Start) {
                root.startFailed("Couldn't start aeosctl. Check your Aeos installation and try again.");
                return;
            }
            root.running = false;
            root.answered(null);
        }
    }

    onStarted: if (timeoutMode === AgentProcess.Start)
        requestTimeout.stop()
    onExited: {
        logFailure();
        if (!requestTimeout.running)
            return;
        requestTimeout.stop();
        if (timeoutMode === AgentProcess.Reply)
            answered(reply);
    }

    function request(args: var): void {
        reply = null;
        command = [program].concat(args, ["--json"]);
        if (timeoutMode !== AgentProcess.NoTimeout)
            requestTimeout.restart();
        running = true;
    }

    stdout: S.SplitParser {
        onRead: line => {
            try {
                root.reply = JSON.parse(line);
            } catch (e) {
                root.reply = null;
            }
        }
    }
}
