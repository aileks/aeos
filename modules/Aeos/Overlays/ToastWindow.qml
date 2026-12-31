import QtQuick
import waku.services as S
import Aeos.Settings
import Aeos.Services
import Aeos.Theme
import Aeos.Ui
import "notifications.js" as Notifications

CornerOverlay {
    id: root
    property int alertDuration: 5000
    property var managedApps: []
    /** Only while Aeos has the desktop: the apps that stay quiet. Every other one gets pop-ups. Otherwise null. */
    property var mutedApps: null
    /** Failed connections in a row before the shell waits for the agent to call when it starts. That takes about 30 seconds. */
    property int connectionAttempts: 6
    /** When notification access came back, until waku has read the history again. Otherwise 0. */
    property real accessRestoredAt: 0
    readonly property bool available: S.Notifications.available && S.NotificationFeed.available
    readonly property bool quiet: S.ControlCenter.dndActive
    property var previous: null
    property var queue: []
    property var alerts: []
    readonly property var alert: alerts[0] ?? null
    readonly property var current: alert ?? queue[0] ?? null
    function notificationListener(pid: string): string {
        if (!Preferences.installed || !listener.running || !responseTimeout.running || String(listener.processId) !== pid)
            return "unknown";
        return available ? "ready" : "unavailable";
    }
    function showAgentStatus(): void {
        agent.requested = true;
        agent.check();
    }
    function agentAlert(title: string, detail: string): void {
        alerts = alerts.concat({
            app: "Aeos",
            title,
            body: detail,
            destination: "keys"
        });
    }
    HotkeyStatus {
        id: agent
        property bool requested: false
        onFinished: {
            if (requested)
                root.agentAlert(reachable ? "Agent running" : "Agent unavailable", detail);
            else if (!reachable && !isSetupRunning && !isSupervised && !listener.connected && !listener.reported) {
                listener.reported = true;
                root.agentAlert("Agent unavailable", detail);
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
    Connections {
        target: Updates
        function onAnnounced(title: string, body: string): void {
            root.alerts = root.alerts.concat({
                app: "Aeos",
                title: title,
                body: body,
                destination: "updates"
            });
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

    implicitHeight: summary.implicitHeight + 2 * Tokens.padding
    visible: current !== null

    function updateQueue(): void {
        const items = Array.from(S.NotificationFeed.notifications.values);
        if (accessRestoredAt && items.length) {
            // Windows already showed these. Stop trusting times soon, because apps can set any time.
            if (previous && Date.now() - accessRestoredAt < 10000)
                previous = previous.concat(items.filter(item => item.time < accessRestoredAt).map(item => item.id));
            accessRestoredAt = 0;
        }
        const result = Notifications.update(previous, queue, items, quiet ? [] : managedApps, quiet ? null : mutedApps);
        previous = available ? result.ids : null;
        queue = result.queue;
    }
    function checkBanners(): void {
        if (listener.connected) {
            listener.check();
            return;
        }
        listener.failures = 0;
        listener.connect();
    }
    /** The agent calls without a connection only while Windows shows the banners, such as after it starts. */
    function agentCalled(): void {
        if (!listener.connected)
            releaseApps();
        checkBanners();
    }
    /** Windows shows these apps' banners again. */
    function releaseApps(): void {
        managedApps = [];
        mutedApps = null;
        updateQueue();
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
            root.checkBanners();
        }
    }
    // Let waku fill its asynchronous history before asking the agent to take over.
    Component.onCompleted: if (Preferences.installed)
        S.Notifications.refresh()
    onAvailableChanged: Qt.callLater(listener.check)
    Timer {
        id: reconnect
        interval: 1000
        running: Preferences.installed
        onTriggered: listener.connect()
    }
    Timer {
        id: responseTimeout
        interval: 6000
        onTriggered: {
            listener.running = false;
            listener.disconnected();
        }
    }
    S.Process {
        id: listener
        command: [Preferences.aeosctl, "watch", "--json"]
        stdinEnabled: true
        property bool connected: false
        property bool setupRunning: false
        property bool reported: false
        property int failures: 0
        property bool again: false
        onExited: disconnected()
        function connect(): void {
            if (!Preferences.installed || running)
                return;
            reconnect.stop();
            setupRunning = false;
            responseTimeout.restart();
            running = true;
        }
        // Banners stay off while the agent isn't running, so the pop-ups go on.
        function disconnected(): void {
            if (reconnect.running)
                return;
            connected = false;
            responseTimeout.stop();
            // Reconnect once before reporting an outage. The helper alone may have stopped.
            failures = setupRunning ? 0 : failures + 1;
            if (failures === 2 && !reported)
                agent.check();
            if (failures >= root.connectionAttempts)
                return;
            reconnect.interval = setupRunning ? 30000 : 1000 * Math.pow(2, failures - 1);
            reconnect.restart();
        }
        function check(): void {
            if (!connected)
                return;
            if (responseTimeout.running) {
                again = true;
                return;
            }
            responseTimeout.restart();
            write(root.available ? "1" : "0");
        }
        stdout: S.SplitParser {
            onRead: line => {
                try {
                    listener.answer(JSON.parse(line));
                } catch (e) {
                    listener.running = false;
                    listener.disconnected();
                }
            }
        }
        function answer(reply: var): void {
            setupRunning = !!reply.setupRunning;
            if (reply.connected) {
                responseTimeout.stop();
                failures = 0;
                connected = true;
                if (reported)
                    root.agentAlert("Agent reconnected", "");
                reported = false;
                again = false;
                check();
                return;
            }
            if (!connected)
                return;
            if (reply.changed) {
                if (!reply.bannersDisabled)
                    root.releaseApps();
                check();
                return;
            }
            responseTimeout.stop();
            const wasBlocked = Surfaces.notificationWarning !== "";
            Surfaces.notificationWarning = reply?.ok ? reply.warning ?? "" : reply?.error ?? "Check the Aeos agent.";
            // waku 0.13.4 reads the history again after each message, but not when notification access changes.
            if (wasBlocked !== (Surfaces.notificationWarning !== ""))
                S.Notifications.refresh();
            // Banners stay off until the agent says otherwise, so other failures keep the pop-ups going.
            if (reply?.ok) {
                if (reply.durationMs > 0)
                    root.alertDuration = reply.durationMs;
                if (!root.managedApps.length && !root.mutedApps) {
                    root.previous = null;
                    root.accessRestoredAt = wasBlocked && reply.bannersDisabled ? Date.now() : 0;
                }
                root.managedApps = reply.bannersDisabled ? reply.managedApps : [];
                root.mutedApps = reply.bannersDisabled ? reply.mutedApps ?? null : null;
                root.updateQueue();
            } else {
                if (reply?.bannersDisabled === false)
                    root.releaseApps();
            }
            if (again) {
                again = false;
                Qt.callLater(check);
            }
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
