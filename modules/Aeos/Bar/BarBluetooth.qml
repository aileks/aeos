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
                text: S.Bluetooth.radioOn ? "Disable Bluetooth" : "Enable Bluetooth"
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
        Notice {
            text: S.Bluetooth.error
            width: Tokens.popupWidth
        }
        ListView {
            width: Tokens.popupWidth
            height: Math.min(contentHeight, Tokens.overlayHeight)
            clip: true
            model: S.Bluetooth.radioOn ? S.Bluetooth.devices : []
            delegate: ConnectionRow {
                label: modelData.name
                needsPairing: !modelData.paired
                canForget: modelData.paired
                actionEnabled: !S.Bluetooth.pairing && (needsPairing || modelData.canConnect)
                onActionClicked: {
                    if (needsPairing)
                        S.Bluetooth.pairDevice(modelData.id);
                    else if (modelData.connected)
                        S.Bluetooth.disconnectDevice(modelData.id);
                    else
                        S.Bluetooth.connectDevice(modelData.id);
                }
                onForgetClicked: S.Bluetooth.forgetDevice(modelData.id)
            }
        }
    }
}
