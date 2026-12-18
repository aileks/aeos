/**
 * Active theme's colors, by role. Aeos components read colors here, type and sizes from Tokens.
 * Built-in themes are in themes.js.
 */
pragma Singleton

import QtQuick
import Aeos.Settings
import "themes.js" as Themes

QtObject {
    readonly property var look: Preferences.current?.look ?? null
    readonly property string themeId: look?.theme ?? Themes.defaultTheme
    readonly property var active: Themes.palette(themeId, look?.customThemes ?? {})

    /** Bar background. */
    readonly property color bar: active.bar
    /** Popups and panels. */
    readonly property color surface: active.surface
    /** Hovered item, on the bar or a surface. */
    readonly property color hover: active.hover
    /** Focused or selected item. */
    readonly property color selection: active.selection
    /** Separators and outlines. */
    readonly property color border: active.border
    readonly property color text: active.text
    /** Readable secondary text. */
    readonly property color textMuted: active.textMuted
    readonly property color accent: active.accent
    /** Text on an accent fill. */
    readonly property color textOnAccent: active.textOnAccent
    readonly property color error: active.error
    readonly property color warning: active.warning
    readonly property color success: active.success
}
