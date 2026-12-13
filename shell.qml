pragma ComponentBehavior: Bound
import QtQuick
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Bar
import Aeos.Settings
import Aeos.Services
import Aeos.Overlays
import "modules/Aeos/Settings/settings.js" as Settings

ShellRoot {
    id: root
    maximizedAutoHideEnabled: true
    readonly property var tiling: Preferences.current?.tiling ?? null
    onTilingChanged: {
        if (!tiling)
            return;
        S.Tiling.layout = tiling.layout;
        S.Tiling.gap = tiling.gap;
        S.Tiling.ratio = tiling.ratio;
        S.Tiling.rules = tiling.rules;
        // waku's docs turn the tiler on from the shell; without this it reports enabled=no.
        S.Tiling.enabled = true;
    }

    // The agent reads the modifier from settings; tell it when the modifier changes.
    // Created here, so the theme reaches the agent from startup.
    readonly property string themeSyncMessage: ThemeSync.message

    readonly property string modifier: Preferences.current?.keys.modifier ?? ""
    onModifierChanged: if (modifier && Preferences.installed)
        reloadKeys.running = true
    S.Process {
        id: reloadKeys
        command: [Preferences.aeosctl, "keys", "reload", "--json"]
    }
    IpcHandler {
        target: "aeos"
        // The agent's keyboard hook starts the terminal here, so it doesn't run elevated.
        function terminal(): void {
            S.Shell.start("wt");
        }
        function toggle(name: string): void {
            Surfaces.toggle(name);
        }
        // The agent's keyboard hook drives Alt+Tab: next, previous, commit, or cancel.
        function switcher(step: string): void {
            switcherWindow.step(step);
        }
        // Super+drag focuses the window first, because waku floats only the focused window.
        function focusWindow(hwnd: string): void {
            const handle = Number(hwnd);
            if (Number.isInteger(handle) && handle > 0)
                S.WindowControl.activate(handle);
        }
        // The agent restores a recorded wallpaper on every desktop through waku. It checks the
        // result itself.
        function restoreWallpaper(path: string): string {
            if (!Settings.localImage(path))
                return "invalid";
            S.Wallpapers.setLockScreen = false;
            return S.Wallpapers.setWallpaperAllDesktops(path) ? "ok" : "failed";
        }
    }
    AppLauncher {
        id: launcher
    }
    PowerMenu {
        id: power
    }
    PowerUserMenu {
        id: powerUser
        onAgentStatusRequested: toasts.showAgentStatus()
    }
    WindowSwitcher {
        id: switcherWindow
    }
    WorkspaceOverview {
        id: overview
    }
    ToastWindow {
        id: toasts
    }
    SettingsWindow {
        id: settings
    }
    LevelOsd {}
    Connections {
        target: Surfaces
        function onToggle(name: string): void {
            if (name === "central") {
                settings.toggle();
                return;
            }
            if (name === settings.name || name === "home" || name === "tasks" || name === "calendar" || name === "timer") {
                settings.openPage(name);
                return;
            }
            if (name === "windows" || name === "weather" || name === "keys") {
                settings.page = name;
                settings.openPage(settings.name);
                return;
            }
            for (const surface of [launcher, power, powerUser, overview]) {
                if (surface.name === name)
                    surface.toggle();
                else
                    surface.hide();
            }
        }
    }

    Panel {
        id: bars
        screens: Preferences.current?.bar.screens ?? []
        enabled: Preferences.current !== null
        edge: Panel.Top
        thickness: Tokens.barHeight
        exclusive: true
        background: Colors.bar
        content: ConfiguredBar {
            id: panelBar
            // Keys open bar popups on the primary bar, or the first one.
            preferred: QsWindow.window?.screen === (bars.model.find(screen => screen.primary) ?? bars.model[0])
            onBellClicked: notifications.toggle()
            Item {
                id: endAnchor
                anchors.right: parent.right
                height: parent.height
            }
            NotificationCenter {
                id: notifications
                anchor.item: panelBar.bellButton ?? endAnchor
            }
            Connections {
                target: Surfaces
                function onToggle(name: string): void {
                    if (name !== "notifications") {
                        notifications.close();
                        return;
                    }
                    if (panelBar.preferred)
                        notifications.toggle();
                    else
                        notifications.close();
                }
            }
        }
    }
}
