import QtQuick
import Aeos.Theme

Rectangle {
    id: root
    required property string message
    required property string action
    property string detail: ""
    property alias cancelButton: cancel
    signal canceled
    signal confirmed

    width: parent.width
    height: content.implicitHeight + 2 * Tokens.padding
    radius: Tokens.radius
    color: Colors.surface
    border.color: Colors.warning
    Column {
        id: content
        x: Tokens.padding
        y: Tokens.padding
        width: parent.width - 2 * Tokens.padding
        spacing: Tokens.pillSpacing
        Caption {
            width: parent.width
            wrapMode: Text.Wrap
            font.bold: root.detail !== ""
            text: root.message
        }
        Caption {
            visible: text !== ""
            width: parent.width
            wrapMode: Text.Wrap
            color: Colors.textMuted
            text: root.detail
        }
        Row {
            spacing: Tokens.pillSpacing
            Segment {
                id: cancel
                text: "Cancel"
                onClicked: root.canceled()
            }
            Segment {
                text: root.action
                onClicked: root.confirmed()
            }
        }
    }
}
