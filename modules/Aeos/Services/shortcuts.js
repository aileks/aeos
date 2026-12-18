.pragma library

/**
 * Launcher entries for Start Menu shortcuts waku's app list drops only because "uninstall" is in
 * the name, such as BCUninstaller. Names starting with "uninstall" stay hidden. A name in both
 * Start Menu folders counts once, with the first path.
 */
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
