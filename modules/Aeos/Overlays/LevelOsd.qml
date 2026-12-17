import QtQuick
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Ui

PanelWindow {
    id: root
    property string glyph: ""
    property int level: 0
    // Changes during the first moment after loading are the services reporting their state.
    property bool armed: false

    function show(glyph: string, level: int, quietUntil: real): void {
        if (!armed || Date.now() < Math.max(quietUntil, Levels.dashboardQuietUntil))
            return;
        root.glyph = glyph;
        root.level = level;
        visible = true;
        hideTimer.restart();
    }

    screen: ScreenList.primary
    layer: WlrLayer.Overlay
    keyboardFocus: WlrKeyboardFocus.None
    anchors.top: true
    anchors.right: true
    margins.top: Tokens.barHeight + Tokens.spacing
    margins.right: Tokens.spacing
    implicitWidth: Tokens.popupWidth
    implicitHeight: Tokens.pillHeight + 2 * Tokens.padding
    exclusiveZone: 0
    // The window stays clear so the surface can round its corners.
    color: "transparent"
    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius
        color: Colors.surface
    }
    visible: false

    Timer {
        running: true
        interval: 1000
        onTriggered: root.armed = true
    }
    Timer {
        id: hideTimer
        interval: 1500
        onTriggered: root.visible = false
    }
    Connections {
        target: S.AudioOutput
        function onVolumeChanged(): void {
            root.show(S.AudioOutput.muted ? "" : "", S.AudioOutput.volume, Levels.volumeQuietUntil);
        }
        function onMutedChanged(): void {
            root.show(S.AudioOutput.muted ? "" : "", S.AudioOutput.muted ? 0 : S.AudioOutput.volume, Levels.volumeQuietUntil);
        }
    }
    Connections {
        target: S.ControlCenter
        function onBrightnessChanged(): void {
            root.show("", S.ControlCenter.brightness, Levels.brightnessQuietUntil);
        }
    }
    Row {
        anchors.centerIn: parent
        opacity: reveal.progress
        transform: Reveal {
            id: reveal
            shown: root.visible
        }
        spacing: Tokens.spacing
        Caption {
            text: root.glyph
            font.family: Tokens.iconFamily
            font.pixelSize: Tokens.iconSize
            anchors.verticalCenter: parent.verticalCenter
        }
        Rectangle {
            width: root.width - 4 * Tokens.padding - Tokens.iconSize - 3 * Tokens.spacing
            height: Tokens.pillSpacing
            radius: Tokens.rounded ? height / 2 : 0
            color: Colors.selection
            anchors.verticalCenter: parent.verticalCenter
            Rectangle {
                width: parent.width * root.level / 100
                Behavior on width {
                    NumberAnimation {
                        duration: Tokens.motionDuration
                        easing.type: Easing.OutCubic
                    }
                }
                height: parent.height
                radius: parent.radius
                color: Colors.accent
            }
        }
        Caption {
            width: Tokens.iconSize * 2
            text: root.level
            horizontalAlignment: Text.AlignRight
            anchors.verticalCenter: parent.verticalCenter
        }
    }
}
