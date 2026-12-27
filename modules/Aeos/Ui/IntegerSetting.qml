import QtQuick
import Aeos.Theme

Row {
    id: root
    required property string label
    required property int value
    required property int minimum
    required property int maximum
    /** The user entered a different number. */
    signal edited(real number)

    Caption {
        width: Tokens.popupWidth * 2 / 3
        height: Tokens.pillHeight
        text: root.label
    }
    EntryField {
        width: Tokens.popupWidth / 3
        text: String(root.value)
        validator: IntValidator {
            bottom: root.minimum
            top: root.maximum
        }
        onEditingFinished: {
            if (!acceptableInput)
                return;
            // The validator accepts the locale's thousands separators.
            const number = Number.fromLocaleString(Qt.locale(), text);
            if (number !== root.value)
                root.edited(number);
        }
    }
}
