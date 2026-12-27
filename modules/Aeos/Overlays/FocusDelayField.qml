import QtQuick
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui
import "windowsTools.js" as WindowsTools

EntryField {
    required property WindowsStatus agent
    required property var change
    width: Tokens.popupWidth / 3
    anchors.verticalCenter: parent.verticalCenter
    text: String(change.value ?? 0)
    enabled: Preferences.installed && !agent.running
    validator: IntValidator {
        bottom: 0
        top: WindowsTools.focusDelayMaxMs
    }
    onEditingFinished: {
        if (!acceptableInput)
            return;
        // The validator accepts the locale's thousands separators.
        const number = Number.fromLocaleString(Qt.locale(), text);
        if (number !== change.value)
            agent.run(["focus-delay", String(number)]);
    }
}
