import QtQuick
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui

Segment {
    id: root
    readonly property var reading: WeatherFeed.forecast
    visible: !!WeatherFeed.endpoint && !!reading
    text: reading ? reading.temperature + (WeatherFeed.imperial ? "°F" : "°C") : ""
    hint: reading ? WeatherFeed.settings.location + "\n" + reading.summary + "   H " + reading.high + "°  L " + reading.low + "°" : ""
    onClicked: popup.toggle()
    onVisibleChanged: if (!visible)
        popup.close()

    BarPopup {
        id: popup
        anchor.item: root
        Caption {
            width: Tokens.popupWidth
            text: WeatherFeed.settings?.location ?? ""
            wrapMode: Text.Wrap
            font.bold: true
        }
        Row {
            spacing: Tokens.spacing
            Caption {
                id: temperature
                text: root.text
                color: Colors.accent
                font.pixelSize: Tokens.rowHeight
                font.bold: true
                anchors.verticalCenter: parent.verticalCenter
            }
            Column {
                width: Tokens.popupWidth - temperature.width - Tokens.spacing
                anchors.verticalCenter: parent.verticalCenter
                spacing: Tokens.pillSpacing
                Caption {
                    text: root.reading?.summary ?? ""
                }
                Caption {
                    text: root.reading ? "High " + root.reading.high + "°   Low " + root.reading.low + "°" : ""
                    color: Colors.textMuted
                }
            }
        }
        Caption {
            visible: !!text
            text: WeatherFeed.problem
            color: Colors.textMuted
        }
        Segment {
            width: Tokens.popupWidth
            text: "Weather settings"
            glyph: "\ue713"
            onClicked: {
                popup.close();
                Surfaces.toggle("weather");
            }
        }
    }
}
