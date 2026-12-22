.pragma library

/** Pills a monitor's bar shows: workspaces with windows, plus the shown one even when empty. */
function pills(monitor) {
    if (!monitor)
        return [];
    return monitor.workspaces.filter(workspace => workspace.number === monitor.active || workspace.windows.length > 0).map(workspace => ({
                number: workspace.number,
                active: workspace.number === monitor.active
            }));
}

/** The monitors with the shown workspaces from "handle:number,...". Keeps the same list if nothing changed. */
function withShown(monitors, shown) {
    const numbers = new Map(shown.split(",").filter(Boolean).map(entry => entry.split(":").map(Number)));
    const isCurrent = monitor => (numbers.get(monitor.handle) ?? monitor.active) === monitor.active;
    return monitors.every(isCurrent) ? monitors : monitors.map(monitor => isCurrent(monitor) ? monitor : Object.assign({}, monitor, {
            active: numbers.get(monitor.handle)
        }));
}

/** Workspace the wheel goes to: next or previous pill, wrapping at both ends. */
function wheelTarget(monitor, delta) {
    const listed = pills(monitor);
    const index = listed.findIndex(pill => pill.active);
    if (listed.length < 2 || index < 0)
        return -1;
    return listed[((index + delta) % listed.length + listed.length) % listed.length].number;
}
