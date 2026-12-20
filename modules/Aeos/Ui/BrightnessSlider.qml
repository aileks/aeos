import QtQuick.Controls.Basic
import waku.services as S
import Aeos.Theme

Slider {
    width: Tokens.popupWidth
    enabled: S.ControlCenter.brightnessAvailable
    palette.highlight: Colors.accent
    to: 100
    stepSize: 1
    value: S.ControlCenter.brightness
    onMoved: S.ControlCenter.setBrightness(value)
}
