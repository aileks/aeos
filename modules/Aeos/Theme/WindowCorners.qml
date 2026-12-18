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
    property var answer: null

    /** Takes the changes from an `aeosctl status` reply. */
    function update(changes: var): void {
        square = changes.some(change => change.change === "square-corners" && change.applied);
    }

    readonly property S.Process status: S.Process {
        command: [Preferences.aeosctl, "status", "--json"]
        running: true
        stdout: S.SplitParser {
            onRead: line => {
                try {
                    root.answer = JSON.parse(line);
                } catch (e) {
                    root.answer = null;
                }
            }
        }
        onExited: {
            if (root.answer?.ok)
                root.update(root.answer.changes);
            root.answer = null;
        }
    }
}
