pragma ComponentBehavior: Bound
import QtQml
import QtQuick
import waku
import Aeos.Theme

/** Closes on Esc or a click outside it, and stays open when the focus moves. */
PopupWindow {
    id: popup
    padding: Tokens.padding
    spacing: Tokens.spacing
    contentItem.transform: Reveal {
        shown: popup.visible
    }
    // waku closes a pop-up that was active and lost the focus, which "Focus follows mouse" and
    // tray menus cause.
    onWasActiveChanged: wasActive = false
    // Creating the backdrops delays the next frame. Before the first one, Windows shows the pop-up
    // as it last looked, so the opening animation would seem to play twice.
    property bool isDrawn: false
    onFrameSwapped: isDrawn = visible
    onClosed: isDrawn = false

    Shortcut {
        sequence: "Escape"
        onActivated: popup.close()
    }
    // waku closes the pop-up on a click in the bar, so these start below the bar.
    Instantiator {
        onObjectAdded: Qt.callLater(popup.raise)
        model: popup.isDrawn ? Application.screens : []
        delegate: Window {
            required property var modelData
            screen: modelData
            x: modelData.virtualX
            y: modelData.virtualY + modelData.height - height
            width: modelData.width
            height: modelData.desktopAvailableHeight
            flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus
            // Clicks pass through a fully transparent window.
            color: "#01000000"
            visible: true
            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.AllButtons
                onClicked: popup.close()
            }
        }
    }
}
