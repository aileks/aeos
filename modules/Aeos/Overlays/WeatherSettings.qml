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
        width: parent.width
        wrapMode: Text.Wrap
        color: Colors.textMuted
        text: "Search sends your query to Open-Meteo. Choosing a location enables forecasts every 30 minutes."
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
            alignment: Qt.AlignLeft
            text: modelData.location
            onClicked: {
                Preferences.change("weather", modelData);
                WeatherFeed.places = [];
                query.clear();
            }
        }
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
