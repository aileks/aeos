import QtQuick
import waku.services as S
import Aeos.Settings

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
    blockLoading: true
    blockWrites: true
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
    onLoaded: {
        try {
            const stored = JSON.parse(text());
            if (!validate(stored))
                throw new Error("Unexpected content");
            contents = stored;
            ready = true;
        } catch (e) {
            problem = "Cannot read " + filename + ". The file has been left alone.";
        }
    }
    onLoadFailed: reason => {
        if (reason === S.FileViewError.FileNotFound)
            ready = true;
        else
            problem = "Cannot open " + filename;
    }
    onSaveFailed: reason => problem = "Cannot save " + filename + ". Retry after checking folder permissions."
}
