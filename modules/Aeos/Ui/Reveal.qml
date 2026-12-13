import QtQuick
import Aeos.Theme

Translate {
    id: root
    required property bool shown
    property real progress: 1
    y: (progress - 1) * Tokens.padding
    onShownChanged: if (shown)
        play()

    function play(): void {
        if (shown && Tokens.motionDuration)
            animation.restart();
    }

    property NumberAnimation animation: NumberAnimation {
        target: root
        property: "progress"
        from: 0
        to: 1
        duration: Tokens.motionDuration
        easing.type: Easing.OutCubic
    }
}
