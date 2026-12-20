import QtQuick
import waku.services as S
import Aeos.Ui

Segment {
    id: root
    flat: true
    visible: S.AudioOutput.available
    glyph: S.AudioOutput.muted ? "\ue74f" : "\ue767"
    hint: "Volume " + S.AudioOutput.volume + "%"
    onClicked: popup.toggle()
    WheelHandler {
        onWheel: event => S.AudioOutput.volume = Math.max(0, Math.min(100, S.AudioOutput.volume + Math.sign(event.angleDelta.y) * 5))
    }
    BarPopup {
        id: popup
        anchor.item: root
        onOpened: Levels.volumeQuietUntil = Levels.quietUntil(true)
        onClosed: Levels.volumeQuietUntil = Levels.quietUntil(false)
        Caption {
            text: root.hint
        }
        VolumeSlider {}
        Segment {
            text: S.AudioOutput.muted ? "Unmute" : "Mute"
            onClicked: S.AudioOutput.muted = !S.AudioOutput.muted
        }
    }
}
