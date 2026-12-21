pragma Singleton

import QtQuick
import Aeos.Settings
import "themes.js" as Themes

QtObject {
    readonly property var look: Preferences.current?.look ?? null
    readonly property string themeId: look?.theme ?? Themes.defaultTheme
    readonly property var active: Themes.palette(themeId, look?.customThemes ?? {})

    readonly property color bar: active.bar
    readonly property color surface: active.surface
    readonly property color hover: active.hover
    readonly property color selection: active.selection
    readonly property color border: active.border
    readonly property color text: active.text
    readonly property color textMuted: active.textMuted
    readonly property color accent: active.accent
    readonly property color textOnAccent: active.textOnAccent
    readonly property color error: active.error
    readonly property color warning: active.warning
    readonly property color success: active.success
}
