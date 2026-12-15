pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Ui
import Aeos.Theme

Segment {
    id: root
    flat: true
    visible: S.Bluetooth.available
    glyph: "\ue702"
    selected: S.Bluetooth.connectedCount > 0
    hint: S.Bluetooth.connectedNames.join(", ") || "Bluetooth"
    onClicked: popup.toggle()
    BarPopup {
        id: popup
        anchor.item: root
        Row {
            spacing: Tokens.pillSpacing
            Segment {
                text: S.Bluetooth.radioOn ? "Bluetooth on" : "Bluetooth off"
                selected: S.Bluetooth.radioOn
                onClicked: S.Bluetooth.setRadio(!S.Bluetooth.radioOn)
            }
            Segment {
                text: S.Bluetooth.scanning ? "Scanning..." : "Scan"
                enabled: S.Bluetooth.radioOn && !S.Bluetooth.scanning
                onClicked: S.Bluetooth.scan()
            }
            Segment {
                visible: S.Bluetooth.pairing
                text: "Cancel"
                onClicked: S.Bluetooth.cancelPair()
            }
        }
        Caption {
            text: S.Bluetooth.error
            visible: text !== ""
            width: Tokens.popupWidth
            color: Colors.error
            wrapMode: Text.Wrap
        }
        ListView {
            id: devices
            width: Tokens.popupWidth
            height: Math.min(contentHeight, Tokens.overlayHeight)
            clip: true
            model: S.Bluetooth.radioOn ? S.Bluetooth.devices : []
            delegate: Row {
                id: row
                required property var modelData
                width: devices.width
                height: Tokens.rowHeight
                Caption {
                    width: parent.width - action.width - forget.width
                    height: Tokens.pillHeight
                    text: row.modelData.name
                    color: row.modelData.connected ? Colors.accent : Colors.text
                }
                Segment {
                    id: action
                    text: !row.modelData.paired ? "Pair" : row.modelData.connected ? "Disconnect" : "Connect"
                    enabled: !S.Bluetooth.pairing && (!row.modelData.paired || row.modelData.canConnect)
                    onClicked: {
                        const device = row.modelData;
                        if (!device.paired)
                            S.Bluetooth.pairDevice(device.id);
                        else if (device.connected)
                            S.Bluetooth.disconnectDevice(device.id);
                        else
                            S.Bluetooth.connectDevice(device.id);
                    }
                }
                Segment {
                    id: forget
                    text: "Forget"
                    visible: row.modelData.paired
                    onClicked: S.Bluetooth.forgetDevice(row.modelData.id)
                }
            }
        }
    }
}
