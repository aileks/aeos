.pragma library

// Entries of the Win+Tab overview for one monitor: every window of every workspace in workspace
// order, and one entry with no window for each empty workspace, so the arrow keys can reach it.
// Windows take their icon from the taskbar list when it has them.
function entries(workspaces, listed) {
    const result = [];
    for (const workspace of workspaces) {
        if (workspace.windows.length === 0)
            result.push({
                workspace: workspace.number,
                window: null
            });
        for (const window of workspace.windows)
            result.push({
                workspace: workspace.number,
                window: listed.find(entry => entry.hwnd === window.hwnd) ?? {
                    hwnd: window.hwnd,
                    title: window.title,
                    icon: ""
                }
            });
    }
    return result;
}

// The first entry of the workspace delta away, wrapping at both ends. Workspaces are 1 to count.
function workspaceStep(entries, index, delta, count) {
    if (!entries[index] || count < 1)
        return -1;
    const target = ((entries[index].workspace - 1 + delta) % count + count) % count + 1;
    return entries.findIndex(entry => entry.workspace === target);
}
