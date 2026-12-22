import QtQuick
import Aeos.Settings
import Aeos.Theme
import "../Overlays/windowsTools.js" as WindowsTools

AgentProcess {
    timeoutMode: AgentProcess.Start
    property var changes: []
    property bool diagnosticDataOff: true
    property string error: ""
    signal settingsChanged

    function run(args: var): void {
        if (running || (!Preferences.installed && args[0] !== "config"))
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
        if (command[1] === "revert-all" && WindowsTools.agentReverted(result))
            ThemeSync.stopWallpaperSync();
        const isGroupChange = command.includes("--group") || command[1] === "revert-all";
        if (command[1] !== "config" && (result?.ok || isGroupChange)) {
            Surfaces.notificationSettingsChanged();
            settingsChanged();
        }
        if (!result?.ok) {
            if (command[1] === "config") {
                changes = [];
            } else if (isGroupChange) {
                // Some changes may have succeeded. Keep the error while refreshing the rows.
                run(["config"]);
            }
            error = result?.error ?? "Agent unavailable";
            return;
        }
        if (command[1] === "config") {
            if (JSON.stringify(changes) !== JSON.stringify(result.changes))
                changes = result.changes;
            diagnosticDataOff = result.diagnosticDataOff;
            WindowCorners.update(changes);
        } else {
            if (command[1] === "apply")
                ThemeSync.send();
            run(["config"]);
        }
    }
}
