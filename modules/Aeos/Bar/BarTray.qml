pragma ComponentBehavior: Bound
import QtQuick
import waku
import waku.services as S
import Aeos.Theme

Row {
    visible: S.Systray.available && implicitWidth > 0
    spacing: Tokens.pillSpacing
    Repeater {
        model: S.Systray.icons
        delegate: Rectangle {
            id: icon
            required property var model
            width: Tokens.pillHeight
            height: width
            visible: !model.hidden
            radius: Tokens.radius
            color: hover.hovered ? Colors.hover : "transparent"
            Image {
                anchors.centerIn: parent
                width: Tokens.iconSize
                height: width
                source: icon.model.iconUrl
                cache: false
            }
            HoverHandler {
                id: hover
            }
            Tooltip {
                text: icon.model.tooltip
            }
            TapHandler {
                acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
                onTapped: (point, button) => {
                    if (button === Qt.LeftButton && tapCount === 2)
                        S.Systray.doubleClick(icon.model.id);
                    S.Systray.click(icon.model.id, button);
                }
            }
        }
    }
}
