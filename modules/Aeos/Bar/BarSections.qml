// The bar's three groups of widgets: start at the left edge, center in the middle, end at the
// right edge. waku sizes a window's content to the window, so this item sets no size of its own.
//
//     BarSections { start: [ BarWorkspaces {} ]; end: [ BarClock {} ] }
import QtQuick
import Aeos.Theme

Item {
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

    Row {
        id: centerRow

        anchors.centerIn: parent
        spacing: Tokens.spacing
    }

    Row {
        id: endRow

        anchors.right: parent.right
        anchors.rightMargin: Tokens.padding
        anchors.verticalCenter: parent.verticalCenter
        spacing: Tokens.spacing
    }
}
