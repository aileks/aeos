pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Ui

ShellOverlay {
    id: root
    name: "launcher"
    function launch(index: int): void {
        const entry = results.model[index];
        if (entry && S.AppsService.launch(entry.id))
            hide();
    }
    onShown: {
        query.clear();
        results.currentIndex = 0;
        query.forceActiveFocus();
    }
    Item {
        anchors.fill: parent
        anchors.margins: Tokens.spacing
        Rectangle {
            id: field
            width: parent.width
            height: Tokens.barHeight
            color: Colors.selection
            radius: Tokens.radius
            TextInput {
                id: query
                anchors.fill: parent
                anchors.margins: Tokens.padding
                color: Colors.text
                selectionColor: Colors.accent
                selectedTextColor: Colors.textOnAccent
                font.family: Tokens.fontFamily
                font.pixelSize: Tokens.fontPixelSize
                verticalAlignment: TextInput.AlignVCenter
                clip: true
                focus: true
                onTextChanged: results.currentIndex = 0
                onAccepted: root.launch(results.currentIndex)
                Keys.onDownPressed: results.incrementCurrentIndex()
                Keys.onUpPressed: results.decrementCurrentIndex()
                Caption {
                    anchors.fill: parent
                    color: Colors.textMuted
                    visible: !query.text
                    text: "Search apps"
                }
            }
        }
        ListView {
            id: results
            anchors.top: field.bottom
            anchors.topMargin: Tokens.spacing
            anchors.bottom: parent.bottom
            width: parent.width
            clip: true
            model: S.AppsService.ready ? S.AppsService.search(query.text) : []
            Caption {
                visible: results.count === 0
                text: S.AppsService.ready ? "No matching apps" : "Loading apps..."
                color: Colors.textMuted
            }
            delegate: Segment {
                required property var modelData
                required property int index
                width: results.width
                alignment: Qt.AlignLeft
                height: Tokens.rowHeight
                text: modelData.name
                image: modelData.icon
                selected: ListView.isCurrentItem
                onClicked: root.launch(index)
            }
        }
    }
}
