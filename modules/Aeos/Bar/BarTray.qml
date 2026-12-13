pragma ComponentBehavior: Bound
import QtQuick
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Ui

Row {
    id: root
    property bool expanded: false
    visible: S.Systray.available && icons.count > 0
    spacing: Tokens.pillSpacing
    add: Transition {
        NumberAnimation {
            property: "opacity"
            from: 0
            to: 1
            duration: Tokens.motionDuration
        }
    }
    Repeater {
        id: icons
        model: S.Systray.icons
        delegate: Rectangle {
            id: icon
            required property var model
            width: Tokens.pillHeight
            height: width
            visible: root.expanded && !model.hidden
            radius: Tokens.radius
            color: hover.hovered ? Colors.hover : "transparent"
            Behavior on color {
                ColorAnimation {
                    duration: Tokens.motionDuration
                }
            }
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
    Segment {
        glyph: root.expanded ? "\ue76c" : "\ue76b"
        hint: root.expanded ? "Hide tray icons" : "Show tray icons"
        onClicked: root.expanded = !root.expanded
    }
}
