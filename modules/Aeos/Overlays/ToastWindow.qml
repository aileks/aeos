import QtQuick
import waku
import waku.services as S
import Aeos.Settings
import Aeos.Services
import Aeos.Theme
import Aeos.Ui
import "notifications.js" as Notifications

PanelWindow {
    id: root
    property int alertDuration: 5000
    property var managedApps: []
    readonly property bool available: S.Notifications.available && S.NotificationFeed.available
    readonly property bool quiet: S.ControlCenter.dndActive
    property var previous: null
    property var queue: []
    property var alerts: []
    readonly property var alert: alerts[0] ?? null
    readonly property var current: alert ?? queue[0] ?? null
    function notificationListener(pid: string): string {
        if (!Preferences.installed || !listener.running || !watchdog.running || String(listener.processId) !== pid)
            return "unknown";
        return available ? "ready" : "unavailable";
    }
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
    // Window stays clear so the surface can round its corners.
    color: "transparent"
    Rectangle {
        anchors.fill: parent
        radius: Tokens.radius
        color: Colors.surface
    }
    visible: current !== null

    function updateQueue(): void {
        const items = Array.from(S.NotificationFeed.notifications.values);
        const result = Notifications.update(previous, queue, items, quiet ? [] : managedApps);
        previous = available ? result.ids : null;
        queue = result.queue;
    }
    onQuietChanged: {
        previous = null;
        updateQueue();
    }
    Connections {
        target: S.NotificationFeed.notifications
        function onValuesChanged(): void {
            // A refresh inserts each row separately. Process the finished list once.
            Qt.callLater(root.updateQueue);
        }
    }
    Connections {
        target: Surfaces
        function onNotificationSettingsChanged(): void {
            listener.check();
        }
    }
    // Let waku fill its asynchronous history before asking the agent to take over.
    Component.onCompleted: if (Preferences.installed)
        S.Notifications.refresh()
    Timer {
        interval: 1000
        running: Preferences.installed
        onTriggered: heartbeat.running = true
    }
    Timer {
        id: heartbeat
        interval: listener.configured ? 5000 : 15000
        triggeredOnStart: true
        repeat: true
        onTriggered: listener.check()
    }
    S.Process {
        id: listener
        property bool configured: false
        property var answer: null
        property bool again: false
        function check(): void {
            if (!heartbeat.running)
                return;
            if (running) {
                again = true;
                return;
            }
            if (configured)
                S.Notifications.refresh();
            answer = null;
            command = [Preferences.aeosctl, "notifications", "--listener", String(root.available), "--json"];
            watchdog.restart();
            running = true;
        }
        function complete(reply: var): void {
            if (reply?.ok) {
                configured = reply.enabled;
                if (reply.durationMs > 0)
                    root.alertDuration = reply.durationMs;
            }
            Surfaces.notificationWarning = reply?.ok ? reply.warning ?? "" : reply?.error ?? "Check the Aeos agent.";
            if (!root.managedApps.length)
                root.previous = null;
            root.managedApps = reply?.ok && reply.bannersDisabled ? reply.managedApps : [];
            root.updateQueue();
            if (again) {
                again = false;
                Qt.callLater(check);
            }
        }
        stdout: S.SplitParser {
            onRead: line => {
                try {
                    listener.answer = JSON.parse(line);
                } catch (e) {
                    listener.answer = null;
                }
            }
        }
        onExited: if (watchdog.running) {
            watchdog.stop();
            complete(answer);
        }
    }
    Timer {
        id: watchdog
        interval: 6000
        onTriggered: {
            listener.running = false;
            listener.complete(null);
        }
    }
    onCurrentChanged: if (current) {
        Qt.callLater(reveal.play);
        timeout.restart();
    }
    Timer {
        id: timeout
        interval: root.alertDuration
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
        anchors.left: parent.left
        anchors.leftMargin: Tokens.padding
        anchors.verticalCenter: parent.verticalCenter
        width: parent.width - 2 * Tokens.padding - (closeButton.visible ? closeButton.width + Tokens.pillSpacing : 0)
        spacing: Tokens.pillSpacing
        Row {
            width: parent.width
            height: Tokens.pillHeight
            spacing: Tokens.pillSpacing
            Image {
                id: icon
                anchors.verticalCenter: parent.verticalCenter
                width: Tokens.iconSize
                height: width
                visible: status === Image.Ready
                source: root.current?.icon ? "file:///" + root.current.icon.replace(/\\/g, "/") : ""
                asynchronous: true
                cache: false
            }
            Caption {
                height: parent.height
                width: parent.width - (icon.visible ? icon.width + parent.spacing : 0)
                text: root.current?.app ?? ""
                color: Colors.accent
            }
        }
        Caption {
            width: parent.width
            text: root.current?.title ?? ""
        }
        Caption {
            width: parent.width
            text: root.current?.body ?? ""
            maximumLineCount: Math.max(1, Math.floor(Tokens.overlayHeight / Tokens.rowHeight))
            visible: text !== ""
            wrapMode: Text.Wrap
            color: Colors.textMuted
        }
        HoverHandler {
            cursorShape: Qt.PointingHandCursor
        }
        TapHandler {
            onTapped: {
                if (!root.current)
                    return;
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
    Segment {
        id: closeButton
        visible: !root.alert && root.current !== null
        anchors.right: parent.right
        anchors.rightMargin: Tokens.padding
        anchors.top: parent.top
        anchors.topMargin: Tokens.padding
        opacity: reveal.progress
        width: Tokens.pillHeight
        glyph: "\ue711"
        hint: "Dismiss"
        onClicked: {
            const id = root.current.id;
            root.dismiss();
            S.Notifications.dismiss(id);
        }
    }
}
