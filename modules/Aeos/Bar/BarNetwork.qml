pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku.services as S
import Aeos.Settings
import Aeos.Ui
import Aeos.Theme

Segment {
    id: root
    flat: true
    readonly property string kind: hasInternet() ? S.Network.kind : "none"
    /** On Ethernet, the Wi-Fi list stays closed and unscanned until the user expands it. */
    readonly property bool wifiShown: S.Network.wifiAvailable && (S.Network.kind !== "ethernet" || wifiExpanded)
    property bool wifiExpanded: false
    property string failure: ""
    property string pending: ""

    visible: S.Network.available
    glyph: kind === "ethernet" ? "" : kind === "wifi" ? wifiGlyph(S.Network.signalPercent) : ""
    hint: kind === "ethernet" ? "Ethernet" : kind === "wifi" ? S.Network.ssid : "Disconnected"
    onClicked: popup.toggle()

    // Windows reports InternetAccess as 3. Ethernet can stay up during an outage.
    function hasInternet(): bool {
        return S.Network.connectivity === 3;
    }

    /** Windows' Wi-Fi strength glyphs, stepped at waku's 20% signal bands (waku's Wifi.qml). */
    function wifiGlyph(percent: int): string {
        return percent >= 80 ? "" : percent >= 60 ? "" : percent >= 40 ? "" : "";
    }

    function scan(): void {
        if (S.Network.wifiEnabled)
            S.Network.refresh();
    }

    // waku can pick a virtual adapter's address independently of the internet connection.
    AgentProcess {
        id: lookup
        property string address: ""
        property bool refreshPending: false
        timeoutMode: AgentProcess.Reply
        function refresh(): void {
            refreshPending = requestTimeout.running;
            if (!root.hasInternet())
                address = "";
            else if (!refreshPending)
                request(["internet-address"]);
        }
        onAnswered: result => {
            if (!popup.visible || !root.hasInternet())
                return;
            if (refreshPending)
                refresh();
            else
                address = result?.address ?? "";
        }
    }
    Connections {
        target: S.Network
        function onUpdated(): void {
            if (popup.visible)
                lookup.refresh();
        }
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
            S.Network.refreshConnectivity();
            if (root.wifiShown)
                root.scan();
        }
        onClosed: {
            lookup.address = "";
            lookup.refreshPending = true;
            password.clear();
            root.pending = "";
            root.failure = "";
            root.wifiExpanded = false;
        }
        Caption {
            width: Tokens.popupWidth
            text: root.kind === "ethernet" ? "Ethernet connected" : root.hint
        }
        Caption {
            width: Tokens.popupWidth
            visible: root.kind === "wifi"
            text: "Signal " + S.Network.signalPercent + "%"
            color: Colors.textMuted
        }
        Caption {
            width: Tokens.popupWidth
            visible: root.kind !== "none" && lookup.address !== ""
            text: "IP " + lookup.address
            color: Colors.textMuted
        }
        Row {
            spacing: Tokens.pillSpacing
            Segment {
                visible: S.Network.kind === "ethernet" && S.Network.wifiAvailable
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
                onClicked: S.Shell.open(S.Network.kind === "ethernet" ? "ms-settings:network-ethernet" : S.Network.kind === "wifi" ? "ms-settings:network-wifi" : "ms-settings:network-status")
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
            Notice {
                width: Tokens.popupWidth
                text: root.failure || S.Network.wifiSwitchError
            }
            ListView {
                width: Tokens.popupWidth
                height: Math.min(contentHeight, Tokens.overlayHeight)
                clip: true
                model: S.Network.wifiEnabled ? S.Network.networks : []
                delegate: ConnectionRow {
                    label: modelData.ssid
                    canForget: modelData.known
                    onActionClicked: {
                        root.failure = "";
                        password.clear();
                        root.pending = "";
                        if (modelData.connected)
                            S.Network.disconnectWifi(modelData.ssid);
                        else if (modelData.secured && !modelData.known) {
                            root.pending = modelData.ssid;
                            password.forceActiveFocus();
                        } else if (!S.Network.connectTo(modelData.ssid))
                            root.failure = "Cannot connect to " + modelData.ssid;
                    }
                    onForgetClicked: S.Network.forgetWifi(modelData.ssid)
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
