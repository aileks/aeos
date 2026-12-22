pragma Singleton
import QtQuick
import waku
import waku.services as S
import "settings.js" as Settings
import "formats.js" as Formats

QtObject {
    id: root

    // waku 0.13.4's Shell.configHome ignores --config-home.
    readonly property string configHome: decodeURIComponent(Qt.resolvedUrl("../../../").toString().replace(/^file:\/\/\//, "").replace(/\/$/, ""))
    readonly property string aeosctl: S.Shell.env("ProgramFiles") + "/aeos/aeosctl.exe"
    readonly property bool installed: configHome.toLowerCase() === (S.Shell.env("LOCALAPPDATA") + "/Programs/aeos").replace(/\\/g, "/").toLowerCase()
    readonly property string folder: installed ? S.Shell.env("LOCALAPPDATA") + "/aeos" : ""
    property var defaults: null
    property var current: defaults
    property var overrides: ({})
    property string error: ""
    property string saveError: ""
    /** The setting that `saveError` is about, such as "tiling.gap". */
    property string unsaved: ""
    property bool ready: false

    readonly property string dateFormat: current?.look.dateFormat ?? "auto"
    readonly property string timePattern: Formats.timePattern(Qt.locale(), current?.look.timeFormat ?? "auto")
    function displayDate(value: date, style: int): string {
        return Formats.date(value, Qt.locale(), dateFormat, style);
    }
    function displayDay(day: string): string {
        return day ? displayDate(new Date(day + "T12:00:00"), Locale.ShortFormat) : "";
    }
    function displayTime(value: date): string {
        return value.toLocaleTimeString(Qt.locale(), timePattern);
    }
    function displayTimeWithSeconds(value: date): string {
        const pattern = timePattern.includes("ss") ? timePattern : timePattern.replace("mm", "mm:ss");
        return value.toLocaleTimeString(Qt.locale(), pattern);
    }
    function displayWallTime(value: string): string {
        return Formats.wallTime(value, Qt.locale(), timePattern);
    }
    function notificationStamp(stamp: string): string {
        return /^\d\d:\d\d$/.test(stamp) ? displayWallTime(stamp) : Formats.notificationDate(stamp, Qt.locale(), dateFormat);
    }

    function accept(contents: string): void {
        try {
            const parsed = JSON.parse(contents);
            // Bindings run again for a new object, even with the same settings.
            if (ready && !error && JSON.stringify(parsed) === JSON.stringify(overrides))
                return;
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

    /** Returns false if the change wasn't saved. */
    function change(section: string, changes: var): bool {
        return update(previous => Settings.withSection(previous, section, changes), section + "." + Object.keys(changes)[0]);
    }

    /** Saves what `edit` returns for the current overrides. Returns false if `setting` wasn't saved. */
    function update(edit: var, setting: string): bool {
        // Pick up the last save or an outside edit before the file watcher reports it.
        if (installed)
            user.reload();
        if (error || !ready)
            return false;
        const changed = edit(overrides);
        const next = Settings.resolve(defaults, changed);
        saveError = "";
        unsaved = setting;
        if (installed)
            user.setText(JSON.stringify(changed, null, 4));
        else
            trial.settings = JSON.stringify(changed);
        if (saveError)
            return false;
        overrides = changed;
        current = next;
        return true;
    }

    function reset(): void {
        if (!installed) {
            trial.settings = "{}";
            accept(trial.settings);
            return;
        }
        removeFile.running = true;
    }

    // waku keeps these values across reloads of this engine, until the trial exits.
    readonly property PersistentProperties trialStorage: PersistentProperties {
        id: trial
        reloadableId: root.installed ? "" : "aeos.settings"
        property string settings: "{}"
    }
    Component.onCompleted: if (!installed && defaults)
        accept(trial.settings)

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
        path: root.installed && root.defaults ? root.folder + "/settings.json" : ""
        blockAllReads: true
        blockWrites: true
        watchChanges: root.installed
        printErrors: false
        atomicWrites: true
        onFileChanged: reload()
        onLoaded: root.accept(text())
        onSaveFailed: reason => {
            root.saveError = "Can't save settings. Check folder permissions.";
            console.warn("Cannot save Aeos settings:", reason);
        }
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
