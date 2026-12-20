import QtQuick
import Aeos.Theme

ListView {
    add: FadeIn {}
    displaced: Transition {
        // Moving a row can interrupt its fade before full opacity.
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
