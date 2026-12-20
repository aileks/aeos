pragma Singleton
import QtQuick
import Aeos.Settings

/**
 * Workspaces as the agent reports them. After each change, the agent calls workspacesChanged
 * through the installed shell's control pipe, and this asks for the new state.
 */
QtObject {
    id: root
    /**
     * One entry per monitor: handle, device, active (1 to 9), layout, and nine workspaces, each
     * with number, layout, and windows (hwnd, title, floating, minimized).
     */
    property var monitors: []
    /** Handle of the monitor with the focused window, else the pointer. */
    property real current: 0
    /** Why workspaces aren't running or switching is off. */
    readonly property string error: commandProcess.failure || statusError
    property string statusError: ""
    property bool refreshPending: false
    property var queued: []

    function refresh(): void {
        if (query.running) {
            refreshPending = true;
            return;
        }
        query.request(["windows"]);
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

    /** Every managed window, with hwnd and title. */
    function windows(): var {
        return monitors.reduce((all, monitor) => monitor.workspaces.reduce((list, workspace) => list.concat(workspace.windows), all), []);
    }

    function monitorFor(handle: real): var {
        return monitors.find(entry => entry.handle === handle) ?? null;
    }

    function isHidden(hwnd: real): bool {
        return monitors.some(monitor => monitor.workspaces.some(workspace => workspace.number !== monitor.active && workspace.windows.some(window => window.hwnd === hwnd)));
    }

    function read(reply: var): void {
        const connected = reply?.ok === true && reply.active === true;
        // Before monitors, so handlers of monitorsChanged read the matching current monitor.
        current = connected ? reply.current ?? 0 : 0;
        monitors = connected ? reply.monitors : [];
        statusError = reply?.ok === true ? reply.suspended ?? reply.settingsError ?? reply.reason ?? "" : "";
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
