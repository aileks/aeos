import QtQuick
import Aeos.Theme

Translate {
    id: root
    required property bool shown
    property bool animateOnShow: true
    readonly property int duration: Tokens.motionDuration
    property real progress: 1
    y: (progress - 1) * Tokens.padding
    onShownChanged: {
        if (!shown)
            finish();
        else if (animateOnShow)
            play();
    }
    onDurationChanged: if (!duration)
        finish()

    function finish(): void {
        animation.stop();
        progress = 1;
    }

    function play(): void {
        if (shown && duration && !animation.running)
            animation.start();
    }

    property NumberAnimation animation: NumberAnimation {
        target: root
        property: "progress"
        from: 0
        to: 1
        duration: root.duration
        easing.type: Easing.OutCubic
    }
}
