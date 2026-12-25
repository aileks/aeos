import QtQuick

/** A button that asks once before it acts. Losing the focus cancels it. */
Segment {
    id: root
    required property string label
    property string confirmation: "Confirm " + label.toLowerCase()
    property bool confirming: false
    signal confirmed
    text: confirming ? confirmation : label
    onActiveFocusChanged: if (!activeFocus)
        confirming = false
    onClicked: {
        if (!confirming) {
            forceActiveFocus();
            confirming = true;
            return;
        }
        confirming = false;
        confirmed();
    }
}
