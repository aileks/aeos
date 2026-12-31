.pragma library

/**
 * waku lists newest first. Snapshots the fields before a withdrawn toast is destroyed.
 * With a list of muted apps, every other app counts as managed, including new ones.
 */
function update(previous, queue, items, managed, muted = null) {
    const ids = items.map(item => item.id);
    if (previous === null || (managed.length === 0 && !muted))
        return {
            ids,
            queue: []
        };
    const known = new Set(previous);
    if (queue.length === 0 && ids.every(id => known.has(id)))
        return {
            ids,
            queue
        };

    const senders = new Set((muted ?? managed).map(name => name.toLowerCase()));
    const active = items.filter(item => senders.has(item.aumid.toLowerCase()) === !muted);
    const activeIds = new Set(active.map(item => item.id));
    const pending = queue.filter(entry => activeIds.has(entry.id));
    const positions = new Map(pending.map((entry, position) => [entry.id, position]));
    for (let index = active.length - 1; index >= 0; index--) {
        const item = active[index];
        // An app can set the displayed time to any date, even before shell startup.
        const position = positions.get(item.id);
        if (position === undefined && known.has(item.id))
            continue;
        const snapshot = {
            id: item.id,
            app: item.appName,
            icon: item.appIcon,
            title: item.summary,
            body: item.body
        };
        if (position === undefined)
            pending.push(snapshot);
        else if (Object.keys(snapshot).some(key => snapshot[key] !== pending[position][key]))
            pending[position] = snapshot;
    }
    return {
        ids,
        queue: pending
    };
}
