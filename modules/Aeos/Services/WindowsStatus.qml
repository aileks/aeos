import QtQuick
import Aeos.Settings
import Aeos.Theme

/** Windows and Tiling share the last status and any change still in progress. */
AgentProcess {
    timeoutMode: AgentProcess.Start
    property var changes: []
    property bool diagnosticDataOff: true
    property string error: ""
    signal settingsChanged

    function run(args: var): void {
        if (running || (!Preferences.installed && args[0] !== "status"))
            return;
        error = "";
        request(args);
    }

    onStartFailed: message => {
        running = false;
        error = message;
    }
    onExited: {
        const result = reply;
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
