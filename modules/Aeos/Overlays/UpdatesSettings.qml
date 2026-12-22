pragma ComponentBehavior: Bound
import QtQuick
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui
import "../Services/updates.js" as Schedule

Column {
    id: root
    spacing: Tokens.pillSpacing
    readonly property var settings: Preferences.current.updates
    readonly property var update: Updates.update
    readonly property bool isBusy: Updates.operation !== "" && Updates.operation !== "status"
    readonly property var channelNames: ({
            stable: "Stable",
            beta: "Beta",
            nightly: "Nightly"
        })
    readonly property var modeNames: ({
            disabled: "Disabled",
            download: "Download only",
            install: "Automatic install"
        })
    readonly property var frequencyNames: ({
            daily: "Daily",
            weekly: "Weekly",
            monthly: "Monthly"
        })
    /** The Stable channel stays hidden until it has a release. */
    readonly property var channels: Object.keys(channelNames).filter(channel => channel !== "stable" || Updates.status?.hasStable || Updates.channel === "stable")

    function displayMoment(time: real): string {
        const moment = new Date(time);
        return Preferences.displayDate(moment, Locale.ShortFormat) + "  " + Preferences.displayTime(moment);
    }
    function change(setting: string, value: string): void {
        Preferences.change("updates", {
            [setting]: value
        });
    }

    Component.onCompleted: Updates.run("status")

    component Detail: Row {
        property alias label: name.text
        property alias text: value.text
        spacing: Tokens.pillSpacing
        Caption {
            id: name
            width: Tokens.popupWidth / 3
            color: Colors.textMuted
        }
        Caption {
            id: value
        }
    }
    component Choices: Row {
        id: choices
        required property var names
        required property string chosen
        property var values: Object.keys(names)
        signal picked(string value)
        spacing: Tokens.pillSpacing
        Repeater {
            model: choices.values
            delegate: Segment {
                required property string modelData
                width: Tokens.popupWidth / 2 - Tokens.pillSpacing
                text: choices.names[modelData]
                selected: choices.chosen === modelData
                onClicked: choices.picked(modelData)
            }
        }
    }

    SectionTitle {
        text: "Version"
    }
    Detail {
        label: "Installed"
        text: Updates.status?.installed.display ?? AeosVersion.text
    }
    Caption {
        visible: text !== ""
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.textMuted
        text: Updates.unavailable
    }
    Column {
        width: parent.width
        spacing: Tokens.pillSpacing
        visible: !Updates.unavailable
        Detail {
            label: "Last check"
            text: Updates.status?.checked ? root.displayMoment(Updates.status.checked * 1000) : "Never"
        }
        Detail {
            label: "Available"
            text: root.update ? root.update.display + "  " + Schedule.megabytes(root.update.size) + " MB" : Updates.status?.checked ? "No update" : "Unknown"
        }
        Detail {
            readonly property var prompts: Updates.prompts.contents
            visible: root.settings.mode === "install" && root.update !== null && Updates.status !== null && Schedule.isWaiting(prompts, Date.now(), Updates.status.signedIn)
            label: "Reminder"
            text: prompts.remindAfterSignIn ? "At next sign-in" : root.displayMoment(prompts.remindAt)
        }
        Notice {
            text: root.update?.failure ? "Setup went back to " + Updates.status.installed.display + ". " + root.update.failure : ""
        }
        Notice {
            text: root.update?.needsWaku ? "Install waku " + root.update.needsWaku + " first. Aeos doesn't replace a waku you installed." : ""
        }
        Notice {
            objectName: "updateProblem"
            text: Updates.problem
        }
        Column {
            width: Tokens.popupWidth
            spacing: Tokens.pillSpacing
            visible: Updates.operation === "download"
            Caption {
                text: root.update ? "Downloading " + Schedule.megabytes(Updates.received) + " of " + Schedule.megabytes(root.update.size) + " MB" : "Downloading"
            }
            Rectangle {
                width: parent.width
                height: Tokens.pillSpacing
                radius: Math.min(height / 2, Tokens.controlRadius)
                color: Colors.selection
                Rectangle {
                    height: parent.height
                    radius: parent.radius
                    color: Colors.accent
                    width: root.update ? parent.width * Math.min(1, Updates.received / root.update.size) : 0
                }
            }
        }
        Flow {
            width: parent.width
            spacing: Tokens.pillSpacing
            Segment {
                text: Updates.operation === "check" ? "Checking..." : "Check now"
                enabled: !root.isBusy
                onClicked: Updates.run("check", true)
            }
            Segment {
                visible: root.update !== null && !root.update.isDownloaded
                text: "Download"
                enabled: !root.isBusy
                onClicked: Updates.run("download", true)
            }
            Segment {
                visible: !!root.update?.isDownloaded
                text: root.update?.failure ? "Try again" : "Install"
                enabled: !root.isBusy && !root.update?.needsWaku
                onClicked: Updates.confirm()
            }
            Segment {
                visible: Updates.notesBuild !== null
                text: "What's new"
                onClicked: Surfaces.toggle("whats-new")
            }
            Segment {
                visible: root.update !== null
                text: Updates.isSkipped ? "Stop skipping" : "Skip this version"
                onClicked: Updates.skip(!Updates.isSkipped)
            }
        }
        SectionTitle {
            text: "Automatic Updates"
        }
        Choices {
            names: root.modeNames
            chosen: root.settings.mode
            onPicked: value => root.change("mode", value)
        }
        Caption {
            visible: root.settings.mode === "install"
            width: parent.width
            wrapMode: Text.Wrap
            color: Colors.textMuted
            text: "Aeos asks before it installs an update."
        }
        SaveNotice {
            settings: ["updates.mode"]
        }
        SectionTitle {
            text: "Channel"
        }
        Choices {
            names: root.channelNames
            values: root.channels
            chosen: Updates.channel
            onPicked: value => root.change("channel", value)
        }
        SaveNotice {
            settings: ["updates.channel"]
        }
        SectionTitle {
            text: "Check Frequency"
        }
        Choices {
            names: root.frequencyNames
            values: Updates.channel === "nightly" ? ["daily"] : Object.keys(names)
            chosen: Updates.frequency
            enabled: Updates.channel !== "nightly"
            onPicked: value => root.change("frequency", value)
        }
        SaveNotice {
            settings: ["updates.frequency"]
        }
    }
}
