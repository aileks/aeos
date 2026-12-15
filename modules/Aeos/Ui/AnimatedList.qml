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
        // Moving a row can interrupt its fade before it reaches full opacity.
        NumberAnimation {
            property: "opacity"
            to: 1
            duration: Tokens.motionDuration
        }
        NumberAnimation {
            property: "y"
            duration: Tokens.motionDuration
            easing.type: Easing.OutCubic
        }
    }
    move: displaced
}
