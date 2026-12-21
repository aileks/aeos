/**
 * Aeos type and sizes. Colors live in Colors. Values are waku's own ThemeSpec and Panel defaults
 * unless noted. theme.qml copies them into waku's Theme for what waku draws itself.
 */
pragma Singleton

import QtQuick
import waku
import Aeos.Settings

QtObject {
    readonly property string nerdFontFamily: "Iosevka NF"
    readonly property string fontFamily: Preferences.current?.look.font ?? nerdFontFamily
    /** Fades and slides: about 150 ms with motion on, none with it off. */
    readonly property int motionDuration: Preferences.current?.look.motion === false ? 0 : 150
    function animateControl(control: Item): bool {
        return motionDuration > 0 && control.QsWindow.window?.name !== "settings";
    }

    readonly property string iconFamily: "Segoe Fluent Icons"
    readonly property int iconSize: 16
    readonly property int overlayWidth: 640
    readonly property int overlayHeight: 420
    readonly property int popupWidth: 360
    /** Widest the bar's media and window title widgets get: two thirds of the popup width. */
    readonly property int barTextMaxWidth: popupWidth * 2 / 3
    readonly property int rowHeight: 36
    /** Chosen in Settings > Look. Small and title text follow it, keeping their gaps at the default of 13. */
    readonly property int fontPixelSize: Preferences.current?.look.fontSize ?? 13
    readonly property int smallFontPixelSize: fontPixelSize - 1
    // Fluent 2's Subtitle 2 size (16) at the default, for section, card, and Central Command tab titles.
    readonly property int titleFontPixelSize: fontPixelSize + 3

    // Maintainer's choice, not waku's default of 40.
    readonly property int barHeight: 30
    readonly property int pillHeight: 24
    // Gap between pills in one widget (waku's Workspaces uses 4).
    readonly property int pillSpacing: 4
    /**
     * Windows 11 corner radii: 8 px for windows, flyouts, and cards, 4 px for buttons, fields, and
     * list items (Fluent's OverlayCornerRadius and ControlCornerRadius). Square while the Square
     * window corners change is on.
     */
    readonly property bool rounded: !WindowCorners.square
    readonly property int radius: rounded ? 8 : 0
    readonly property int controlRadius: rounded ? 4 : 0
    readonly property int padding: 10
    readonly property int spacing: 12
}
