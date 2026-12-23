pragma Singleton
import QtQuick
import Aeos.Settings
import "weather.js" as Weather

QtObject {
    id: root
    readonly property var settings: Preferences.current?.weather
    readonly property bool imperial: settings?.units === "Imperial" || (settings?.units === "Auto" && Qt.locale().measurementSystem === Locale.ImperialUSSystem)
    readonly property string endpoint: settings?.location ? "https://api.open-meteo.com/v1/forecast?latitude=" + settings.latitude + "&longitude=" + settings.longitude + "&timezone=auto&forecast_days=6&current=temperature_2m,weather_code,is_day,relative_humidity_2m,wind_speed_10m,wind_direction_10m&daily=temperature_2m_max,temperature_2m_min,weather_code" + (imperial ? "&temperature_unit=fahrenheit&wind_speed_unit=mph" : "") : ""
    property var forecast: null
    property date updated
    property string problem: ""
    property int failures: 0
    property var places: []
    property string searchStatus: ""

    component Request: Timer {
        property var pending: null
        signal received(var response)
        interval: 15000
        function cancel(): void {
            stop();
            const previous = pending;
            pending = null;
            if (previous)
                previous.abort();
        }
        function get(url: string): void {
            cancel();
            if (!url)
                return;
            const request = new XMLHttpRequest();
            pending = request;
            request.onreadystatechange = () => {
                if (request !== pending || request.readyState !== XMLHttpRequest.DONE)
                    return;
                stop();
                pending = null;
                let response = null;
                if (request.status === 200) {
                    try {
                        response = JSON.parse(request.responseText);
                    } catch (e) {
                        response = null;
                    }
                }
                received(response);
            };
            request.open("GET", url);
            restart();
            request.send();
        }
        onTriggered: {
            cancel();
            received(null);
        }
    }
    readonly property Request searchRequest: Request {
        onReceived: response => {
            try {
                root.places = Weather.locations(response);
                root.searchStatus = root.places.length ? "" : "No locations found";
            } catch (e) {
                root.searchStatus = "Location search unavailable";
            }
        }
    }
    function search(query: string): void {
        if (!query.trim())
            return;
        places = [];
        searchStatus = "Searching...";
        searchRequest.get("https://geocoding-api.open-meteo.com/v1/search?name=" + encodeURIComponent(query.trim()));
    }
    readonly property Request refreshRequest: Request {
        onReceived: response => {
            try {
                root.forecast = Weather.forecast(response);
                root.updated = new Date();
                root.problem = "";
                root.failures = 0;
            } catch (e) {
                root.problem = "Weather unavailable";
                root.failures++;
            }
        }
    }
    onEndpointChanged: {
        forecast = null;
        problem = "";
        failures = 0;
        refreshRequest.get(endpoint);
    }
    /** Every 30 minutes, or sooner after a failed request, such as one before Wi-Fi connects at sign-in. */
    readonly property Timer refresh: Timer {
        interval: (root.failures ? Math.min(Math.pow(2, root.failures - 1), 30) : 30) * 60000
        running: !!root.endpoint
        repeat: true
        onTriggered: root.refreshRequest.get(root.endpoint)
    }
}
