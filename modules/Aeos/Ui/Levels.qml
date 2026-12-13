pragma Singleton
import QtQuick

// While a popup shows a level's slider, and for a moment after it closes, the OSD for that level
// stays hidden. A monitor can report a brightness change seconds after it was set.
QtObject {
    property real dashboardQuietUntil: 0
    property real volumeQuietUntil: 0
    property real brightnessQuietUntil: 0

    function quietUntil(open: bool): real {
        return open ? Infinity : Date.now() + 2000;
    }
}
