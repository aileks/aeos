import QtQuick
import Aeos.Theme

Transition {
    NumberAnimation {
        property: "opacity"
        from: 0
        to: 1
        duration: Tokens.motionDuration
    }
}
