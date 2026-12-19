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
    property string problem: ""
    property bool ready: false
    path: Preferences.folder + "/" + filename
    atomicWrites: true
    // Makes reload() read at once, so update() starts from the file's latest contents.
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
    /** Saves `change(contents)`, after reading what another shell may have saved. */
    function update(change: var): bool {
        if (!ready)
            return false;
        reload();
        if (problem)
            return false;
        return save(change(contents));
    }
    onFileChanged: reload()
    onLoaded: {
        try {
            const stored = JSON.parse(text());
            if (!validate(stored))
                throw new Error("Unexpected content");
            contents = stored;
            problem = "";
            ready = true;
        } catch (e) {
            problem = "Invalid " + filename + ". Saving disabled.";
        }
    }
    onLoadFailed: reason => {
        if (reason === S.FileViewError.FileNotFound) {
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
