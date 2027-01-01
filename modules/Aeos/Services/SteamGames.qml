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

    // Qt cannot watch the Steam folder until the first game creates it.
    readonly property FolderListModel programs: FolderListModel {
        folder: "file:///" + S.Shell.env("APPDATA").replace(/\\/g, "/") + "/Microsoft/Windows/Start Menu/Programs"
        showFiles: false
    }
    readonly property url steamFolder: programs.folder + "/Steam"

    readonly property Loader shortcuts: Loader {
        active: root.programs.count > 0 && root.programs.indexOf(root.steamFolder) >= 0
        sourceComponent: FolderListModel {
            folder: root.steamFolder
            nameFilters: ["*.url"]
            showDirs: false
            // Steam can finish writing a URL after the first read. Qt can report the wrong row.
            onDataChanged: {
                for (let i = 0; i < root.files.count; ++i) {
                    const file = root.files.objectAt(i) as S.FileView;
                    if (!root.found[file.path])
                        file.reload();
                }
            }
        }
    }

    readonly property Instantiator files: Instantiator {
        model: root.shortcuts.item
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
