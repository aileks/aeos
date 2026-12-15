import QtQuick
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui

Segment {
    id: root
    flat: true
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
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            font.bold: true
        }
        CurrentWeather {
            width: Tokens.popupWidth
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
