import QtQuick
import Aeos.Theme
import Aeos.Ui

Row {
    id: root
    required property var modelData
    required property string label
    required property bool canForget
    property alias actionEnabled: action.enabled
    property bool needsPairing: false
    signal actionClicked
    signal forgetClicked

    width: ListView.view.width
    height: Tokens.rowHeight
    Caption {
        width: parent.width - action.width - forget.width
        height: Tokens.pillHeight
        text: root.label
        color: root.modelData.connected ? Colors.accent : Colors.text
    }
    Segment {
        id: action
        text: root.needsPairing ? "Pair" : root.modelData.connected ? "Disconnect" : "Connect"
        onClicked: root.actionClicked()
    }
    Segment {
        id: forget
        text: "Forget"
        visible: root.canForget
        onClicked: root.forgetClicked()
    }
}
