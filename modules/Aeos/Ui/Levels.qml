pragma Singleton
import QtQuick

/**
 * While a popup shows a level's slider, and briefly after it closes, that level's OSD stays hidden.
 * A monitor can report a brightness change seconds after it was set.
 */
QtObject {
    property real dashboardQuietUntil: 0
    property real volumeQuietUntil: 0
    property real brightnessQuietUntil: 0

    function quietUntil(open: bool): real {
        return open ? Infinity : Date.now() + 2000;
    }
}
