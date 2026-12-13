// The Windows virtual desktops as pills. A click shows a desktop, the wheel steps through them.
pragma ComponentBehavior: Bound

import QtQuick
import waku
import waku.services as S
import Aeos.Theme

Row {
    id: root

    // The HMONITOR of the bar window this widget sits in.
    readonly property real monitorHandle: QsWindow.window ? QsWindow.window.monitorHandle : 0
    // Virtual desktops belong to no monitor, so the service lists one entry with handle 0 that
    // every bar shows.
    readonly property var monitor: S.Workspaces.monitors.find(entry => entry.handle === monitorHandle || entry.handle === 0) ?? null

    visible: S.Workspaces.connected && monitor !== null
    spacing: Tokens.pillSpacing

    Repeater {
        // Rows are matched by id, so a change updates the pills in place.
        model: ScriptModel {
            objectProp: "id"
            values: root.monitor ? root.monitor.workspaces : []
        }

        delegate: Rectangle {
            id: pill

            required property var modelData

            width: Math.max(Tokens.pillHeight, label.implicitWidth + 2 * Tokens.padding)
            height: Tokens.pillHeight
            radius: Tokens.radius
            color: modelData.focused ? Colors.selection : hover.hovered ? Colors.hover : "transparent"
            Behavior on color {
                ColorAnimation {
                    duration: Tokens.motionDuration
                }
            }

            Text {
                id: label

                anchors.centerIn: parent
                color: pill.modelData.focused ? Colors.accent : pill.modelData.hasWindows ? Colors.text : Colors.textMuted
                font.family: Tokens.fontFamily
                font.pixelSize: Tokens.smallFontPixelSize
                text: pill.modelData.label
            }

            HoverHandler {
                id: hover
                cursorShape: Qt.PointingHandCursor
            }

            TapHandler {
                onTapped: S.Workspaces.focus(root.monitorHandle, pill.modelData.id)
            }
        }
    }

    WheelHandler {
        onWheel: event => event.angleDelta.y > 0 ? S.Workspaces.focusPrevious(root.monitorHandle) : S.Workspaces.focusNext(root.monitorHandle)
    }
}
