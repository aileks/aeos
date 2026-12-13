import QtQuick
import Aeos.Services
import Aeos.Settings
import Aeos.Ui

Segment {
    readonly property var reading: WeatherFeed.forecast
    visible: !!WeatherFeed.endpoint && !!reading
    text: reading ? reading.temperature + (WeatherFeed.imperial ? "°F" : "°C") : ""
    hint: reading ? WeatherFeed.settings.location + "\n" + reading.summary + "   H " + reading.high + "°  L " + reading.low + "°" : ""
    onClicked: Surfaces.toggle("home")
}
