pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Ui
import Aeos.Theme

Row {
    id: root
    spacing: Tokens.pillSpacing
    visible: implicitWidth > 0
    S.TaskbarModel {
        id: apps
        service: S.TaskbarService
        window: root.Window.window
        grouping: true
        monitorExclusive: true
        showOnlyVisible: true
        strictFiltering: true
    }
    Repeater {
        model: apps
        delegate: Segment {
            flat: true
            required property var model
            visible: model.running
            selected: model.active
            image: String(model.iconUrl).endsWith("/0") ? "" : model.iconUrl
            glyph: image.toString() ? "" : "\ue737"
            hint: model.tooltip
            text: model.windowCount > 1 ? String(model.windowCount) : ""
            onClicked: apps.activate(model.index)
        }
    }
}
