// Aeos workspaces of this bar's monitor as pills: the ones with windows and the shown one. A click
// shows a workspace, the wheel steps through the pills.
pragma ComponentBehavior: Bound

import QtQuick
import waku
import Aeos.Theme
import Aeos.Services
import "workspaces.js" as Workspaces

Row {
    id: root

    // The HMONITOR of the bar window this widget sits in.
    readonly property real monitorHandle: QsWindow.window ? QsWindow.window.monitorHandle : 0
    readonly property var monitor: WorkspaceState.monitorFor(monitorHandle)

    function show(number: int): void {
        if (number > 0)
            WorkspaceState.run(["workspace", String(number), "--monitor", String(monitorHandle)]);
    }

    visible: monitor !== null
    spacing: Tokens.pillSpacing

    Repeater {
        // Rows are matched by number, so a change updates the pills in place.
        model: ScriptModel {
            objectProp: "number"
            values: Workspaces.pills(root.monitor)
        }

        delegate: Rectangle {
            id: pill

            required property var modelData

            width: Math.max(Tokens.pillHeight, label.implicitWidth + 2 * Tokens.padding)
            height: Tokens.pillHeight
            radius: Tokens.controlRadius
            color: modelData.active || tap.pressed ? Colors.selection : hover.hovered ? Colors.hover : "transparent"
            border.color: tap.pressed ? Colors.accent : hover.hovered ? Colors.border : "transparent"
            Behavior on color {
                ColorAnimation {
                    duration: Tokens.motionDuration
                }
            }

            Text {
                id: label

                anchors.centerIn: parent
                color: pill.modelData.active ? Colors.accent : Colors.text
                font.family: Tokens.fontFamily
                font.pixelSize: Tokens.smallFontPixelSize
                text: pill.modelData.number
            }

            HoverHandler {
                id: hover
                cursorShape: Qt.PointingHandCursor
            }

            TapHandler {
                id: tap
                onTapped: root.show(pill.modelData.number)
            }
        }
    }

    WheelHandler {
        onWheel: event => root.show(Workspaces.wheelTarget(root.monitor, event.angleDelta.y > 0 ? -1 : 1))
    }
}
