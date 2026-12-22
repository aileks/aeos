pragma Singleton
pragma ComponentBehavior: Bound
import QtQuick
import Qt.labs.folderlistmodel
import waku.services as S
import "steam.js" as Steam

/** Steam writes .url shortcuts. Remove once waku lists them. */
QtObject {
    id: root
    property var games: []

    /** Every shortcut read so far. Large libraries load many at once, so they show together. */
    readonly property var found: ({})

    function store(path: string, entry: var): void {
        if (entry)
            found[path] = entry;
        else
            delete found[path];
        Qt.callLater(publish);
    }

    function publish(): void {
        games = Object.values(found).sort((a, b) => a.name.localeCompare(b.name));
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
