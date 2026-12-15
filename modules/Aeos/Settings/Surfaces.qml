pragma Singleton
import QtQuick

QtObject {
    signal toggle(string name)
    signal notificationSettingsChanged
    property string notificationWarning: ""
}
