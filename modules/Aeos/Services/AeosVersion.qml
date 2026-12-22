pragma Singleton
import QtQuick
import waku.services as S
import Aeos.Settings

/** Clones lack the installer's version.txt, so they read the commit hash from Git. */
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
                    root.text = "Development " + line.trim();
            }
        }
        onExited: if (!root.text)
            root.text = "Development"
    }
}
