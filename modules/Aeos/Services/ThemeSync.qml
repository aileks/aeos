pragma Singleton
import QtQuick
import waku.services as S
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

    /** The supervisor draws its recovery pop-up with this, even while the shell isn't running. */
    readonly property string recoveryLook: Preferences.installed && look && WindowCorners.loaded ? JSON.stringify({
        surface: rgb(Colors.surface),
        border: rgb(Colors.border),
        text: rgb(Colors.text),
        textMuted: rgb(Colors.textMuted),
        accent: rgb(Colors.accent),
        font: Tokens.fontFamily,
        fontSize: Tokens.fontPixelSize,
        square: !Tokens.rounded
    }) : ""
    onRecoveryLookChanged: Qt.callLater(saveRecoveryLook)
    readonly property S.FileView recoveryLookFile: S.FileView {
        path: Preferences.installed ? Preferences.folder + "/recovery-look.json" : ""
        blockLoading: true
        atomicWrites: true
        printErrors: false
        onSaveFailed: reason => console.warn("Cannot save the recovery pop-up's look:", reason)
    }
    function saveRecoveryLook(): void {
        if (recoveryLook && recoveryLookFile.text() !== recoveryLook)
            recoveryLookFile.setText(recoveryLook);
    }
    function rgb(value: color): int {
        return parseInt(hex(value), 16);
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
        // Setup can pick a theme and enable wallpaper sync before this runs. Otherwise, startup leaves a
        // wallpaper the user picked since the last sync alone.
        if (!wallpaperSync || !switched && (!starting || look.syncedTheme === look.theme))
            return;
        if (starting && WallpaperChoice.shows(wallpaper))
            remember();
        else
            WallpaperChoice.apply(wallpaper);
    }
    function remember(): void {
        if (look.syncedTheme !== look.theme)
            Preferences.change("look", {
                syncedTheme: look.theme
            });
    }
    readonly property Connections wallpaperChoice: Connections {
        target: WallpaperChoice
        function onApplied(path: string): void {
            if (path === root.wallpaper)
                root.remember();
        }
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
