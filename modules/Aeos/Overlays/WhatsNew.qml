import QtQuick
import Aeos.Services
import Aeos.Theme
import Aeos.Ui

ShellOverlay {
    id: root
    name: "whats-new"
    implicitHeight: body.implicitHeight + 2 * Tokens.spacing
    // The agent can move the focus back to Central Command as this opens.
    dismissOnBlur: false
    onShown: {
        contentItem.Window.window?.requestActivate();
        Updates.loadNotes();
    }
    Connections {
        target: Updates
        enabled: root.visible
        function onNotesBuildChanged(): void {
            Updates.loadNotes();
        }
    }
    Column {
        id: body
        anchors.centerIn: parent
        width: parent.width - 2 * Tokens.spacing
        spacing: Tokens.spacing
        Caption {
            width: parent.width
            font.bold: true
            font.pixelSize: Tokens.titleFontPixelSize
            text: "What's new in " + (Updates.notesBuild?.display ?? "Aeos")
        }
        UpdateNotes {
            width: parent.width
        }
        Segment {
            text: "Close"
            onClicked: root.hide()
        }
    }
}
