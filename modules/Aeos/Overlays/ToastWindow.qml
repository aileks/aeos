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
    /** When the agent last confirmed `managedApps`. */
    property real bannersCheckedAt: 0
    /** The agent restores Windows banners once the shell has been silent this long. It looks every 5 seconds. */
    property int bannerTimeout: 15000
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
            else if (!reachable && !isSetupRunning && !listener.connected && !listener.reported) {
                listener.reported = true;
                root.agentAlert("Agent unavailable", detail);
            }
            requested = false;
        }
    }
    AgentProcess {
        id: banners
        property real askedAfter: 0
        timeoutMode: AgentProcess.Reply
        function check(): void {
            if (running || !root.managedApps.length)
                return;
            askedAfter = root.bannersCheckedAt;
            request(["notifications"]);
        }
        onAnswered: reply => {
            // The watch has answered since.
            if (askedAfter !== root.bannersCheckedAt)
                return;
            // Banners stay off while the agent isn't running, so the pop-ups go on.
            if (reply?.bannersDisabled === false)
                root.releaseApps();
            else if (reply?.ok && Date.now() - askedAfter < root.bannerTimeout + 10000)
                bannersDue.wait(1000);
        }
    }
    Timer {
        id: bannersDue
        function wait(duration: int): void {
            interval = duration;
            restart();
        }
        onTriggered: banners.check()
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
        const result = Notifications.update(previous, queue, items, quiet ? [] : managedApps);
        previous = available ? result.ids : null;
        queue = result.queue;
    }
    /** Windows shows these apps' banners again. */
    function releaseApps(): void {
        managedApps = [];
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
            listener.check();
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
        onTriggered: {
            if (listener.running)
                return;
            listener.setupRunning = false;
            responseTimeout.restart();
            listener.running = true;
        }
    }
    Timer {
        id: responseTimeout
        interval: 6000
        onTriggered: {
            listener.running = false;
            listener.disconnected();
        }
    }
    Timer {
        id: heartbeat
        interval: 5000
        running: listener.connected && listener.configured
        repeat: true
        onTriggered: listener.check()
    }
    S.Process {
        id: listener
        command: [Preferences.aeosctl, "watch", "--json"]
        stdinEnabled: true
        property bool connected: false
        property bool setupRunning: false
        property bool reported: false
        property int failures: 0
        property bool configured: false
        property bool again: false
        onExited: disconnected()
        function disconnected(): void {
            if (reconnect.running)
                return;
            connected = false;
            responseTimeout.stop();
            // Reconnect once before reporting an outage. The helper alone may have stopped.
            failures = setupRunning ? 0 : failures + 1;
            if (failures === 2 && !reported)
                agent.check();
            else if (failures > 2 && !bannersDue.running)
                banners.check();
            reconnect.interval = setupRunning ? 30000 : Math.min(30000, 1000 * Math.pow(2, failures - 1));
            reconnect.restart();
        }
        function check(): void {
            if (!connected)
                return;
            if (responseTimeout.running) {
                again = true;
                return;
            }
            if (configured)
                S.Notifications.refresh();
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
            responseTimeout.stop();
            const wasBlocked = Surfaces.notificationWarning !== "";
            Surfaces.notificationWarning = reply?.ok ? reply.warning ?? "" : reply?.error ?? "Check the Aeos agent.";
            // Banners stay off until the agent says otherwise, so other failures keep the pop-ups going.
            if (reply?.ok) {
                configured = reply.enabled;
                if (reply.durationMs > 0)
                    root.alertDuration = reply.durationMs;
                if (!root.managedApps.length) {
                    root.previous = null;
                    root.accessRestoredAt = wasBlocked && reply.bannersDisabled ? Date.now() : 0;
                }
                root.managedApps = reply.bannersDisabled ? reply.managedApps : [];
                root.bannersCheckedAt = Date.now();
                bannersDue.wait(root.bannerTimeout);
                root.updateQueue();
            } else {
                configured = true;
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
