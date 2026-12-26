pragma ComponentBehavior: Bound
import QtQuick
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui

Column {
    id: root
    spacing: Tokens.pillSpacing
    readonly property string level: Preferences.current.logs.level
    /** Keep these in sync with the Logs section of INSTALL.md. */
    readonly property var levels: ({
            disabled: {
                label: "Disabled",
                records: "Aeos writes no new logs. The earlier ones stay until you delete them."
            },
            basic: {
                label: "Basic",
                records: "Records starts, errors, displays, changes to Windows, and the names of tray apps."
            },
            detailed: {
                label: "Detailed",
                records: "Also records requests, Aeos shortcuts, workspace and window moves, and app names."
            }
        })

    component Note: Caption {
        width: root.width
        wrapMode: Text.Wrap
        visible: text !== ""
    }

    SectionTitle {
        text: "Logging"
    }
    Note {
        color: Colors.textMuted
        text: "Logs stay on this PC. They leave out window titles, typed text, and notifications."
    }
    Row {
        spacing: Tokens.pillSpacing
        Repeater {
            model: Object.keys(root.levels)
            delegate: Segment {
                required property string modelData
                width: Tokens.popupWidth / 2 - Tokens.pillSpacing
                text: root.levels[modelData].label
                selected: root.level === modelData
                onClicked: Preferences.change("logs", {
                    level: modelData
                })
            }
        }
    }
    SaveNotice {
        settings: ["logs.level"]
    }
    Note {
        text: root.levels[root.level].records
    }
    Note {
        color: Colors.warning
        text: Logs.isPending && !Logs.startupBusy && !Logs.startupFailed ? "The shell's log " + (Logs.isEnabled ? "starts" : "stops") + " when you next sign in." : ""
    }
    Note {
        color: Colors.error
        text: Logs.startupFailed ? "Couldn't change the shell's log. Try again." : ""
    }
    Segment {
        visible: Logs.startupFailed
        text: "Retry"
        onClicked: Logs.updateStartup()
    }
    SectionTitle {
        text: "Files"
    }
    Row {
        spacing: Tokens.pillSpacing
        enabled: Preferences.installed
        Segment {
            text: Logs.isBusy ? "Saving..." : "Save logs"
            hint: "Put every log in one zip in Downloads"
            enabled: !Logs.isBusy
            onClicked: Logs.save()
        }
        Segment {
            text: "Open folder"
            onClicked: Logs.openFolder()
        }
    }
    Note {
        color: Logs.isError ? Colors.error : Colors.text
        text: Logs.message
    }
}
