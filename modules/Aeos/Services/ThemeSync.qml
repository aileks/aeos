pragma Singleton
import QtQuick
import Aeos.Settings
import Aeos.Theme
import "../Theme/themes.js" as Themes

QtObject {
    id: root
    readonly property var look: Preferences.current?.look ?? null
    readonly property var builtIn: look ? Themes.builtIn(look.theme, look.customThemes) : null
    readonly property string wallpaper: builtIn ? Preferences.configHome + "/wallpapers/" + builtIn.wallpaper : ""
    /** Changes the last theme request skipped because they were changed in Windows. */
    property string message: ""
    /** Theme of the last request. Empty until the first, so startup isn't a switch. */
    property string sentTheme: ""
    property bool sendAgain: false
    readonly property string colors: look ? [builtIn.light, hex(Colors.accent), hex(Colors.border), hex(Colors.bar), hex(Colors.text)].join() : ""
    onColorsChanged: Qt.callLater(sync)
    // Custom themes can share colors but not a wallpaper.
    readonly property string theme: look?.theme ?? ""
    onThemeChanged: Qt.callLater(sync)
    readonly property bool wallpaperSync: look?.wallpaperSync ?? false
    onWallpaperSyncChanged: if (wallpaperSync && sentTheme)
        WallpaperChoice.apply(wallpaper)
    readonly property bool lockScreenSync: look?.lockScreenSync ?? false
    onLockScreenSyncChanged: {
        if (!sentTheme)
            return;
        if (lockScreenSync && wallpaperSync)
            WallpaperChoice.apply(wallpaper);
        else if (!lockScreenSync)
            WallpaperChoice.restoreLockScreen();
    }

    /** Prevents startup from replacing a restored wallpaper. Returns false if sync couldn't be turned off. */
    function stopWallpaperSync(): bool {
        return !wallpaperSync && !lockScreenSync || Preferences.change("look", {
            wallpaperSync: false,
            lockScreenSync: false
        });
    }
    function hex(value: color): string {
        return value.toString().slice(1, 7);
    }
    function sync(): void {
        if (!look || !Preferences.installed)
            return;
        send();
        const starting = sentTheme === "";
        const switched = !starting && sentTheme !== look.theme;
        sentTheme = look.theme;
        // Setup can enable wallpaper sync before the first run.
        if (wallpaperSync && (switched || starting && !WallpaperChoice.shows(wallpaper)))
            WallpaperChoice.apply(wallpaper);
    }
    function send(): void {
        if (agent.running) {
            sendAgain = true;
            return;
        }
        agent.request(["theme", "--accent", hex(Colors.accent), "--border", hex(Colors.border), "--bar", hex(Colors.bar), "--text", hex(Colors.text)].concat(builtIn.light ? ["--light"] : []));
    }

    readonly property AgentProcess agent: AgentProcess {
        onExited: {
            const skipped = reply?.skipped ?? [];
            root.message = !reply ? "Agent unavailable" : skipped.length ? "Changed in Windows: " + skipped.map(entry => entry.change).join(", ") + ". Toggle each setting to resume sync." : reply.ok ? "" : reply.error;
            if (root.sendAgain) {
                root.sendAgain = false;
                Qt.callLater(root.send);
            }
        }
    }
}
