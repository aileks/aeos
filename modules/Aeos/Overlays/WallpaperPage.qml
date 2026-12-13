pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku.services as S
import Aeos.Services
import Aeos.Theme
import Aeos.Ui
import Aeos.Settings
import "../Settings/settings.js" as Settings

Column {
    id: root
    spacing: Tokens.padding
    readonly property string path: WallpaperChoice.selected.replace(/\\/g, "/")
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
    Caption {
        width: parent.width
        text: "Wallpaper for " + Colors.themeId
        color: Colors.accent
    }
    Caption {
        width: parent.width
        text: root.path || "Choose an image to see others in the same folder."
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
            onClicked: WallpaperChoice.apply()
        }
        Segment {
            text: "Restore original"
            enabled: Preferences.installed
            onClicked: WallpaperChoice.run(["revert", "wallpaper"])
        }
    }
    Caption {
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.textMuted
        text: !Preferences.installed ? "Preview only in development runs." : !WallpaperChoice.supported ? "Windows wallpaper or virtual desktop access is unavailable." : "Apply changes this desktop only. Restore the original here before changing another desktop."
    }
    Caption {
        width: parent.width
        wrapMode: Text.Wrap
        visible: !!text
        text: preview.status === Image.Error ? "Cannot load this image." : WallpaperChoice.message
    }
    ListView {
        id: strip
        width: parent.width
        height: Tokens.popupWidth / 3
        visible: root.path !== "" && count > 0
        orientation: ListView.Horizontal
        spacing: Tokens.padding
        clip: true
        ScrollBar.horizontal: ScrollBar {}
        model: S.Wallpapers.files
        delegate: Image {
            required property var modelData
            width: Tokens.popupWidth / 2
            height: strip.height - Tokens.padding
            sourceSize.width: Tokens.popupWidth
            asynchronous: true
            fillMode: Image.PreserveAspectCrop
            source: root.localUrl(modelData.path)
            TapHandler {
                enabled: !WallpaperChoice.busy
                onTapped: WallpaperChoice.choose(parent.modelData.path)
            }
        }
    }
}
