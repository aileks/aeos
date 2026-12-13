pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import waku
import waku.services as S
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui

Column {
    id: root
    signal locationClicked
    readonly property var reading: WeatherFeed.forecast
    spacing: Tokens.pillSpacing

    component Icon: Caption {
        Layout.preferredWidth: font.pixelSize
        font.family: Tokens.nerdFontFamily
        font.pixelSize: Tokens.iconSize
        color: Colors.accent
        horizontalAlignment: Text.AlignHCenter
    }

    Segment {
        width: root.width
        glyph: "\ue707"
        text: WeatherFeed.settings?.location || "Choose a location"
        hint: WeatherFeed.settings?.location ? WeatherFeed.settings.location + "\nWeather settings" : "Choose a location"
        onClicked: root.locationClicked()
    }
    Caption {
        text: WeatherFeed.problem || (WeatherFeed.endpoint && !root.reading ? "Loading..." : "")
        visible: !!text
        anchors.horizontalCenter: parent.horizontalCenter
        color: Colors.textMuted
    }
    RowLayout {
        visible: !!root.reading
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: Tokens.spacing
        Icon {
            text: root.reading?.glyph ?? ""
            font.pixelSize: 2 * Tokens.pillHeight
        }
        Caption {
            text: root.reading ? root.reading.temperature + (WeatherFeed.imperial ? "°F" : "°C") : ""
            font.pixelSize: Tokens.rowHeight
            font.bold: true
        }
        Column {
            spacing: Tokens.pillSpacing
            Caption {
                text: root.reading?.summary ?? ""
                font.bold: true
            }
            Caption {
                text: root.reading ? "↑" + root.reading.high + "°  ↓" + root.reading.low + "°" : ""
                color: Colors.textMuted
                Accessible.name: root.reading ? "High " + root.reading.high + "°, low " + root.reading.low + "°" : ""
            }
        }
    }
    RowLayout {
        visible: !!root.reading
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: Tokens.padding
        Icon {
            text: "\ue373"
        }
        Caption {
            text: root.reading ? "Humidity " + root.reading.humidity + "%" : ""
            Layout.rightMargin: Tokens.spacing
        }
        Icon {
            text: "\ue34b"
        }
        Caption {
            text: root.reading ? "Wind " + root.reading.wind + (WeatherFeed.imperial ? " mph" : " km/h") : ""
        }
    }
    Rectangle {
        visible: !!root.reading
        width: root.width
        height: hours.implicitHeight + 2 * Tokens.padding
        radius: Tokens.radius
        color: Colors.surface
        Grid {
            id: hours
            anchors.centerIn: parent
            width: parent.width
            rowSpacing: Tokens.spacing
            columns: width >= 6 * (timeMetrics.advanceWidth + Tokens.padding) ? 6 : 3
            TextMetrics {
                id: timeMetrics
                font.family: Tokens.fontFamily
                font.pixelSize: Tokens.smallFontPixelSize
                text: Preferences.displayWallTime("22:00")
            }
            Repeater {
                model: root.reading?.hours ?? []
                delegate: Column {
                    id: hour
                    required property var modelData
                    width: hours.width / hours.columns
                    spacing: Tokens.pillSpacing
                    Caption {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: Preferences.displayWallTime(hour.modelData.time)
                        font.pixelSize: Tokens.smallFontPixelSize
                        color: Colors.textMuted
                    }
                    Icon {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: hour.modelData.glyph
                        font.pixelSize: Tokens.pillHeight
                        Accessible.name: hour.modelData.summary
                    }
                    Caption {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: hour.modelData.temperature + "°"
                        font.bold: true
                    }
                    Tooltip {
                        text: hour.modelData.summary
                    }
                }
            }
        }
    }
    RowLayout {
        visible: !!WeatherFeed.endpoint
        width: root.width
        spacing: Tokens.pillSpacing
        Segment {
            glyph: "\ue8a7"
            text: "Open-Meteo"
            onClicked: S.Shell.open("https://open-meteo.com/")
        }
        Caption {
            Layout.fillWidth: true
            Layout.minimumWidth: 0
            Layout.rightMargin: Tokens.padding
            horizontalAlignment: Text.AlignRight
            font.pixelSize: Tokens.smallFontPixelSize
            color: Colors.textMuted
            text: root.reading ? Preferences.displayDate(WeatherFeed.updated, Locale.ShortFormat) + "  " + Preferences.displayTime(WeatherFeed.updated) : ""
        }
    }
}
