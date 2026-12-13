import QtQuick
import waku
import Aeos.Theme

PanelWindow {
    visible: false
    implicitWidth: Tokens.overlayWidth
    implicitHeight: Tokens.overlayHeight
    layer: WlrLayer.Overlay
    keyboardFocus: WlrKeyboardFocus.OnDemand
    dismissOnEscape: true
    dismissOnBlur: true
    color: Colors.surface
}
