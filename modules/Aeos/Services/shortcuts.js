.pragma library

// Launcher entries for Start Menu shortcuts that waku's app list drops only because "uninstall"
// is somewhere in the name, such as BCUninstaller. Names that start with "uninstall" stay hidden,
// and a name in both Start Menu folders counts once, the first path's.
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
