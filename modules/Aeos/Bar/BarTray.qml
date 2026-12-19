pragma ComponentBehavior: Bound
import QtQuick
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Ui

Segment {
    id: root
    flat: true
    visible: S.Systray.available && S.Systray.icons.count > 0
    glyph: popup.visible ? "" : ""
    hint: "Tray icons"
    onClicked: popup.toggle()

    BarPopup {
        id: popup
        anchor.item: root
        Grid {
            // waku's own Tray widget defaults to 5 icons per row.
            columns: 5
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
                model: S.Systray.icons
                delegate: Rectangle {
                    id: icon
                    required property var model
                    width: Tokens.pillHeight
                    height: width
                    visible: !model.hidden
                    radius: Tokens.controlRadius
                    color: tap.pressed ? Colors.selection : hover.hovered ? Colors.hover : "transparent"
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
                        cursorShape: Qt.PointingHandCursor
                    }
                    Tooltip {
                        text: icon.model.tooltip
                    }
                    TapHandler {
                        id: tap
                        acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
                        onTapped: (point, button) => {
                            if (button === Qt.LeftButton && tapCount === 2)
                                S.Systray.doubleClick(icon.model.id);
                            // waku closes an active popup on blur. Let the native menu take focus.
                            if (button === Qt.RightButton)
                                popup.wasActive = false;
                            S.Systray.click(icon.model.id, button);
                            if (button === Qt.MiddleButton)
                                popup.close();
                        }
                    }
                }
            }
        }
    }
}
