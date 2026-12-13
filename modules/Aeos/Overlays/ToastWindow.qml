import QtQuick
import waku
import waku.services as S
import Aeos.Settings
import Aeos.Services
import Aeos.Theme
import Aeos.Ui

PanelWindow {
    id: root
    property int durationMs: 0
    property int alertDuration: 5000
    property var previous: null
    property var queue: []
    property var alert: null
    readonly property var current: alert ?? queue[0] ?? null
    Connections {
        target: FocusTimer
        function onFinished(period: string): void {
            root.alert = {
                app: "Aeos timer",
                title: period + " complete",
                body: FocusTimer.label + " is ready"
            };
            chime.running = true;
        }
    }
    S.Process {
        id: chime
        command: ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", "[System.Media.SystemSounds]::Asterisk.Play(); [Threading.Thread]::Sleep(1500)"]
    }
    function dismiss(): void {
        if (alert)
            alert = null;
        else
            queue = queue.slice(1);
    }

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
        command: [Preferences.aeosctl, "notifications", "--json"]
        stdout: S.SplitParser {
            onRead: line => {
                const state = JSON.parse(line);
                if (state.durationMs > 0)
                    root.alertDuration = state.durationMs;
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
    onCurrentChanged: if (current) {
        reveal.play();
        timeout.restart();
    }
    Timer {
        id: timeout
        interval: root.alert ? root.alertDuration : root.durationMs
        onTriggered: root.dismiss()
    }
    Column {
        id: summary
        opacity: reveal.progress
        transform: Reveal {
            id: reveal
            shown: root.visible
        }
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
                if (root.alert) {
                    root.dismiss();
                    Surfaces.toggle("timer");
                    return;
                }
                const id = root.current.id;
                root.queue = root.queue.slice(1);
                S.Notifications.activate(id);
            }
        }
    }
}
