pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku.services as S
import Aeos.Ui
import Aeos.Theme

Segment {
    id: root
    flat: true
    readonly property string kind: S.Network.kind
    /** On Ethernet, the Wi-Fi list stays closed and unscanned until the user expands it. */
    readonly property bool wifiShown: S.Network.wifiAvailable && (kind !== "ethernet" || wifiExpanded)
    property bool wifiExpanded: false
    property string failure: ""
    property string pending: ""

    visible: S.Network.available
    glyph: kind === "ethernet" ? "" : kind === "wifi" ? wifiGlyph(S.Network.signalPercent) : ""
    hint: kind === "ethernet" ? "Ethernet" : kind === "wifi" ? S.Network.ssid : "Disconnected"
    onClicked: popup.toggle()

    /** Windows' Wi-Fi strength glyphs, stepped at waku's 20% signal bands (waku's Wifi.qml). */
    function wifiGlyph(percent: int): string {
        return percent >= 80 ? "" : percent >= 60 ? "" : percent >= 40 ? "" : "";
    }

    function scan(): void {
        if (S.Network.wifiEnabled)
            S.Network.refresh();
    }

    Connections {
        target: S.Network
        function onWifiConnectionFailed(ssid: string, reason: string): void {
            root.failure = ssid + ": " + reason;
        }
        function onWifiConnectionSucceeded(ssid: string): void {
            root.failure = "";
        }
    }
    BarPopup {
        id: popup
        anchor.item: root
        onOpened: {
            if (root.wifiShown)
                root.scan();
        }
        onClosed: {
            password.clear();
            root.pending = "";
            root.failure = "";
            root.wifiExpanded = false;
        }
        Caption {
            width: Tokens.popupWidth
            text: root.kind === "ethernet" ? "Ethernet connected" : root.kind === "wifi" ? S.Network.ssid : "Disconnected"
        }
        Caption {
            width: Tokens.popupWidth
            visible: root.kind === "wifi"
            text: "Signal " + S.Network.signalPercent + "%"
            color: Colors.textMuted
        }
        Caption {
            width: Tokens.popupWidth
            visible: S.Network.ipAddress !== ""
            text: "IP " + S.Network.ipAddress
            color: Colors.textMuted
        }
        Row {
            spacing: Tokens.pillSpacing
            Segment {
                visible: root.kind === "ethernet" && S.Network.wifiAvailable
                text: "Wi-Fi"
                selected: root.wifiExpanded
                onClicked: {
                    root.wifiExpanded = !root.wifiExpanded;
                    if (root.wifiExpanded)
                        root.scan();
                }
            }
            Segment {
                text: "Settings"
                onClicked: S.Shell.open(root.kind === "ethernet" ? "ms-settings:network-ethernet" : root.kind === "wifi" ? "ms-settings:network-wifi" : "ms-settings:network-status")
            }
        }
        Column {
            visible: root.wifiShown
            spacing: Tokens.spacing
            Row {
                spacing: Tokens.pillSpacing
                Segment {
                    text: S.Network.wifiEnabled ? "Disable Wi-Fi" : "Enable Wi-Fi"
                    enabled: !S.Network.wifiSwitching
                    onClicked: S.Network.setWifiEnabled(!S.Network.wifiEnabled)
                }
                Segment {
                    text: S.Network.scanning ? "Scanning..." : "Scan"
                    enabled: S.Network.wifiEnabled && !S.Network.scanning
                    onClicked: S.Network.refresh()
                }
            }
            Caption {
                width: Tokens.popupWidth
                text: root.failure || S.Network.wifiSwitchError
                visible: text !== ""
                color: Colors.error
                wrapMode: Text.Wrap
            }
            ListView {
                id: networks
                width: Tokens.popupWidth
                height: Math.min(contentHeight, Tokens.overlayHeight)
                clip: true
                model: S.Network.wifiEnabled ? S.Network.networks : []
                delegate: Row {
                    id: row
                    required property var modelData
                    width: networks.width
                    height: Tokens.rowHeight
                    Caption {
                        width: parent.width - action.width - forget.width
                        height: Tokens.pillHeight
                        text: row.modelData.ssid
                        color: row.modelData.connected ? Colors.accent : Colors.text
                    }
                    Segment {
                        id: action
                        text: row.modelData.connected ? "Disconnect" : "Connect"
                        onClicked: {
                            const network = row.modelData;
                            root.failure = "";
                            password.clear();
                            root.pending = "";
                            if (network.connected)
                                S.Network.disconnectWifi(network.ssid);
                            else if (network.secured && !network.known) {
                                root.pending = network.ssid;
                                password.forceActiveFocus();
                            } else if (!S.Network.connectTo(network.ssid))
                                root.failure = "Cannot connect to " + network.ssid;
                        }
                    }
                    Segment {
                        id: forget
                        visible: row.modelData.known
                        text: "Forget"
                        onClicked: S.Network.forgetWifi(row.modelData.ssid)
                    }
                }
            }
            TextField {
                id: password
                visible: root.pending !== ""
                width: Tokens.popupWidth
                placeholderText: "Password for " + root.pending
                echoMode: TextInput.Password
                font.family: Tokens.fontFamily
                font.pixelSize: Tokens.fontPixelSize
                color: Colors.text
                placeholderTextColor: Colors.textMuted
                background: Rectangle {
                    color: Colors.selection
                    radius: Tokens.controlRadius
                }
                onAccepted: {
                    if (!S.Network.connectTo(root.pending, text))
                        root.failure = "Cannot connect to " + root.pending;
                    clear();
                    root.pending = "";
                }
            }
        }
    }
}
