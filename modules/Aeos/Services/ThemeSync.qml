pragma Singleton
import QtQuick
import waku.services as S
import Aeos.Settings
import Aeos.Theme
import "../Theme/themes.js" as Themes

// Sends the theme to the agent, which gives it to every Theme Sync change that is on. With
// wallpaper sync on, a theme switch also sets the theme's bundled wallpaper.
QtObject {
    id: root
    readonly property var look: Preferences.current?.look ?? null
    readonly property var builtIn: look ? Themes.builtIn(look.theme, look.customThemes) : null
    // The theme's bundled image. Development runs have only Dustveil's.
    readonly property string wallpaper: builtIn ? Preferences.configHome + "/wallpapers/" + builtIn.wallpaper : ""
    // Changes the last theme request skipped because they were changed in Windows.
    property string message: ""
    property var answer: null
    // The theme the last request was for. Empty until the first, so startup isn't a switch.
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

    function hex(value: color): string {
        return value.toString().slice(1, 7);
    }
    function sync(): void {
        if (!look || !Preferences.installed)
            return;
        send();
        const switched = sentTheme !== "" && sentTheme !== look.theme;
        sentTheme = look.theme;
        if (switched && wallpaperSync)
            WallpaperChoice.apply(wallpaper);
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
            root.message = !reply ? "No response from the Aeos agent." : skipped.length ? "Changed in Windows, so left alone: " + skipped.map(entry => entry.change).join(", ") + ". Turn it off and on to follow the theme again." : reply.ok ? "" : reply.error;
            if (root.sendAgain) {
                root.sendAgain = false;
                Qt.callLater(root.send);
            }
        }
    }
}
