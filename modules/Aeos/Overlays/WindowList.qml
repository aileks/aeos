pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S

Instantiator {
    id: root
    required property var window
    signal focused(hwnd: double)

    /** Plain copies of the rows, each with hwnd, title, and icon. */
    function snapshot(): var {
        const listed = [];
        for (let row = 0; row < count; ++row) {
            const entry = objectAt(row) as ListedWindow;
            if (entry && entry.running && entry.hwnd > 0)
                listed.push({
                    hwnd: entry.hwnd,
                    title: entry.title,
                    icon: entry.icon
                });
        }
        return listed;
    }

    /** The window with the keyboard, or null if the taskbar doesn't list it. */
    function focusedWindow(): var {
        const foreground = S.WindowControl.foreground();
        for (let row = 0; row < count; ++row) {
            const entry = objectAt(row) as ListedWindow;
            if (entry && entry.running && entry.hwnd === foreground)
                return {
                    exe: entry.exe,
                    uniqueId: entry.uniqueId
                };
        }
        return null;
    }

    component ListedWindow: QtObject {
        required property double hwnd
        required property string title
        required property string exe
        required property string uniqueId
        required property url iconUrl
        required property bool active
        required property bool running
        readonly property url icon: String(iconUrl).endsWith("/0") ? "" : iconUrl
        onActiveChanged: if (active)
            root.focused(hwnd)
        Component.onCompleted: if (active)
            root.focused(hwnd)
    }

    model: S.TaskbarModel {
        service: S.TaskbarService
        window: root.window
        grouping: false
        showOnlyVisible: false
        strictFiltering: true
        monitorExclusive: false
    }
    delegate: ListedWindow {}
}
