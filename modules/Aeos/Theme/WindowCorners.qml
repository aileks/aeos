/**
 * Whether the agent's Square window corners change is on. Tokens squares Aeos's own corners to
 * match. Corners stay rounded until the agent answers, and when it can't be reached.
 */
pragma Singleton

import QtQuick
import waku.services as S
import Aeos.Settings

QtObject {
    id: root
    property bool square: false
    property bool loaded: false

    /** Takes the changes from an `aeosctl status` reply. */
    function update(changes: var): void {
        square = changes.some(change => change.change === "square-corners" && change.applied);
        loaded = true;
    }

    // The shell and agent start independently at sign-in.
    readonly property Timer retry: Timer {
        interval: 1000
        running: Preferences.installed && !root.loaded
        repeat: true
        onTriggered: {
            if (!root.status.running)
                root.status.running = true;
            interval = Math.min(interval * 2, 15000);
        }
    }

    readonly property S.Process status: S.Process {
        // A trial shell can be talking to an older installed agent.
        command: [Preferences.aeosctl, Preferences.installed ? "square-corners" : "status", "--json"]
        running: true
        stdout: S.SplitParser {
            onRead: line => {
                // Settings may have supplied a newer value while this request was running.
                if (root.loaded)
                    return;
                let reply;
                try {
                    reply = JSON.parse(line);
                } catch (e) {
                    return;
                }
                if (!reply?.ok)
                    return;
                if (typeof reply.square === "boolean") {
                    root.square = reply.square;
                    root.loaded = true;
                } else if (Array.isArray(reply.changes)) {
                    root.update(reply.changes);
                }
            }
        }
    }
}
