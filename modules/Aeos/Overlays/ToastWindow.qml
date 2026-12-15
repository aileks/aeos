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
    property var alerts: []
    readonly property var alert: alerts[0] ?? null
    readonly property var current: alert ?? queue[0] ?? null
    function showAgentStatus(): void {
        agent.requested = true;
        agent.check();
    }
    Timer {
        interval: agent.failures === 1 ? 3000 : 15000
        running: Preferences.installed
        repeat: true
        onTriggered: agent.check()
    }
    HotkeyStatus {
        id: agent
        property int failures: 0
        property bool requested: false
        onFinished: {
            const recovered = failures >= 2 && reachable;
            failures = reachable ? 0 : failures + 1;
            if (requested || recovered || failures === 2) {
                root.alerts = root.alerts.concat({
                    app: "Aeos",
                    title: recovered ? "Agent reconnected" : reachable ? "Agent running" : "Agent unavailable",
                    body: detail,
                    destination: "keys"
                });
            }
            requested = false;
        }
    }
    Connections {
        target: FocusTimer
        function onFinished(period: string): void {
            root.alerts = root.alerts.concat({
                app: "Aeos timer",
                title: period + " complete",
                body: FocusTimer.label + " is ready",
                destination: "timer"
            });
            chime.running = true;
        }
    }
    S.Process {
        id: chime
        command: ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", "[System.Media.SystemSounds]::Asterisk.Play(); [Threading.Thread]::Sleep(1500)"]
    }
    function dismiss(): void {
        if (alert)
            alerts = alerts.slice(1);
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
        Qt.callLater(reveal.play);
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
            animateOnShow: false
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
            visible: text !== ""
            wrapMode: Text.Wrap
            color: Colors.textMuted
        }
        HoverHandler {
            cursorShape: Qt.PointingHandCursor
        }
        TapHandler {
            onTapped: {
                if (root.alert) {
                    const destination = root.alert.destination;
                    root.dismiss();
                    Surfaces.toggle(destination);
                    return;
                }
                const id = root.current.id;
                root.queue = root.queue.slice(1);
                S.Notifications.activate(id);
            }
        }
    }
}
