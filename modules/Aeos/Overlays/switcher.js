.pragma library

const historyLimit = 64;

function remember(history, hwnd) {
    return [hwnd].concat(history.filter(seen => seen !== hwnd)).slice(0, historyLimit);
}

/** Windows outside the focus history come last in their original order. */
function order(history, windows) {
    const rank = hwnd => {
        const position = history.indexOf(hwnd);
        return position < 0 ? history.length : position;
    };
    const ranked = windows.map((window, position) => [rank(window.hwnd), position, window]);
    ranked.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
    return ranked.map(entry => entry[2]);
}

/** Whether an app from the app list owns this window. One that starts through a separate launcher doesn't match. */
function belongsTo(window, app) {
    if (!window || !app)
        return false;
    if (app.isStoreApp)
        return window.uniqueId.toLowerCase() === "aumid:" + app.aumid.toLowerCase();
    return String(app.command[0]).split(/[\\/]/).pop().toLowerCase() === window.exe.toLowerCase();
}

/** Moves the selection by delta, wrapping at both ends. -1 when nothing can be selected. */
function step(index, count, delta) {
    return count > 0 ? ((index + delta) % count + count) % count : -1;
}

/** The taskbar can omit windows on hidden workspaces. */
function merge(listed, managed) {
    const extra = managed.filter(window => !listed.some(entry => entry.hwnd === window.hwnd)).map(window => ({
                hwnd: window.hwnd,
                title: window.title,
                icon: ""
            }));
    return listed.concat(extra);
}
