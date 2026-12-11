// The date and time, redrawn once a minute.
import QtQuick
import waku
import Aeos.Theme

Text {
    height: Tokens.pillHeight
    verticalAlignment: Text.AlignVCenter
    color: Colors.text
    font.family: Tokens.fontFamily
    font.pixelSize: Tokens.fontPixelSize
    text: Qt.formatDateTime(clock.date, "ddd d MMM  HH:mm")

    SystemClock {
        id: clock

        precision: SystemClock.Minutes
    }
}
