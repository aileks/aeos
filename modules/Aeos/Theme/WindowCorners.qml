/**
 * Whether the agent's Square window corners change is on. Tokens squares Aeos's own corners to
 * match. Corners stay rounded until the agent answers, and when it can't be reached.
 */
pragma Singleton

import QtQuick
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

    function check(): void {
        // A trial shell can be talking to an older installed agent.
        status.request([Preferences.installed ? "square-corners" : "status"]);
    }
    Component.onCompleted: check()

    // The shell and agent start independently at sign-in.
    readonly property Timer retry: Timer {
        interval: 1000
        running: Preferences.installed && !root.loaded
        repeat: true
        onTriggered: {
            if (!root.status.running)
                root.check();
            interval = Math.min(interval * 2, 15000);
        }
    }

    readonly property AgentProcess status: AgentProcess {
        onReplyChanged: {
            // Settings may have supplied a newer value while this request was running.
            if (root.loaded || !reply?.ok)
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
