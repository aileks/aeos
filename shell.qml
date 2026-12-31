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
import "modules/Aeos/Overlays/switcher.js" as Switcher

ShellRoot {
    maximizedAutoHideEnabled: true
    // Created here, so the theme reaches the agent from startup.
    readonly property string themeSyncMessage: ThemeSync.message
    // Created here to know whether waku started with a log.
    readonly property bool logChangePending: Logs.isPending
    // waku copies theme.qml before the agent reports the corner setting.
    Binding {
        target: Theme
        property: "popupRadius"
        value: Tokens.radius
    }

    readonly property string agentSettings: Preferences.current ? JSON.stringify([Preferences.current.keys, Preferences.current.tiling, Preferences.current.shellActions, Preferences.current.logs]) : ""
    onAgentSettingsChanged: if (agentSettings && Preferences.installed)
        Qt.callLater(reloadAgent.reload)
    HotkeyStatus {
        id: reloadAgent
    }
    IpcHandler {
        target: "aeos"
        function notificationListener(pid: string): string {
            return toasts.notificationListener(pid);
        }
        function notificationSettingsChanged(): void {
            toasts.agentCalled();
        }
        /**
         * The agent's keyboard hook starts the terminal here, so it doesn't run elevated. Like runBinding,
         * this returns "focused" if the app already has the focus, because it may not open a window.
         */
        function terminal(): string {
            const isFocused = switcherWindow.focusedWindow()?.exe.toLowerCase() === "windowsterminal.exe";
            S.Shell.start("wt");
            return isFocused ? "focused" : "started";
        }
        /** Windows' own shortcuts for these need Explorer's desktop. */
        function open(name: string): string {
            return DesktopTools.open(name) ? "started" : "unknown";
        }
        function toggle(name: string): void {
            Surfaces.toggle(name);
        }
        function switcher(step: string): void {
            switcherWindow.step(step);
        }
        /** The supervisor asks for this before it says the desktop is ready. */
        function bar(): string {
            const areShown = bars.instances.length === bars.model.length && bars.instances.every(window => window.visible);
            return Preferences.current && areShown ? "ready" : "waiting";
        }
        function stopWallpaperSync(): void {
            ThemeSync.stopWallpaperSync();
        }
        /** The agent sends the shown workspaces with both calls. Only the second one means it's done. */
        function workspacesShown(shown: string): void {
            WorkspaceState.show(shown);
        }
        function workspacesChanged(shown: string): void {
            WorkspaceState.show(shown);
            WorkspaceState.refresh();
        }
        /** Launch as the user because the agent runs elevated. */
        function runBinding(id: string): string {
            const action = Preferences.current?.shellActions[id];
            if (!action)
                return "unknown";
            if (action.type !== "app") {
                S.Shell.command(action.target);
                return "started";
            }
            const isFocused = Switcher.belongsTo(switcherWindow.focusedWindow(), S.AppsService.byId(action.target));
            S.AppsService.launch(action.target);
            return isFocused ? "focused" : "started";
        }
        /** Windows can deny focus to the agent while allowing the shell to set it. */
        function focusWindow(hwnd: string): void {
            const handle = Number(hwnd);
            if (Number.isInteger(handle) && handle > 0)
                S.WindowControl.activate(handle);
        }
        /** The agent checks the result after waku sets the wallpaper. */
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
    ShortcutOverview {
        id: shortcuts
        hotkeys: reloadAgent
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
        hotkeys: reloadAgent
    }
    UpdatePrompt {}
    WhatsNew {
        id: whatsNew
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
            if (name === "windows" || name === "weather" || name === "keys" || name === "tiling" || name === "updates") {
                settings.page = name;
                settings.openPage(settings.name);
                return;
            }
            for (const surface of [launcher, power, powerUser, shortcuts, overview, whatsNew]) {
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
            preferred: QsWindow.window?.screen === (bars.model.find(screen => screen.primary) ?? bars.model[0])
            onBellClicked: notifications.toggle()
            // waku 0.13.4 waits 1.5 seconds after a display change before it creates the bars again. Until then, Qt
            // would show the bar of a disconnected display on the primary one.
            Binding {
                readonly property var display: panelBar.QsWindow.window?.screen ?? null
                target: panelBar.QsWindow.window
                property: "visible"
                value: false
                when: display !== null && !Application.screens.some(screen => screen.name === display.name)
            }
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
