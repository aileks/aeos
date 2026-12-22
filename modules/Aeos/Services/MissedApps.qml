pragma Singleton
pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import "shortcuts.js" as Shortcuts

/** Remove once waku filters only names starting with "uninstall". */
QtObject {
    id: root
    property var apps: []
    property var found: []
    readonly property var folders: [S.Shell.env("APPDATA") + "\\Microsoft\\Windows\\Start Menu\\Programs", S.Shell.env("ProgramData") + "\\Microsoft\\Windows\\Start Menu\\Programs"]
    property int next: 0
    /** When the last scan finished, in milliseconds. */
    property double scannedAt: 0
    readonly property int rescanAfterMs: 5 * 60 * 1000

    function refresh(): void {
        if (scan.running || Date.now() - scannedAt < rescanAfterMs)
            return;
        found = [];
        next = 0;
        scanNext();
    }

    function scanNext(): void {
        if (next >= folders.length) {
            apps = Shortcuts.missedApps(found);
            scannedAt = Date.now();
            return;
        }
        scan.workingDirectory = folders[next];
        next += 1;
        scan.running = true;
    }

    /** Skips hidden shortcuts, as waku does. chcp makes dir print UTF-8. */
    readonly property S.Process scan: S.Process {
        command: ["cmd.exe", "/d", "/c", "chcp 65001>nul & dir /s /b /a:-d-h *uninstall*.lnk"]
        stdout: S.SplitParser {
            onRead: line => root.found = root.found.concat([line])
        }
        onExited: root.scanNext()
    }

    Component.onCompleted: refresh()
}
