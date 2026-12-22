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

    component ForecastDay: Item {
        id: cell
        required property var modelData
        implicitHeight: details.implicitHeight
        readonly property date date: new Date(modelData.date + "T12:00:00")
        Column {
            id: details
            width: cell.width
            spacing: Tokens.pillSpacing
            Caption {
                anchors.horizontalCenter: parent.horizontalCenter
                text: Qt.locale().dayName(cell.date.getDay(), Locale.ShortFormat)
                font.pixelSize: Tokens.smallFontPixelSize
                color: Colors.textMuted
            }
            Caption {
                anchors.horizontalCenter: parent.horizontalCenter
                text: cell.modelData.glyph
                font.family: Tokens.nerdFontFamily
                font.pixelSize: Tokens.pillHeight
                color: Colors.accent
                Accessible.name: cell.modelData.summary
            }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: Tokens.pillSpacing
                Caption {
                    text: cell.modelData.high + "°"
                    font.bold: true
                }
                Caption {
                    text: cell.modelData.low + "°"
                    color: Colors.textMuted
                }
            }
        }
        HoverHint {
            text: Preferences.displayDay(cell.modelData.date) + "\n" + cell.modelData.summary + "   High " + cell.modelData.high + "°   Low " + cell.modelData.low + "°"
        }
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
    CurrentWeather {
        width: root.width
    }
    Rectangle {
        visible: !!root.reading
        width: root.width
        height: forecast.implicitHeight + 2 * Tokens.padding
        radius: Tokens.radius
        color: Colors.surface
        Row {
            id: forecast
            anchors.centerIn: parent
            width: parent.width
            Repeater {
                id: days
                model: root.reading?.days ?? []
                delegate: ForecastDay {
                    width: forecast.width / days.count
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
