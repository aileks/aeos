.pragma library

/** Keep names like BCUninstaller. For duplicates, the first Start Menu path wins. */
function missedApps(paths) {
    const entries = [];
    for (const path of paths) {
        const name = (path.trim().match(/[^\\\/]+(?=\.lnk$)/i) ?? [])[0];
        if (!name || !/uninstall/i.test(name) || /^uninstall/i.test(name))
            continue;
        if (entries.some(entry => entry.name.toLowerCase() === name.toLowerCase()))
            continue;
        entries.push({
            name: name,
            target: path.trim(),
            glyph: ""
        });
    }
    return entries.sort((a, b) => a.name.localeCompare(b.name));
}
