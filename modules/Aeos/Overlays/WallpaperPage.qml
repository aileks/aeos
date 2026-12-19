pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku.services as S
import Aeos.Services
import Aeos.Theme
import Aeos.Ui
import Aeos.Settings
import "../Settings/settings.js" as Settings
import "../Theme/themes.js" as Themes

Column {
    id: root
    spacing: Tokens.padding
    readonly property var look: Preferences.current?.look ?? null
    readonly property string path: WallpaperChoice.selected.replace(/\\/g, "/")
    /** Bundled image of every built-in theme, one entry per file. */
    readonly property var bundled: Object.keys(Themes.themes).map(id => Preferences.configHome + "/wallpapers/" + Themes.themes[id].wallpaper).filter((file, i, all) => all.indexOf(file) === i)
    function localUrl(file: string): string {
        if (!Settings.localImage(file))
            return "";
        return "file:///" + file.slice(0, 3).replace(/\\/g, "/") + file.slice(3).split(/[\\/]/).map(part => encodeURIComponent(part)).join("/");
    }
    function refresh(): void {
        if (!path)
            return;
        S.Wallpapers.setLockScreen = false;
        S.Wallpapers.imagePath = path.slice(0, Math.max(3, path.lastIndexOf("/")));
        S.Wallpapers.refresh();
    }
    onPathChanged: refresh()
    Component.onCompleted: refresh()

    component Strip: ListView {
        id: strip
        width: root.width
        height: Tokens.popupWidth / 3
        orientation: ListView.Horizontal
        spacing: Tokens.padding
        clip: true
        ScrollBar.horizontal: ScrollBar {}
        delegate: Image {
            required property var modelData
            readonly property string file: typeof modelData === "string" ? modelData : modelData.path
            // A bundled image missing from a development run takes no room.
            width: status === Image.Error ? 0 : Tokens.popupWidth / 2
            visible: status !== Image.Error
            height: strip.height - Tokens.padding
            sourceSize.width: Tokens.popupWidth
            asynchronous: true
            fillMode: Image.PreserveAspectCrop
            source: root.localUrl(file)
            HoverHandler {
                id: hover
                enabled: !WallpaperChoice.busy
                cursorShape: Qt.PointingHandCursor
            }
            Rectangle {
                anchors.fill: parent
                color: "transparent"
                border.color: parent.file === root.path ? Colors.accent : hover.hovered ? Colors.text : "transparent"
            }
            TapHandler {
                enabled: !WallpaperChoice.busy
                onTapped: WallpaperChoice.choose(parent.file)
            }
        }
    }
    component Toggle: Segment {
        required property string setting
        text: root.look?.[setting] ? "Disable" : "Enable"
        enabled: Preferences.installed && !WallpaperChoice.busy
        onClicked: {
            const changes = {};
            changes[setting] = !root.look[setting];
            Preferences.change("look", changes);
        }
    }

    Caption {
        width: parent.width
        text: "Wallpaper"
        color: Colors.accent
    }
    Row {
        spacing: Tokens.pillSpacing
        Caption {
            width: Tokens.popupWidth
            height: Tokens.pillHeight
            text: "Sync wallpaper with theme"
        }
        Toggle {
            setting: "wallpaperSync"
        }
    }
    Row {
        spacing: Tokens.pillSpacing
        Caption {
            width: Tokens.popupWidth
            height: Tokens.pillHeight
            text: "Sync lock screen with wallpaper"
        }
        Toggle {
            setting: "lockScreenSync"
        }
    }
    Caption {
        width: parent.width
        text: root.path || "Choose a wallpaper or browse a folder."
    }
    Image {
        id: preview
        visible: root.path !== ""
        width: parent.width
        height: Tokens.overlayHeight / 2
        asynchronous: true
        sourceSize.width: Tokens.overlayWidth
        source: root.localUrl(root.path)
        fillMode: Image.PreserveAspectFit
    }
    Flow {
        width: parent.width
        spacing: Tokens.pillSpacing
        enabled: !WallpaperChoice.busy
        Segment {
            text: "Choose image"
            onClicked: WallpaperChoice.browse()
        }
        Segment {
            text: "Apply"
            enabled: Preferences.installed && WallpaperChoice.supported && preview.status === Image.Ready
            onClicked: WallpaperChoice.apply(root.path)
        }
        Segment {
            text: "Restore original"
            enabled: Preferences.installed
            onClicked: {
                ThemeSync.stopWallpaperSync();
                WallpaperChoice.restore();
            }
        }
        Segment {
            visible: WallpaperChoice.lockScreenHelp
            text: "Lock screen settings"
            onClicked: S.Shell.open("ms-settings:lockscreen")
        }
    }
    Caption {
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.textMuted
        text: !Preferences.installed ? "Preview only in development." : !WallpaperChoice.supported ? "Wallpaper settings unavailable" : "Applies to all desktops. Wallpaper sync replaces this image when you change themes."
    }
    Caption {
        width: parent.width
        wrapMode: Text.Wrap
        visible: !!text
        text: preview.status === Image.Error ? "Cannot load this image." : WallpaperChoice.message
    }
    Caption {
        width: parent.width
        text: "Bundled with Aeos"
        color: Colors.textMuted
    }
    Strip {
        model: root.bundled
    }
    Caption {
        width: parent.width
        visible: userStrip.visible
        text: "In the same folder"
        color: Colors.textMuted
    }
    Strip {
        id: userStrip
        visible: root.path !== "" && count > 0 && !root.bundled.includes(root.path)
        model: S.Wallpapers.files
    }
}
