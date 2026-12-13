import QtQuick
import Aeos.Theme

ListView {
    add: Transition {
        NumberAnimation {
            property: "opacity"
            from: 0
            to: 1
            duration: Tokens.motionDuration
        }
    }
    displaced: Transition {
        NumberAnimation {
            property: "y"
            duration: Tokens.motionDuration
            easing.type: Easing.OutCubic
        }
    }
    move: displaced
}
