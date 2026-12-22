pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Aeos.Services
import Aeos.Theme

Column {
    id: root
    readonly property var reading: WeatherFeed.forecast
    visible: !!reading
    spacing: Tokens.pillSpacing

    component Icon: Caption {
        Layout.preferredWidth: font.pixelSize
        font.family: Tokens.nerdFontFamily
        font.pixelSize: Tokens.iconSize
        color: Colors.accent
        horizontalAlignment: Text.AlignHCenter
    }

    RowLayout {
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
            readonly property string speed: root.reading ? "Wind " + root.reading.wind + (WeatherFeed.imperial ? " mph" : " km/h") : ""
            text: root.reading?.windDirection ? speed + " " + root.reading.windDirection : speed
            Accessible.name: root.reading?.windToward ? speed + ", blowing " + root.reading.windToward : speed
        }
    }
}
