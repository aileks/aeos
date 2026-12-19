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
    // Created here, so the theme reaches the agent from startup.
    readonly property string themeSyncMessage: ThemeSync.message
    // waku copies theme.qml into Theme once at load, before the agent reports Square window
    // corners, so bar pop-ups take their corners from here.
    Binding {
        target: Theme
        property: "popupRadius"
        value: Tokens.radius
    }

    /** The agent reads shortcuts and tiling from settings. Tells it when they change. */
    readonly property string agentSettings: Preferences.current ? JSON.stringify([Preferences.current.keys, Preferences.current.tiling, Preferences.current.shellActions]) : ""
    onAgentSettingsChanged: if (agentSettings && Preferences.installed)
        Qt.callLater(reloadAgent.reload)
    S.Process {
        id: reloadAgent
        property bool again: false
        function reload(): void {
            if (running)
                again = true;
            else
                running = true;
        }
        command: [Preferences.aeosctl, "reload", "--json"]
        onExited: {
            if (again) {
                again = false;
                running = true;
            }
        }
    }
    IpcHandler {
        target: "aeos"
        function notificationListener(pid: string): string {
            return toasts.notificationListener(pid);
        }
        /** The agent's keyboard hook starts the terminal here, so it doesn't run elevated. */
        function terminal(): void {
            S.Shell.start("wt");
        }
        function toggle(name: string): void {
            Surfaces.toggle(name);
        }
        /** The agent's keyboard hook drives Alt+Tab: next, previous, commit, or cancel. */
        function switcher(step: string): void {
            switcherWindow.step(step);
        }
        function stopWallpaperSync(): void {
            ThemeSync.stopWallpaperSync();
        }
        /** The agent calls this after workspaces change. */
        function workspacesChanged(): void {
            WorkspaceState.refresh();
        }
        /**
         * Custom shortcut for an app or command. The agent runs elevated, so it asks the shell to
         * start them as the user.
         */
        function runBinding(id: string): void {
            const action = Preferences.current?.shellActions[id];
            if (!action)
                return;
            if (action.type === "app")
                S.AppsService.launch(action.target);
            else
                S.Shell.command(action.target);
        }
        /**
         * Super+drag and the window manager focus windows through the shell when Windows refuses
         * the agent.
         */
        function focusWindow(hwnd: string): void {
            const handle = Number(hwnd);
            if (Number.isInteger(handle) && handle > 0)
                S.WindowControl.activate(handle);
        }
        /**
         * The agent restores a recorded wallpaper on every desktop through waku. It checks the
         * result itself.
         */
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
            if (name === "windows" || name === "weather" || name === "keys" || name === "tiling") {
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
