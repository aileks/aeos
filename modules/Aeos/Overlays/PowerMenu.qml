pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Ui
import "launcher.js" as Launcher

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
            model: Launcher.powerActions
            delegate: Segment {
                required property var modelData
                width: Tokens.popupWidth - 2 * Tokens.spacing
                height: Tokens.rowHeight
                selected: S.ControlCenter.pendingAction === modelData.power
                text: (selected ? "Confirm " : "") + modelData.name
                onClicked: {
                    S.ControlCenter.requestAction(modelData.power);
                    if (!S.ControlCenter.pendingAction)
                        root.hide();
                }
            }
        }
    }
}
