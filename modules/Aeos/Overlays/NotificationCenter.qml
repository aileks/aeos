pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Ui

ShellOverlay {
    id: root
    name: "notifications"
    onShown: S.Notifications.refresh()
    Item {
        anchors.fill: parent
        anchors.margins: Tokens.spacing
        Caption {
            height: Tokens.pillHeight
            text: !S.Notifications.available ? "Notification access unavailable" : messages.count ? "Notifications" : "No notifications"
        }
        Segment {
            id: clear
            anchors.right: parent.right
            text: "Clear all"
            enabled: messages.count > 0
            onClicked: S.Notifications.clear()
        }
        ListView {
            id: messages
            width: parent.width
            anchors.top: clear.bottom
            anchors.topMargin: Tokens.spacing
            anchors.bottom: parent.bottom
            clip: true
            spacing: Tokens.spacing
            model: S.Notifications.items
            delegate: Item {
                id: row
                required property var modelData
                width: messages.width
                height: Math.max(summary.implicitHeight, dismiss.height)
                Column {
                    id: summary
                    width: parent.width - dismiss.width - Tokens.padding
                    Caption {
                        width: parent.width
                        text: row.modelData.app + "   " + row.modelData.time
                        color: Colors.accent
                    }
                    Caption {
                        width: parent.width
                        text: row.modelData.title
                    }
                    Caption {
                        width: parent.width
                        text: row.modelData.body
                        color: Colors.textMuted
                        wrapMode: Text.Wrap
                    }
                    TapHandler {
                        onTapped: {
                            S.Notifications.activate(row.modelData.id);
                            root.hide();
                        }
                    }
                }
                Segment {
                    id: dismiss
                    anchors.right: parent.right
                    text: "Dismiss"
                    onClicked: S.Notifications.dismiss(row.modelData.id)
                }
            }
        }
    }
}
