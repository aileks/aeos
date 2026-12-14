.pragma library

// The pills a monitor's bar shows: workspaces with windows, and the shown one even when empty.
function pills(monitor) {
    if (!monitor)
        return [];
    return monitor.workspaces.filter(workspace => workspace.number === monitor.active || workspace.windows.length > 0).map(workspace => ({
                number: workspace.number,
                active: workspace.number === monitor.active
            }));
}

// The workspace the wheel goes to: the next or previous pill, wrapping at both ends.
function wheelTarget(monitor, delta) {
    const listed = pills(monitor);
    const index = listed.findIndex(pill => pill.active);
    if (listed.length < 2 || index < 0)
        return -1;
    return listed[((index + delta) % listed.length + listed.length) % listed.length].number;
}
