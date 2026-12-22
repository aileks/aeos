import QtQuick
import waku
import Aeos.Theme

PanelWindow {
    // A hidden overlay has no screen yet. Size it for the primary one.
    readonly property var shownScreen: screen ?? ScreenList.screens.find(entry => entry.primary)
    visible: false
    implicitWidth: Tokens.overlayWidth
    implicitHeight: Tokens.overlayHeight
    layer: WlrLayer.Overlay
    keyboardFocus: WlrKeyboardFocus.OnDemand
    dismissOnEscape: true
    dismissOnBlur: true
    // Window stays clear so the surface can round its corners.
    color: "transparent"
    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius
        color: Colors.surface
        border.color: Colors.border
    }
}
