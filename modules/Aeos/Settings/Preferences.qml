pragma Singleton
import QtQuick
import waku.services as S
import "settings.js" as Settings

QtObject {
    id: root

    readonly property string folder: S.Shell.env("LOCALAPPDATA") + "/aeos"
    // waku 0.13.4's Shell.configHome ignores --config-home.
    readonly property string configHome: decodeURIComponent(Qt.resolvedUrl("../../../").toString().replace(/^file:\/\/\//, "").replace(/\/$/, ""))
    readonly property string aeosctl: S.Shell.env("ProgramFiles") + "/aeos/aeosctl.exe"
    readonly property bool installed: configHome.toLowerCase() === (S.Shell.env("LOCALAPPDATA") + "/Programs/aeos").replace(/\\/g, "/").toLowerCase()
    property var defaults: null
    property var current: defaults
    property var overrides: ({})
    property string error: ""
    property bool ready: false

    function accept(contents: string): void {
        try {
            const parsed = JSON.parse(contents);
            const next = Settings.resolve(defaults, parsed);
            overrides = parsed;
            current = next;
            error = "";
        } catch (e) {
            error = String(e);
            console.warn("Aeos settings:", error);
        }
        ready = true;
    }

    function save(changes: var): void {
        if (error || !ready)
            return;
        Settings.resolve(defaults, changes);
        user.setText(JSON.stringify(changes, null, 4));
    }

    function reset(): void {
        removeFile.running = true;
    }

    readonly property S.Process removeFile: S.Process {
        command: ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", "Remove-Item -LiteralPath (Join-Path $env:LOCALAPPDATA 'aeos/settings.json') -ErrorAction Stop"]
        onExited: (code, status) => {
            if (code === 0)
                root.accept("{}");
            else
                root.user.reload();
        }
    }

    readonly property S.FileView base: S.FileView {
        path: root.configHome + "/defaults.json"
        blockLoading: true
        onLoaded: root.defaults = JSON.parse(text())
    }
    readonly property S.FileView user: S.FileView {
        path: root.defaults ? root.folder + "/settings.json" : ""
        watchChanges: true
        printErrors: false
        atomicWrites: true
        onFileChanged: reload()
        onLoaded: root.accept(text())
        onSaved: reload()
        onSaveFailed: reason => console.warn("Cannot save Aeos settings:", reason)
        onLoadFailed: reason => {
            if (reason === S.FileViewError.FileNotFound)
                root.accept("{}");
            else {
                root.error = "Cannot read settings.json";
                console.warn(root.error, reason);
            }
        }
    }
}
