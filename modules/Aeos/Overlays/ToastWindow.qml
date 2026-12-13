import QtQuick
import waku
import waku.services as S
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui

PanelWindow {
    id: root
    property int durationMs: 0
    property var previous: null
    property var queue: []
    readonly property var current: queue[0] ?? null

    screen: ScreenList.primary
    layer: WlrLayer.Overlay
    keyboardFocus: WlrKeyboardFocus.None
    anchors.top: true
    anchors.right: true
    margins.top: Tokens.barHeight + Tokens.spacing
    margins.right: Tokens.spacing
    implicitWidth: Tokens.popupWidth
    implicitHeight: summary.implicitHeight + 2 * Tokens.padding
    exclusiveZone: 0
    color: Colors.surface
    visible: current !== null

    S.Process {
        running: Preferences.installed
        command: [S.Shell.env("ProgramFiles") + "/aeos/aeosctl.exe", "notifications", "--json"]
        stdout: S.SplitParser {
            onRead: line => {
                const state = JSON.parse(line);
                if (state.bannersDisabled)
                    root.durationMs = state.durationMs;
            }
        }
    }
    Connections {
        target: S.Notifications
        function onChanged(): void {
            const items = S.Notifications.items;
            const ids = items.map(entry => entry.id);
            if (root.previous && root.durationMs && !S.ControlCenter.dndActive) {
                const fresh = items.filter(entry => !root.previous.includes(entry.id));
                root.queue = root.queue.filter(entry => ids.includes(entry.id)).concat(fresh.reverse());
            } else {
                root.queue = [];
            }
            root.previous = S.Notifications.available ? ids : null;
        }
    }
    onCurrentChanged: if (current)
        timeout.restart()
    Timer {
        id: timeout
        interval: root.durationMs
        onTriggered: root.queue = root.queue.slice(1)
    }
    Column {
        id: summary
        anchors.centerIn: parent
        width: parent.width - 2 * Tokens.padding
        spacing: Tokens.pillSpacing
        Caption {
            width: parent.width
            text: root.current?.app ?? ""
            color: Colors.accent
        }
        Caption {
            width: parent.width
            text: root.current?.title ?? ""
        }
        Caption {
            width: parent.width
            text: root.current?.body ?? ""
            wrapMode: Text.Wrap
            color: Colors.textMuted
        }
        TapHandler {
            onTapped: {
                const id = root.current.id;
                root.queue = root.queue.slice(1);
                S.Notifications.activate(id);
            }
        }
    }
}
