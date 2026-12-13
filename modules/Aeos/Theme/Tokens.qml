// aeos type and sizes. Colors live in Colors. The values are waku's own ThemeSpec and Panel
// defaults; theme.qml copies them into waku's Theme for what waku draws itself.
pragma Singleton

import QtQuick

QtObject {
    readonly property string fontFamily: "Iosevka NF"
    readonly property string iconFamily: "Segoe Fluent Icons"
    readonly property int iconSize: 16
    readonly property int overlayWidth: 640
    readonly property int overlayHeight: 420
    readonly property int popupWidth: 360
    readonly property int rowHeight: 36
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
