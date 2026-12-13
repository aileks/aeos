// The bar's three groups of widgets: start at the left edge, center in the middle, end at the
// right edge. waku sizes a window's content to the window, so this item sets no size of its own.
//
//     BarSections { start: [ BarWorkspaces {} ]; end: [ BarClock {} ] }
import QtQuick
import Aeos.Theme

Item {
    id: root
    readonly property real centerSpace: Math.max(0, width - 2 * (Math.max(startRow.width, endRow.width) + Tokens.padding + Tokens.spacing))
    property alias start: startRow.data
    property alias center: centerRow.data
    property alias end: endRow.data

    Row {
        id: startRow

        anchors.left: parent.left
        anchors.leftMargin: Tokens.padding
        anchors.verticalCenter: parent.verticalCenter
        spacing: Tokens.spacing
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

    Row {
        id: endRow

        anchors.right: parent.right
        anchors.rightMargin: Tokens.padding
        anchors.verticalCenter: parent.verticalCenter
        spacing: Tokens.spacing
    }
}
