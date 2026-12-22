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
    // Until the first frame, Windows shows a reopened window as it last looked, so the opening animation
    // would seem to play twice. Closing draws the pop-up empty before it hides, and the backdrops wait
    // for the first frame because creating them delays it.
    property bool isDrawn: false
    /** Frames left before the pop-up hides. A frame that was already on its way can still show the content. */
    property int closingFrames: 0
    contentItem.opacity: visible && closingFrames === 0 ? 1 : 0
    onFrameSwapped: {
        if (closingFrames === 1)
            hide();
        else if (closingFrames > 1) {
            closingFrames--;
            update();
        } else
            isDrawn = visible;
    }
    onClosed: {
        isDrawn = false;
        closingFrames = 0;
    }

    /** Replaces waku's, which hides the window at once. */
    function close(): void {
        if (!visible || closingFrames > 0)
            return;
        closingFrames = 3;
        update();
    }
    // Windows may stop drawing a pop-up, such as when the screen turns off.
    property Timer closingLimit: Timer {
        interval: 200
        running: popup.closingFrames > 0
        onTriggered: popup.hide()
    }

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
