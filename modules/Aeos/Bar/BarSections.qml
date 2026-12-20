/**
 * Bar's three widget groups: start at the left edge, center in the middle, end at the right edge.
 * waku sizes a window's content to the window, so this item sets no size of its own.
 *
 *     BarSections { start: [ BarWorkspaces {} ]; end: [ BarClock {} ] }
 */
pragma ComponentBehavior: Bound
import QtQuick
import Aeos.Theme

Item {
    id: root
    readonly property real edgeSpace: Math.max(0, width - 2 * Tokens.padding - Tokens.spacing)
    readonly property real centerSpace: Math.max(0, width - 2 * (Math.max(startSection.contentWidth, endSection.contentWidth) + Tokens.padding + Tokens.spacing))
    property alias start: startSection.widgets
    property alias center: centerSection.widgets
    property alias end: endSection.widgets

    component Section: Flickable {
        property alias widgets: row.data
        height: row.height
        contentWidth: row.width
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        anchors.verticalCenter: parent.verticalCenter
        Row {
            id: row
            spacing: Tokens.spacing
        }
    }

    Section {
        id: startSection
        width: Math.min(contentWidth, root.edgeSpace - Math.min(endSection.contentWidth, root.edgeSpace / 2))
        anchors.left: parent.left
        anchors.leftMargin: Tokens.padding
    }
    Section {
        id: centerSection
        width: Math.min(root.centerSpace, contentWidth)
        anchors.horizontalCenter: parent.horizontalCenter
    }
    Section {
        id: endSection
        width: Math.min(contentWidth, root.edgeSpace - Math.min(startSection.contentWidth, root.edgeSpace / 2))
        anchors.right: parent.right
        anchors.rightMargin: Tokens.padding
    }
}
