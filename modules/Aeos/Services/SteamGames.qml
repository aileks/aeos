pragma Singleton
pragma ComponentBehavior: Bound
import QtQuick
import Qt.labs.folderlistmodel
import waku.services as S
import "steam.js" as Steam

/**
 * Steam games from the shortcuts Steam puts in the Start Menu. waku's app list reads only .lnk
 * shortcuts, and Steam writes .url files. Drop this once waku reads .url shortcuts.
 */
QtObject {
    id: root
    /** Game read from each shortcut, by file path. */
    property var byPath: ({})
    readonly property var games: Object.values(byPath).filter(entry => entry).sort((a, b) => a.name.localeCompare(b.name))

    function store(path: string, entry: var): void {
        const next = Object.assign({}, byPath);
        if (entry)
            next[path] = entry;
        else
            delete next[path];
        byPath = next;
    }

    readonly property FolderListModel folder: FolderListModel {
        folder: "file:///" + S.Shell.env("APPDATA").replace(/\\/g, "/") + "/Microsoft/Windows/Start Menu/Programs/Steam"
        nameFilters: ["*.url"]
        showDirs: false
    }

    readonly property Instantiator files: Instantiator {
        model: root.folder
        delegate: S.FileView {
            required property string filePath
            required property string fileName
            path: filePath
            blockLoading: true
            printErrors: false
            onLoaded: root.store(filePath, Steam.game(fileName, text()))
            Component.onDestruction: root.store(filePath, null)
        }
    }
}
