pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Ui

ShellOverlay {
    id: root
    name: "power"
    implicitWidth: Tokens.popupWidth
    implicitHeight: actions.implicitHeight + 2 * Tokens.spacing
    onVisibleChanged: if (!visible)
        S.ControlCenter.cancelAction()
    Column {
        id: actions
        anchors.centerIn: parent
        opacity: reveal.progress
        transform: Reveal {
            id: reveal
            shown: root.visible
        }
        spacing: Tokens.pillSpacing
        Repeater {
            model: [
                {
                    label: "Lock",
                    action: "lock"
                },
                {
                    label: "Sleep",
                    action: "sleep"
                },
                {
                    label: "Hibernate",
                    action: "hibernate"
                },
                {
                    label: "Sign out",
                    action: "signOut"
                },
                {
                    label: "Restart",
                    action: "restart"
                },
                {
                    label: "Shut down",
                    action: "shutdown"
                }
            ]
            delegate: Segment {
                required property var modelData
                width: Tokens.popupWidth - 2 * Tokens.spacing
                height: Tokens.rowHeight
                selected: S.ControlCenter.pendingAction === modelData.action
                text: (selected ? "Confirm " : "") + modelData.label
                onClicked: {
                    S.ControlCenter.requestAction(modelData.action);
                    if (!S.ControlCenter.pendingAction)
                        root.hide();
                }
            }
        }
    }
}
