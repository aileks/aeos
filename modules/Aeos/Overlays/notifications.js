.pragma library

/** waku lists newest first. Snapshots the fields before a withdrawn toast is destroyed. */
function update(previous, queue, items, managed) {
    const ids = items.map(item => item.id);
    if (previous === null || managed.length === 0)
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

    const senders = new Set(managed.map(name => name.toLowerCase()));
    const active = items.filter(item => senders.has(item.aumid.toLowerCase()));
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
