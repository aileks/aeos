.pragma library

// waku lists newest first. Snapshot the fields before a withdrawn toast is destroyed.
function update(previous, queue, items, managed, listenFrom) {
    const ids = items.map(item => item.id);
    if (previous === null || managed.length === 0)
        return {
            ids,
            queue: []
        };

    const senders = new Set(managed.map(name => name.toLowerCase()));
    const active = items.filter(item => senders.has(item.aumid.toLowerCase()));
    const pending = queue.filter(entry => active.some(item => item.id === entry.id));
    for (let index = active.length - 1; index >= 0; index--) {
        const item = active[index];
        if (!previous.includes(item.id) && item.time >= listenFrom) {
            pending.push({
                id: item.id,
                app: item.appName,
                icon: item.appIcon,
                title: item.summary,
                body: item.body
            });
        }
    }
    return {
        ids,
        queue: pending
    };
}
