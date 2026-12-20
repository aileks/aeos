import QtQuick.Controls.Basic
import waku.services as S
import Aeos.Theme

Slider {
    width: Tokens.popupWidth
    enabled: S.AudioOutput.available
    palette.highlight: Colors.accent
    to: 100
    stepSize: 1
    value: S.AudioOutput.volume
    onMoved: S.AudioOutput.volume = value
}
