pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku
import waku.services as S
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui

BarPopup {
    id: root
    onOpened: {
        S.Notifications.refresh();
        messages.positionViewAtBeginning();
        messages.forceActiveFocus();
    }

    Item {
        width: Tokens.popupWidth
        height: Tokens.pillHeight
        Caption {
            height: parent.height
            font.bold: true
            text: "Notifications" + (messages.count ? "  " + messages.count : "")
        }
        Segment {
            anchors.right: parent.right
            text: "Clear all"
            visible: messages.count > 0
            onClicked: S.Notifications.clear()
        }
    }
    Caption {
        width: Tokens.popupWidth
        height: Tokens.rowHeight
        horizontalAlignment: Text.AlignHCenter
        visible: !messages.count
        text: S.Notifications.available ? "No notifications" : "Notification access unavailable"
        color: Colors.textMuted
    }
    AnimatedList {
        id: messages
        width: Tokens.popupWidth
        height: Math.max(0, Math.min(contentHeight, Tokens.overlayHeight))
        visible: count > 0
        clip: true
        spacing: Tokens.pillSpacing
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar {
            id: scrollbar
            policy: messages.contentHeight > messages.height ? ScrollBar.AlwaysOn : ScrollBar.AlwaysOff
            contentItem: Rectangle {
                implicitWidth: Tokens.pillSpacing
                radius: Tokens.rounded ? width / 2 : 0
                color: scrollbar.pressed ? Colors.accent : Colors.textMuted
            }
        }
        model: ScriptModel {
            objectProp: "id"
            values: root.visible && S.Notifications.available ? S.Notifications.items : []
        }
        Keys.onEscapePressed: root.close()
        delegate: Rectangle {
            id: row
            required property var modelData
            width: messages.width - (messages.contentHeight > messages.height ? Tokens.spacing : 0)
            height: summary.implicitHeight + 2 * Tokens.padding
            radius: Tokens.radius
            color: hover.hovered ? Colors.hover : Colors.bar
            Behavior on color {
                ColorAnimation {
                    duration: Tokens.motionDuration
                }
            }
            border.color: activeFocus ? Colors.accent : Colors.border
            function activate(): void {
                const notificationId = modelData.id;
                root.close();
                S.Notifications.activate(notificationId);
            }
            HoverHandler {
                id: hover
                cursorShape: Qt.PointingHandCursor
            }
            Column {
                id: summary
                x: Tokens.padding
                y: Tokens.padding
                width: parent.width - 2 * Tokens.padding
                spacing: Tokens.pillSpacing
                Row {
                    width: parent.width
                    spacing: Tokens.pillSpacing
                    Caption {
                        width: parent.width - stamp.width - dismiss.width - 2 * parent.spacing
                        height: Tokens.pillHeight
                        text: row.modelData.app
                        color: Colors.accent
                    }
                    Caption {
                        id: stamp
                        height: Tokens.pillHeight
                        text: Preferences.notificationStamp(row.modelData.time)
                        color: Colors.textMuted
                        font.pixelSize: Tokens.smallFontPixelSize
                    }
                    Segment {
                        id: dismiss
                        width: Tokens.pillHeight
                        glyph: "\ue711"
                        hint: "Dismiss"
                        onClicked: S.Notifications.dismiss(row.modelData.id)
                    }
                }
                Caption {
                    width: parent.width
                    text: row.modelData.title
                    visible: !!text
                    font.bold: true
                    wrapMode: Text.Wrap
                }
                Caption {
                    width: parent.width
                    text: row.modelData.body
                    visible: !!text
                    color: Colors.textMuted
                    wrapMode: Text.Wrap
                }
            }
            Keys.onReturnPressed: activate()
            TapHandler {
                onTapped: point => {
                    if (!dismiss.contains(row.mapToItem(dismiss, point.position)))
                        row.activate();
                }
            }
        }
    }
}
