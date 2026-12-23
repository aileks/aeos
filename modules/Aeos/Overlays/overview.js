.pragma library

/** Empty workspaces need a placeholder so the arrow keys can reach them. */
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

/**
 * Stays on the entry the user moved to, by its window or else its workspace. Without one, picks the
 * focused window or the active workspace.
 */
function selection(entries, moved, focused, active) {
    const ofWindow = hwnd => entries.findIndex(entry => entry.window?.hwnd === hwnd);
    const ofWorkspace = number => entries.findIndex(entry => entry.workspace === number);
    const choices = [ofWindow(focused), ofWorkspace(active)];
    if (moved)
        choices.unshift(moved.window ? ofWindow(moved.window.hwnd) : -1, ofWorkspace(moved.workspace));
    return choices.find(index => index >= 0) ?? -1;
}

/** First entry of the workspace delta away, wrapping at both ends. Workspaces are 1 to count. */
function workspaceStep(entries, index, delta, count) {
    if (!entries[index] || count < 1)
        return -1;
    const target = ((entries[index].workspace - 1 + delta) % count + count) % count + 1;
    return entries.findIndex(entry => entry.workspace === target);
}
