pragma Singleton
import QtQuick
import waku.services as S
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
    // Managed windows, most recently focused first.
    property var recent: []
    /** Handle of the monitor with the focused window, else the pointer. */
    property real current: 0
    property bool connected: false
    /** Why workspaces aren't running or switching is off. */
    readonly property string error: commandProcess.failure || statusError
    property string statusError: ""
    property string notice: ""
    property bool refreshPending: false
    property var queued: []
    property var reply: null

    function refresh(): void {
        if (query.running) {
            refreshPending = true;
            return;
        }
        reply = null;
        query.running = true;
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
        action.command = [Preferences.aeosctl, "windows"].concat(queued[0], ["--json"]);
        queued = queued.slice(1);
        action.running = true;
    }

    /** Every managed window, with hwnd and title. */
    function windows(): var {
        return monitors.reduce((all, monitor) => monitor.workspaces.reduce((list, workspace) => list.concat(workspace.windows), all), []);
    }

    function monitorFor(handle: real): var {
        return monitors.find(entry => entry.handle === handle) ?? null;
    }

    /** Monitor and workspace that hold a window, or null. */
    function locate(hwnd: real): var {
        for (const monitor of monitors) {
            for (const workspace of monitor.workspaces) {
                if (workspace.windows.some(window => window.hwnd === hwnd))
                    return {
                        monitor: monitor,
                        number: workspace.number,
                        shown: workspace.number === monitor.active
                    };
            }
        }
        return null;
    }

    function read(reply: var): void {
        connected = reply?.ok === true && reply.active === true;
        // Before monitors, so handlers of monitorsChanged read the matching current monitor.
        current = connected ? reply.current ?? 0 : 0;
        monitors = connected ? reply.monitors : [];
        recent = connected ? reply.recent : [];
        statusError = reply?.ok === true ? reply.suspended ?? reply.settingsError ?? reply.reason ?? "" : "";
        notice = reply?.layoutNotice ?? "";
    }

    readonly property S.Process query: S.Process {
        command: [Preferences.aeosctl, "windows", "--json"]
        stdout: S.SplitParser {
            onRead: line => {
                try {
                    root.reply = JSON.parse(line);
                } catch (e) {
                    root.reply = null;
                }
            }
        }
        onExited: {
            root.read(root.reply);
            if (root.refreshPending) {
                root.refreshPending = false;
                root.refresh();
            }
        }
    }

    readonly property S.Process action: S.Process {
        id: commandProcess
        property var answer: null
        property string failure: ""
        stdout: S.SplitParser {
            onRead: line => {
                try {
                    commandProcess.answer = JSON.parse(line);
                } catch (e) {
                    commandProcess.answer = null;
                }
            }
        }
        onExited: {
            failure = answer?.ok ? "" : answer?.error ?? "Workspace command failed.";
            answer = null;
            root.refresh();
            root.next();
        }
    }

    Component.onCompleted: refresh()
}
