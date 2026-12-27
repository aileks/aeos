pragma ComponentBehavior: Bound
import QtQuick
import waku
import Aeos.Services
import Aeos.Theme
import Aeos.Ui
import "../Services/updates.js" as Schedule

/** Asks before installing an update, and once whether to switch to the Stable channel. */
ShellOverlay {
    id: root
    name: "update"
    implicitWidth: Tokens.popupWidth * 4 / 3
    implicitHeight: body.implicitHeight + 2 * Tokens.spacing
    dismissOnBlur: false
    // Opening by itself must not take the keyboard from another window.
    keyboardFocus: Updates.isRequested ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    /** What the pop-up asks. Stays set while it closes. */
    property string question: "install"
    readonly property bool isInstall: question === "install"
    property bool isChoosingReminder: false
    property bool isShowingNotes: false

    Connections {
        target: Updates
        function onPromptChanged(): void {
            if (Updates.prompt) {
                root.question = Updates.prompt;
                root.isChoosingReminder = false;
                root.isShowingNotes = false;
            }
            root.visible = Updates.prompt !== "";
        }
        function onUpdateChanged(): void {
            if (Updates.prompt === "install" && !Updates.update?.isDownloaded)
                Updates.prompt = "";
        }
        function onNotesBuildChanged(): void {
            if (root.visible && root.isShowingNotes)
                Updates.loadNotes();
        }
    }
    onShown: if (Updates.isRequested)
        contentItem.Window.window?.requestActivate()
    onVisibleChanged: if (!visible && Updates.prompt)
        Updates.dismiss()

    Column {
        id: body
        anchors.centerIn: parent
        width: parent.width - 2 * Tokens.spacing
        spacing: Tokens.spacing
        opacity: reveal.progress
        transform: Reveal {
            id: reveal
            shown: root.visible
        }
        Caption {
            width: parent.width
            wrapMode: Text.Wrap
            font.bold: true
            font.pixelSize: Tokens.titleFontPixelSize
            text: root.isInstall ? "Install Aeos " + (Updates.update?.display ?? "") + "?" : "Switch to the Stable channel?"
        }
        Caption {
            width: parent.width
            wrapMode: Text.Wrap
            text: root.isInstall ? (Updates.buildChanged ? "The download changed. Confirm this build. Aeos will restart." : "Aeos will restart") : "Aeos now has stable releases. Your next update comes when Stable is newer than your build. You can change this later in Settings > Updates."
        }
        Flow {
            width: parent.width
            spacing: Tokens.pillSpacing
            visible: root.isInstall
            Segment {
                text: "Install now"
                onClicked: Updates.install()
            }
            Segment {
                text: "Remind me later"
                selected: root.isChoosingReminder
                onClicked: root.isChoosingReminder = !root.isChoosingReminder
            }
            Segment {
                text: "Skip this version"
                onClicked: Updates.skip(true)
            }
        }
        Flow {
            width: parent.width
            spacing: Tokens.pillSpacing
            visible: root.isInstall && root.isChoosingReminder
            Repeater {
                model: Schedule.reminders
                delegate: Segment {
                    required property var modelData
                    // Without the time of this sign-in, Aeos can't recognize the next one.
                    visible: modelData.id !== "signIn" || !!Updates.status?.signedIn
                    text: modelData.label
                    onClicked: Updates.remind(modelData.id)
                }
            }
        }
        Segment {
            visible: root.isInstall
            flat: true
            glyph: root.isShowingNotes ? "\ue70e" : "\ue70d"
            text: "What's new"
            onClicked: {
                root.isShowingNotes = !root.isShowingNotes;
                if (root.isShowingNotes)
                    Updates.loadNotes();
            }
        }
        UpdateNotes {
            width: parent.width
            maximumHeight: Tokens.overlayHeight / 2
            visible: root.isInstall && root.isShowingNotes
        }
        Flow {
            width: parent.width
            spacing: Tokens.pillSpacing
            visible: !root.isInstall
            Segment {
                text: "Switch to Stable"
                onClicked: Updates.answerInvitation(true)
            }
            Segment {
                text: "Not now"
                onClicked: Updates.answerInvitation(false)
            }
        }
    }
}
