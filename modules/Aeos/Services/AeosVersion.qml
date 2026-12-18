pragma Singleton
import QtQuick
import waku.services as S
import Aeos.Settings

/**
 * The Aeos version. The installer writes it to version.txt: the release version, or DEV with the
 * short commit hash. A clone has no version.txt, so it asks git for the hash.
 */
QtObject {
    id: root
    property string text: ""

    readonly property S.FileView file: S.FileView {
        path: Preferences.configHome + "/version.txt"
        printErrors: false
        onLoaded: root.text = text().trim()
        onLoadFailed: reason => {
            if (reason === S.FileViewError.FileNotFound)
                root.commit.running = true;
            else
                root.text = "Unknown";
        }
    }
    readonly property S.Process commit: S.Process {
        command: ["git", "-C", Preferences.configHome, "rev-parse", "--short", "HEAD"]
        stdout: S.SplitParser {
            onRead: line => {
                if (line.trim())
                    root.text = "DEV " + line.trim();
            }
        }
        onExited: if (!root.text)
            root.text = "DEV"
    }
}
