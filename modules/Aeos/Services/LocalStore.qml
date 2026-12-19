import QtQuick
import waku.services as S
import Aeos.Settings

/**
 * A JSON file in the settings folder. A trial shell and the installed shell can share it, so
 * `update` rereads the file before each change and other shells' saves show up here.
 */
S.FileView {
    id: root
    required property string filename
    required property var initial
    required property var validate
    property var contents: initial
    property var pending: []
    property var stored: initial
    signal committed
    onProblemChanged: if (problem)
        pending = []
    property string problem: ""
    property bool ready: false
    path: Preferences.folder + "/" + filename
    atomicWrites: true
    // Keep the read and write together while SaveLock holds the mutex.
    blockAllReads: true
    blockLoading: true
    blockWrites: true
    watchChanges: true
    printErrors: false

    function save(next: var): bool {
        if (!ready || !validate(next))
            return false;
        problem = "";
        setText(JSON.stringify(next, null, 4));
        if (problem)
            return false;
        contents = next;
        return true;
    }
    /** Accepts a change for the next locked read and write. */
    function update(change: var): bool {
        if (!ready)
            return false;
        problem = "";
        pending = pending.concat([change]);
        SaveLock.schedule(root);
        return true;
    }
    function flush(): void {
        reload();
        if (!ready || problem)
            return;
        const next = pending.reduce((current, change) => change(current), stored);
        if (!save(next)) {
            if (!problem)
                problem = "Invalid " + filename + ". Saving disabled.";
            return;
        }
        pending = [];
        committed();
    }
    onFileChanged: if (!pending.length)
        reload()
    onLoaded: {
        try {
            const parsed = JSON.parse(text());
            if (!validate(parsed))
                throw new Error("Unexpected content");
            stored = parsed;
            if (!pending.length)
                contents = parsed;
            problem = "";
            ready = true;
        } catch (e) {
            problem = "Invalid " + filename + ". Saving disabled.";
        }
    }
    onLoadFailed: reason => {
        if (reason === S.FileViewError.FileNotFound) {
            stored = initial;
            if (!pending.length)
                contents = initial;
            problem = "";
            ready = true;
        } else {
            ready = false;
            problem = "Cannot open " + filename;
        }
    }
    onSaveFailed: reason => problem = "Can't save " + filename + ". Check folder permissions."
}
