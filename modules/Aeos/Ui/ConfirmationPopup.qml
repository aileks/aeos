import QtQuick
import QtQuick.Controls.Basic
import Aeos.Theme

/** Asks in the middle of the window. Esc or a click outside cancels. */
Popup {
    id: root
    required property string message
    required property string action
    property string detail: ""
    signal confirmed

    anchors.centerIn: Overlay.overlay
    width: Tokens.popupWidth * 4 / 3
    padding: 0
    modal: true
    focus: true
    background: null
    onOpened: box.cancelButton.forceActiveFocus()
    contentItem: Item {
        implicitHeight: box.height
        ConfirmationBox {
            id: box
            message: root.message
            detail: root.detail
            action: root.action
            onCanceled: root.close()
            onConfirmed: {
                root.close();
                root.confirmed();
            }
        }
    }
}
