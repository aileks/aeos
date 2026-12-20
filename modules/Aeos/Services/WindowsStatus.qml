import QtQuick
import waku.services as S
import Aeos.Settings
import Aeos.Theme

/** Windows and Tiling share the last status and any change still in progress. */
S.Process {
    id: root
    property var changes: []
    property bool diagnosticDataOff: true
    property string error: ""
    property var answer: null
    signal settingsChanged

    function run(args: var): void {
        if (running || (!Preferences.installed && args[0] !== "status"))
            return;
        error = "";
        answer = null;
        command = [Preferences.aeosctl].concat(args, ["--json"]);
        startTimeout.restart();
        running = true;
    }

    // A missing executable can fail without emitting exited. Changes can take minutes.
    readonly property Timer startTimeout: Timer {
        interval: 6000
        onTriggered: {
            root.running = false;
            root.error = "Couldn't start aeosctl. Check your Aeos installation and try again.";
        }
    }
    onStarted: startTimeout.stop()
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
        startTimeout.stop();
        const result = answer;
        answer = null;
        if (command[1] === "revert-all")
            ThemeSync.stopWallpaperSync();
        const isGroupChange = command.includes("--group") || command[1] === "revert-all";
        if (command[1] !== "status" && (result?.ok || isGroupChange)) {
            Surfaces.notificationSettingsChanged();
            settingsChanged();
        }
        if (!result?.ok) {
            if (command[1] === "status") {
                changes = [];
            } else if (isGroupChange) {
                // Some changes may have succeeded. Keep the error while refreshing the rows.
                run(["status"]);
            }
            error = result?.error ?? "Agent unavailable";
            return;
        }
        if (command[1] === "status") {
            if (JSON.stringify(changes) !== JSON.stringify(result.changes))
                changes = result.changes;
            diagnosticDataOff = result.diagnosticDataOff;
            WindowCorners.update(changes);
        } else {
            // A Theme Sync change just turned on takes the theme's colors.
            if (command[1] === "apply")
                ThemeSync.send();
            run(["status"]);
        }
    }
}
