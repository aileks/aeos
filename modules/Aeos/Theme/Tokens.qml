// aeos design tokens: the one place aeos components read colours, type and sizes from.
// Colours pick dustveil roles (dustveil README and docs/design.md). Sizes are waku's own
// ThemeSpec and Panel defaults. theme.qml copies these into waku's Theme for waku's own chrome.
pragma Singleton

import QtQuick

QtObject {
    readonly property color barBackground: Dustveil.waybarBg
    readonly property color text: Dustveil.foreground
    readonly property color textMuted: Dustveil.uiMuted
    readonly property color accent: Dustveil.accent
    readonly property color textOnAccent: Dustveil.accentFgNeutral
    readonly property color focusBackground: Dustveil.selection
    readonly property color hoverBackground: Dustveil.surface
    readonly property color border: Dustveil.border
    readonly property color popupBackground: Dustveil.surface
    readonly property color error: Dustveil.error
    readonly property color warning: Dustveil.warning
    readonly property color success: Dustveil.success

    readonly property string fontFamily: "Iosevka"
    readonly property int fontPixelSize: 13
    readonly property int smallFontPixelSize: 12

    readonly property int barHeight: 40
    readonly property int pillHeight: 24
    // The gap between pills in one widget (waku's Workspaces uses 4).
    readonly property int pillSpacing: 4
    readonly property int radius: 12
    readonly property int padding: 10
    readonly property int spacing: 12
}
