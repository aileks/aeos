import QtQuick
import waku
import waku.services as S
import Aeos.Settings

/** Tasks, notes, timer state, or update reminders. Trials keep their own copy in memory across QML reloads. */
S.FileView {
    id: root
    required property string filename
    required property var initial
    required property var validate
    property var stored: initial
    property var contents: initial
    property string problem: ""
    property bool ready: !Preferences.installed
    /**
     * Whether changes apply even if the file is damaged or can't be saved. The next save replaces the
     * file, so leave this off for anything the user wrote.
     */
    property bool worksWithoutFile: false
    /** The last change is only in memory, so the file is older. */
    property bool isUnsaved: false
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
        if (Preferences.installed && !isUnsaved)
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
        isUnsaved = problem !== "" && worksWithoutFile;
        if (problem && !isUnsaved)
            return false;
        stored = next;
        contents = next;
        return !isUnsaved;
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
            ready = worksWithoutFile;
            problem = "Invalid " + filename + (worksWithoutFile ? ". The next change replaces it." : ". Saving disabled.");
        }
    }
    onFileChanged: {
        if (isUnsaved)
            return;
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
            ready = worksWithoutFile;
            problem = "Cannot open " + filename;
        }
    }
    onSaveFailed: reason => problem = "Can't save " + filename + ". Check folder permissions."
}
