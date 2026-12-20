import QtQuick
import waku
import Aeos.Theme

ShellOverlay {
    screen: ScreenList.primary
    keyboardFocus: WlrKeyboardFocus.None
    dismissOnEscape: false
    dismissOnBlur: false
    anchors.top: true
    anchors.right: true
    margins.top: Tokens.barHeight + Tokens.spacing
    margins.right: Tokens.spacing
    implicitWidth: Tokens.popupWidth
    exclusiveZone: 0
}
