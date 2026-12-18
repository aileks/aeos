import QtQuick
import waku
import Aeos.Theme
import Aeos.Ui

/** A window's live thumbnail, with its icon and title. */
Rectangle {
    id: root
    /** A row of WindowList.snapshot(). */
    required property var openWindow
    property bool selected: false
    property bool live: true
    radius: Tokens.radius
    color: selected ? Colors.selection : "transparent"
    border.color: selected ? Colors.accent : "transparent"

    WindowThumbnail {
        id: thumbnail
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: caption.top
        anchors.margins: Tokens.pillSpacing
        hwnd: root.openWindow.hwnd
        active: root.live
    }
    // Windows without a thumbnail, such as minimized ones, show their icon.
    Image {
        visible: !thumbnail.available
        anchors.centerIn: thumbnail
        width: 2 * Tokens.iconSize
        height: width
        source: root.openWindow.icon
        sourceSize: Qt.size(width, height)
    }
    Row {
        id: caption
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: Tokens.pillSpacing
        height: Tokens.rowHeight
        spacing: Tokens.pillSpacing
        Image {
            anchors.verticalCenter: parent.verticalCenter
            width: Tokens.iconSize
            height: width
            source: root.openWindow.icon
            sourceSize: Qt.size(width, height)
        }
        Caption {
            width: parent.width - Tokens.iconSize - parent.spacing
            height: parent.height
            text: root.openWindow.title
            color: root.selected ? Colors.text : Colors.textMuted
        }
    }
}
