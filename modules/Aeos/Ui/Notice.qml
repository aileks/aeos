import QtQuick

Segment {
    id: root
    onClicked: popup.toggle()
    BarPopup {
        id: popup
        anchor.item: root
        Caption {
            text: "Not implemented yet"
        }
    }
}
