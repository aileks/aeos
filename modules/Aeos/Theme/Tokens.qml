// aeos type and sizes. Colors live in Colors. The values are waku's own ThemeSpec and Panel
// defaults; theme.qml copies them into waku's Theme for what waku draws itself.
pragma Singleton

import QtQuick

QtObject {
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
