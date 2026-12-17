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
    // The window stays clear so the surface can round its corners.
    color: "transparent"
    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius
        color: Colors.surface
    }
}
