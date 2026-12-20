import QtQuick
import waku.services as S

/** One aeosctl request at a time. Long Windows changes can limit just the startup wait. */
S.Process {
    id: root
    enum Timeout {
        NoTimeout,
        Start,
        Reply
    }
    property int timeoutMode: AgentProcess.NoTimeout
    property var reply: null
    signal startFailed(string message)
    signal answered(var result)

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
    onExited: if (requestTimeout.running) {
        requestTimeout.stop();
        if (timeoutMode === AgentProcess.Reply)
            answered(reply);
    }

    function request(args: var): void {
        reply = null;
        command = [Preferences.aeosctl].concat(args, ["--json"]);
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
