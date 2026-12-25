pragma Singleton
import QtQuick
import Aeos.Settings
import "../Bar/workspaces.js" as Workspaces

QtObject {
    id: root
    /**
     * One entry per monitor: handle, device, active (1 to 9), fullscreen, layout, and nine workspaces, each
     * with number, layout, and windows (hwnd, title, floating, minimized).
     */
    property var monitors: []
    readonly property bool isFullscreen: monitors.some(monitor => monitor.fullscreen)
    /** Handle of the monitor with the focused window, else the pointer. */
    property real current: 0
    readonly property string error: commandProcess.failure || statusError
    property string statusError: ""
    property bool refreshPending: false
    /** Shown workspaces the agent sent during a query, whose reply can be older. */
    property string shownSince: ""
    property var queued: []

    function refresh(): void {
        if (query.running) {
            refreshPending = true;
            return;
        }
        shownSince = "";
        query.request(["windows"]);
    }

    /** Takes the shown workspace of each monitor, such as "65537:4,65539:1", without waiting for a query. */
    function show(shown: string): void {
        if (query.running)
            shownSince = shown;
        monitors = Workspaces.withShown(monitors, shown);
    }

    /** Runs `aeosctl windows` with arguments, one request at a time. */
    function run(args: var): void {
        queued = queued.concat([args]);
        if (!action.running)
            next();
    }

    function next(): void {
        if (queued.length === 0)
            return;
        const args = queued[0];
        queued = queued.slice(1);
        action.request(["windows"].concat(args));
    }

    function windows(): var {
        return monitors.reduce((all, monitor) => monitor.workspaces.reduce((list, workspace) => list.concat(workspace.windows), all), []);
    }

    function monitorFor(handle: real): var {
        return monitors.find(entry => entry.handle === handle) ?? null;
    }

    function isHidden(hwnd: real): bool {
        return monitors.some(monitor => monitor.workspaces.some(workspace => workspace.number !== monitor.active && workspace.windows.some(window => window.hwnd === hwnd)));
    }

    /** Whether a window is minimized or on a hidden workspace, so it can't have the focus. */
    function isAway(hwnd: real): bool {
        return isHidden(hwnd) || windows().some(window => window.hwnd === hwnd && window.minimized);
    }

    function read(reply: var): void {
        const connected = reply?.ok === true && reply.active === true;
        // monitorsChanged handlers need the new current monitor.
        current = connected ? reply.current ?? 0 : 0;
        monitors = connected ? Workspaces.withShown(reply.monitors, shownSince) : [];
        const problems = reply?.ok === true ? [reply.suspended, reply.settingsError, reply.stateError, reply.reason] : [reply?.error || "Agent unavailable"];
        statusError = problems.filter(Boolean).join("\n");
    }

    readonly property AgentProcess query: AgentProcess {
        onExited: {
            root.read(reply);
            if (root.refreshPending) {
                root.refreshPending = false;
                root.refresh();
            }
        }
    }

    readonly property AgentProcess action: AgentProcess {
        id: commandProcess
        property string failure: ""
        onExited: {
            failure = reply?.ok ? "" : reply?.error ?? "Workspace command failed.";
            root.refresh();
            root.next();
        }
    }

    Component.onCompleted: refresh()
}
