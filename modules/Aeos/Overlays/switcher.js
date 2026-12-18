.pragma library

/**
 * Window order for the Alt+Tab switcher. History holds window handles, most recently focused first.
 */

const historyLimit = 64;

function remember(history, hwnd) {
    return [hwnd].concat(history.filter(seen => seen !== hwnd)).slice(0, historyLimit);
}

/** Windows never seen focused keep the model's order, after the ones that were. */
function order(history, windows) {
    const rank = hwnd => {
        const position = history.indexOf(hwnd);
        return position < 0 ? history.length : position;
    };
    const ranked = windows.map((window, position) => [rank(window.hwnd), position, window]);
    ranked.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
    return ranked.map(entry => entry[2]);
}

/** Moves the selection by delta, wrapping at both ends. -1 when nothing can be selected. */
function step(index, count, delta) {
    return count > 0 ? ((index + delta) % count + count) % count : -1;
}

/**
 * The taskbar list may leave out windows on hidden workspaces, so missing agent windows are added
 * after it, without an icon.
 */
function merge(listed, managed) {
    const extra = managed.filter(window => !listed.some(entry => entry.hwnd === window.hwnd)).map(window => ({
                hwnd: window.hwnd,
                title: window.title,
                icon: ""
            }));
    return listed.concat(extra);
}
