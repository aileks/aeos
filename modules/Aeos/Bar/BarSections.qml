/**
 * Bar's three widget groups: start at the left edge, center in the middle, end at the right edge.
 * waku sizes a window's content to the window, so this item sets no size of its own.
 *
 *     BarSections { start: [ BarWorkspaces {} ]; end: [ BarClock {} ] }
 */
import QtQuick
import Aeos.Theme

Item {
    id: root
    readonly property real edgeSpace: Math.max(0, width - 2 * Tokens.padding - Tokens.spacing)
    readonly property real centerSpace: Math.max(0, width - 2 * (Math.max(startRow.width, endRow.width) + Tokens.padding + Tokens.spacing))
    property alias start: startRow.data
    property alias center: centerRow.data
    property alias end: endRow.data

    Flickable {
        width: Math.min(startRow.width, root.edgeSpace - Math.min(endRow.width, root.edgeSpace / 2))
        height: startRow.height
        contentWidth: startRow.width
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        anchors.left: parent.left
        anchors.leftMargin: Tokens.padding
        anchors.verticalCenter: parent.verticalCenter
        Row {
            id: startRow
            spacing: Tokens.spacing
        }
    }

    Flickable {
        width: Math.min(root.centerSpace, centerRow.width)
        height: centerRow.height
        contentWidth: centerRow.width
        anchors.centerIn: parent
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Row {
            id: centerRow
            spacing: Tokens.spacing
        }
    }

    Flickable {
        width: Math.min(endRow.width, root.edgeSpace - Math.min(startRow.width, root.edgeSpace / 2))
        height: endRow.height
        contentWidth: endRow.width
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        anchors.right: parent.right
        anchors.rightMargin: Tokens.padding
        anchors.verticalCenter: parent.verticalCenter
        Row {
            id: endRow
            spacing: Tokens.spacing
        }
    }
}
