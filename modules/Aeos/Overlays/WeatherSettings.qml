pragma ComponentBehavior: Bound
import QtQuick
import Aeos.Ui
import Aeos.Services
import Aeos.Settings
import Aeos.Theme

Column {
    id: root
    spacing: Tokens.padding
    Caption {
        width: parent.width
        wrapMode: Text.Wrap
        text: WeatherFeed.settings.location || "No location selected"
    }
    Row {
        spacing: Tokens.pillSpacing
        EntryField {
            id: query
            width: Tokens.popupWidth * 2 / 3
            placeholderText: "City or postal code"
            onAccepted: WeatherFeed.search(text)
        }
        Segment {
            text: "Search"
            enabled: !!query.text.trim()
            onClicked: WeatherFeed.search(query.text)
        }
    }
    Caption {
        text: WeatherFeed.searchStatus
        visible: !!text
    }
    Repeater {
        model: WeatherFeed.places
        delegate: Segment {
            required property var modelData
            width: root.width
            flat: true
            alignment: Qt.AlignLeft
            text: modelData.location
            onClicked: {
                if (!Preferences.change("weather", modelData))
                    return;
                WeatherFeed.places = [];
                query.clear();
            }
        }
    }
    SaveNotice {
        settings: ["weather.location", "weather.latitude", "weather.longitude"]
    }
    Row {
        spacing: Tokens.pillSpacing
        Repeater {
            model: ["Auto", "Metric", "Imperial"]
            delegate: Segment {
                required property string modelData
                text: modelData
                selected: WeatherFeed.settings.units === text
                onClicked: Preferences.change("weather", {
                    units: modelData
                })
            }
        }
    }
    SaveNotice {
        settings: ["weather.units"]
    }
    Segment {
        text: "Clear location"
        visible: !!WeatherFeed.settings.location
        onClicked: Preferences.change("weather", {
            location: "",
            latitude: 0,
            longitude: 0
        })
    }
}
