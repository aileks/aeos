import QtQuick
import waku
import Aeos.Ui
import Aeos.Services
import "layouts.js" as Layouts

/** Layout of the workspace shown on this bar's monitor. A click switches to the next one. */
Segment {
    id: root
    flat: true
    readonly property real monitorHandle: QsWindow.window ? QsWindow.window.monitorHandle : 0
    readonly property var monitor: WorkspaceState.monitorFor(monitorHandle)
    readonly property string layoutName: Layouts.layoutName(monitor?.layout ?? "")
    readonly property string shortName: Layouts.layoutShortName(monitor?.layout ?? "")
    visible: monitor !== null
    glyph: ""
    text: shortName
    hint: "Layout: " + layoutName
    onClicked: WorkspaceState.run(["layout", "--monitor", String(root.monitorHandle)])
}
