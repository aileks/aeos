/** Sizes follow waku's ThemeSpec and Panel defaults unless noted. */
pragma Singleton

import QtQuick
import waku
import Aeos.Settings

QtObject {
    readonly property string nerdFontFamily: "Iosevka NF"
    readonly property string fontFamily: Preferences.current?.look.font ?? nerdFontFamily
    readonly property int motionDuration: Preferences.current?.look.motion === false ? 0 : 150
    function animateControl(control: Item): bool {
        return motionDuration > 0 && control.QsWindow.window?.name !== "settings";
    }

    readonly property string iconFamily: "Segoe Fluent Icons"
    readonly property int iconSize: 16
    readonly property int overlayWidth: 640
    readonly property int overlayHeight: 420
    readonly property int popupWidth: 360
    readonly property int barTextMaxWidth: popupWidth * 2 / 3
    readonly property int rowHeight: 36
    readonly property int fontPixelSize: Preferences.current?.look.fontSize ?? 13
    readonly property int smallFontPixelSize: fontPixelSize - 1
    /** How much more room the chosen font needs than the default one. A smaller font keeps the default sizes. */
    readonly property real fontScale: Math.max(1, fontPixelSize / 13)
    // Fluent 2 Subtitle 2 is 16 px at the default font size.
    readonly property int titleFontPixelSize: fontPixelSize + 3

    // Maintainer's choice, not waku's default of 40.
    readonly property int barHeight: 30
    readonly property int pillHeight: 24
    // Matches waku's Workspaces widget.
    readonly property int pillSpacing: 4
    // Fluent's OverlayCornerRadius and ControlCornerRadius.
    readonly property bool rounded: !WindowCorners.square
    readonly property int radius: rounded ? 8 : 0
    readonly property int controlRadius: rounded ? 4 : 0
    readonly property int padding: 10
    readonly property int spacing: 12
}
