pragma ComponentBehavior: Bound
import QtQuick
import Aeos.Theme

/**
 * A titled list whose rows can be dragged to reorder them, or into another group with the same
 * dragKey. A drop emits moved with the dragged id and the id it now goes before ("" for the end).
 */
Column {
    id: root

    property string title
    property var ids: []
    /** Label for each id. */
    property var names: ({})
    property string dragKey
    /** Shows the labels dimmed, for groups of hidden things. */
    property bool muted: false
    signal moved(string id, string beforeId)

    property bool dragging: false
    z: dragging ? 1 : 0

    Caption {
        text: root.title
        color: Colors.accent
        height: Tokens.pillHeight
    }

    Item {
        id: list
        width: root.width
        height: Math.max(1, root.ids.length) * Tokens.rowHeight
        /** Row the dragged one would go before, or -1. */
        property int target: -1

        Caption {
            visible: root.ids.length === 0
            x: Tokens.padding
            height: Tokens.rowHeight
            text: "None"
            color: Colors.textMuted
        }

        Column {
            id: rows
            width: parent.width
            Repeater {
                model: root.ids
                // The row keeps its slot in the column. Only the tile inside it moves while dragged.
                delegate: Item {
                    id: row
                    required property string modelData
                    width: rows.width
                    height: Tokens.rowHeight
                    z: dragger.active ? 1 : 0

                    Rectangle {
                        id: tile
                        // The drop reads the id here, since a drag source is typed only as QObject.
                        objectName: row.modelData
                        width: row.width
                        height: row.height
                        radius: Tokens.controlRadius
                        color: dragger.active ? Colors.selection : hover.hovered ? Colors.hover : "transparent"
                        Drag.active: dragger.active
                        Drag.keys: [root.dragKey]
                        Drag.hotSpot.x: width / 2
                        Drag.hotSpot.y: height / 2

                        Row {
                            anchors.verticalCenter: parent.verticalCenter
                            x: Tokens.padding
                            spacing: Tokens.pillSpacing
                            // Six-dot grip, Material's drag_indicator scaled to the icon size.
                            // Segoe Fluent Icons has no dot grip.
                            Grid {
                                width: Tokens.iconSize
                                columns: 2
                                spacing: 2
                                leftPadding: 4
                                anchors.verticalCenter: parent.verticalCenter
                                Repeater {
                                    model: 6
                                    delegate: Rectangle {
                                        width: 3
                                        height: 3
                                        radius: width / 2
                                        color: Colors.textMuted
                                    }
                                }
                            }
                            Caption {
                                text: root.names[row.modelData] ?? row.modelData
                                color: root.muted ? Colors.textMuted : Colors.text
                                anchors.verticalCenter: parent.verticalCenter
                            }
                        }
                        HoverHandler {
                            id: hover
                            cursorShape: dragger.active ? Qt.ClosedHandCursor : Qt.OpenHandCursor
                        }
                        DragHandler {
                            id: dragger
                            // Takes the drag from the settings page's Flickable.
                            grabPermissions: PointerHandler.CanTakeOverFromAnything
                            onActiveChanged: {
                                root.dragging = active;
                                if (active)
                                    return;
                                tile.Drag.drop();
                                tile.x = 0;
                                tile.y = 0;
                            }
                        }
                    }
                }
            }
        }

        Rectangle {
            visible: list.target >= 0
            y: list.target * Tokens.rowHeight - height / 2
            width: list.width
            height: 2
            color: Colors.accent
        }

        DropArea {
            anchors.fill: parent
            keys: [root.dragKey]
            onPositionChanged: drag => list.target = Math.max(0, Math.min(root.ids.length, Math.round(drag.y / Tokens.rowHeight)))
            onExited: list.target = -1
            onDropped: drop => {
                const id = drop.source.objectName;
                const beforeId = root.ids[list.target] ?? "";
                list.target = -1;
                // The move rebuilds the rows, so it waits until the dragged row's handler is done.
                Qt.callLater(() => root.moved(id, beforeId));
            }
        }
    }
}
