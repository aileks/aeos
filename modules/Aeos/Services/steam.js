.pragma library

/**
 * Launcher entry for a Steam game shortcut (a .url file in the Start Menu's Steam folder), or null
 * when the file doesn't start a Steam game.
 */
function game(fileName, text) {
    const url = (text.match(/^URL=(steam:\/\/rungameid\/\d+)\s*$/m) ?? [])[1];
    if (!url)
        return null;
    const icon = (text.match(/^IconFile=(.+?)\s*$/m) ?? [])[1];
    return {
        name: fileName.replace(/\.url$/i, ""),
        target: url,
        icon: icon ? "file:///" + icon.replace(/\\/g, "/") : ""
    };
}
