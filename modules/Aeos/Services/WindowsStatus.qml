import QtQuick
import Aeos.Settings
import Aeos.Theme
import "../Overlays/windowsTools.js" as WindowsTools

AgentProcess {
    timeoutMode: AgentProcess.Start
    property var changes: []
    property bool diagnosticDataOff: true
    property string error: ""
    property string skipped: ""
    /** The request that failed because System Protection is off. */
    property var needsProtection: null
    property var afterProtection: null
    signal settingsChanged

    function run(args: var): void {
        if (running || (!Preferences.installed && args[0] !== "config"))
            return;
        error = "";
        skipped = "";
        if (args[0] !== "config")
            needsProtection = null;
        request(args);
    }

    /** Turns on System Protection, then repeats the request that needed it. */
    function enableProtection(): void {
        const next = needsProtection;
        run(["enable-system-protection"]);
        afterProtection = next;
    }

    onStartFailed: message => {
        running = false;
        error = [error, message].filter(Boolean).join("\n");
    }
    onExited: {
        const result = reply;
        const action = command[1];
        const omissions = result?.skipped?.map(entry => WindowsTools.label(entry.change, diagnosticDataOff) + ": " + entry.reason) ?? [];
        const next = command[1] === "enable-system-protection" ? afterProtection : null;
        if (next && result?.ok) {
            run(next);
            return;
        }
        if (command[1] === "revert-all" && WindowsTools.agentReverted(result))
            ThemeSync.stopWallpaperSync();
        const isGroupChange = command.includes("--group") || command[1] === "revert-all";
        if (command[1] !== "config" && (result?.ok || isGroupChange)) {
            Surfaces.notificationSettingsChanged();
            settingsChanged();
        }
        if (!result?.ok) {
            const failed = command.slice(1, -1);
            if (command[1] === "config") {
                changes = [];
            } else if (isGroupChange) {
                // Some changes may have succeeded. Keep the error while refreshing the rows.
                run(["config"]);
            }
            const reason = action === "revert-all" ? WindowsTools.revertFailure(result) : result?.error ?? "Agent unavailable";
            error = [error, reason].filter(Boolean).join("\n");
            // Keep this text in sync with restore.rs.
            if (failed[0] !== "config" && error.includes("System Protection is off"))
                needsProtection = failed;
        } else if (action === "config") {
            if (JSON.stringify(changes) !== JSON.stringify(result.changes))
                changes = result.changes;
            diagnosticDataOff = result.diagnosticDataOff;
            WindowCorners.update(changes);
        } else {
            if (command[1] === "apply")
                ThemeSync.send();
            run(["config"]);
        }
        if (omissions.length)
            skipped = "Skipped:\n" + omissions.join("\n");
    }
}
