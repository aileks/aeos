import QtQuick
import QtQuick.Controls.Basic
import Aeos.Theme

TextField {
    id: root
    height: Tokens.pillHeight
    topPadding: 0
    bottomPadding: 0
    leftPadding: Tokens.padding
    rightPadding: Tokens.padding
    verticalAlignment: TextInput.AlignVCenter
    font.family: Tokens.fontFamily
    font.pixelSize: Tokens.fontPixelSize
    color: Colors.text
    placeholderTextColor: Colors.textMuted
    selectionColor: Colors.accent
    selectedTextColor: Colors.textOnAccent
    background: Rectangle {
        color: Colors.selection
        border.color: parent.activeFocus ? Colors.accent : "transparent"
        Behavior on border.color {
            enabled: Tokens.animateControl(root)
            ColorAnimation {
                duration: Tokens.motionDuration
            }
        }
        radius: Tokens.controlRadius
    }
}
