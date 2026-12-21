import QtQuick
import waku
import waku.services as S
import Aeos.Settings

/** Tasks, notes, or timer state. Trials keep their own copy in memory across QML reloads. */
S.FileView {
    id: root
    required property string filename
    required property var initial
    required property var validate
    property var stored: initial
    property var contents: initial
    property string problem: ""
    property bool ready: !Preferences.installed
    path: Preferences.installed ? Preferences.folder + "/" + filename : ""
    atomicWrites: true
    blockAllReads: true
    blockLoading: true
    blockWrites: true
    watchChanges: Preferences.installed
    printErrors: false

    readonly property PersistentProperties trialStorage: PersistentProperties {
        id: trial
        reloadableId: Preferences.installed ? "" : "aeos." + root.filename
        property string json: ""
    }
    Component.onCompleted: {
        if (!Preferences.installed && trial.json)
            load(trial.json);
        contents = stored;
    }
    function update(change: var): bool {
        if (!ready)
            return false;
        // Pick up edits or deletions before the file watcher fires, without resetting the editor.
        if (Preferences.installed)
            reload();
        if (!ready)
            return false;
        const next = change(stored);
        if (!validate(next)) {
            problem = "Invalid " + filename + ".";
            return false;
        }
        problem = "";
        if (Preferences.installed)
            setText(JSON.stringify(next, null, 4));
        else
            trial.json = JSON.stringify(next);
        if (problem)
            return false;
        stored = next;
        contents = next;
        return true;
    }
    function load(json: string): void {
        try {
            const parsed = JSON.parse(json);
            if (!validate(parsed))
                throw new Error("Unexpected content");
            stored = parsed;
            problem = "";
            ready = true;
        } catch (e) {
            ready = false;
            problem = "Invalid " + filename + ". Saving disabled.";
        }
    }
    onFileChanged: {
        reload();
        if (ready)
            contents = stored;
    }
    onLoaded: load(text())
    onLoadFailed: reason => {
        if (reason === S.FileViewError.FileNotFound) {
            stored = initial;
            problem = "";
            ready = true;
        } else {
            ready = false;
            problem = "Cannot open " + filename;
        }
    }
    onSaveFailed: reason => problem = "Can't save " + filename + ". Check folder permissions."
}
