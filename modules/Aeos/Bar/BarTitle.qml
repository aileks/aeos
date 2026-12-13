pragma ComponentBehavior: Bound
// The title of the focused window.
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Ui

Caption {
    id: root
    readonly property string focusedTitle: {
        let title = "";
        for (let i = 0; i < windows.count; i++) {
            const row = windows.itemAt(i) as WindowRow;
            if (row?.isActive)
                title = row.title;
        }
        return title;
    }
    component WindowRow: Item {
        required property var model
        readonly property bool isActive: model.active
        readonly property string title: model.title
    }

    visible: focusedTitle !== ""
    width: Math.min(implicitWidth, Tokens.popupWidth)
    height: Tokens.pillHeight
    text: focusedTitle

    S.TaskbarModel {
        id: taskbar
        service: S.TaskbarService
        window: root.Window.window
        grouping: false
        showOnlyVisible: true
        strictFiltering: true
    }
    Repeater {
        id: windows
        model: taskbar
        delegate: WindowRow {}
    }
}
