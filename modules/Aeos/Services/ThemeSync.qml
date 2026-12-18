pragma Singleton
import QtQuick
import waku.services as S
import Aeos.Settings
import Aeos.Theme
import "../Theme/themes.js" as Themes

/**
 * Sends the theme to the agent, which gives it to every Theme Sync change that's on. With wallpaper
 * sync on, a theme switch also sets the theme's bundled wallpaper.
 */
QtObject {
    id: root
    readonly property var look: Preferences.current?.look ?? null
    readonly property var builtIn: look ? Themes.builtIn(look.theme, look.customThemes) : null
    /** Theme's bundled image. Development runs have only Dustveil's. */
    readonly property string wallpaper: builtIn ? Preferences.configHome + "/wallpapers/" + builtIn.wallpaper : ""
    /** Changes the last theme request skipped because they were changed in Windows. */
    property string message: ""
    property var answer: null
    /** Theme of the last request. Empty until the first, so startup isn't a switch. */
    property string sentTheme: ""
    property bool sendAgain: false
    readonly property string colors: look ? [builtIn.light, hex(Colors.accent), hex(Colors.border), hex(Colors.bar), hex(Colors.text)].join() : ""
    onColorsChanged: Qt.callLater(sync)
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

    /**
     * Revert all restores the wallpaper and lock screen. Sync stops too, or the next start would
     * set the theme's wallpaper again.
     */
    function stopWallpaperSync(): void {
        if (wallpaperSync || lockScreenSync)
            Preferences.change("look", {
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
        // The installer can turn sync on before the shell's first run, so startup sets the theme's
        // wallpaper if Windows shows another.
        if (wallpaperSync && (switched || starting && !showsWallpaper()))
            WallpaperChoice.apply(wallpaper);
    }
    function showsWallpaper(): bool {
        S.Wallpapers.refresh();
        const path = value => value.replace(/\\/g, "/").toLowerCase();
        return path(S.Wallpapers.current) === path(wallpaper);
    }
    function send(): void {
        if (agent.running) {
            sendAgain = true;
            return;
        }
        agent.command = [Preferences.aeosctl, "theme", "--accent", hex(Colors.accent), "--border", hex(Colors.border), "--bar", hex(Colors.bar), "--text", hex(Colors.text), "--json"].concat(builtIn.light ? ["--light"] : []);
        agent.running = true;
    }

    readonly property S.Process agent: S.Process {
        stdout: S.SplitParser {
            onRead: line => {
                try {
                    root.answer = JSON.parse(line);
                } catch (e) {
                    root.answer = null;
                }
            }
        }
        onExited: {
            const reply = root.answer;
            root.answer = null;
            const skipped = reply?.skipped ?? [];
            root.message = !reply ? "Agent unavailable" : skipped.length ? "Changed in Windows: " + skipped.map(entry => entry.change).join(", ") + ". Toggle each setting to resume sync." : reply.ok ? "" : reply.error;
            if (root.sendAgain) {
                root.sendAgain = false;
                Qt.callLater(root.send);
            }
        }
    }
}
