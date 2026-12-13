.pragma library

// Entries of the Win+Tab overview: every window of every workspace in workspace order, and one entry
// with no window for each empty workspace, so the arrow keys can reach it.
function entries(desktops, windows) {
    const listed = [];
    desktops.forEach((desktop, index) => {
        const own = windows.filter(window => desktop.windows.includes(window.hwnd));
        if (own.length === 0)
            listed.push({
                desktop: index,
                window: null
            });
        for (const window of own)
            listed.push({
                desktop: index,
                window
            });
    });
    return listed;
}

// The first entry of the workspace delta away, wrapping at both ends.
function desktopStep(entries, index, delta, count) {
    if (!entries[index] || count < 1)
        return -1;
    const target = ((entries[index].desktop + delta) % count + count) % count;
    return entries.findIndex(entry => entry.desktop === target);
}
