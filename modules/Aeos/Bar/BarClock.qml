// The date and time, redrawn once a minute.
import QtQuick
import Aeos.Theme

Text {
    id: root

    property date now: new Date()
    height: Tokens.pillHeight
    verticalAlignment: Text.AlignVCenter
    color: Colors.text
    font.family: Tokens.fontFamily
    font.pixelSize: Tokens.fontPixelSize
    text: Qt.formatDateTime(now, "ddd d MMM  HH:mm")

    Timer {
        interval: 60020 - (root.now.getTime() % 60000)
        running: true
        repeat: true
        onTriggered: root.now = new Date()
    }
}
