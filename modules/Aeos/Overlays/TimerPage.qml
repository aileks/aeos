pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import Aeos.Theme
import Aeos.Ui
import Aeos.Services

Column {
    id: root
    signal openTasks
    spacing: Tokens.spacing

    Caption {
        anchors.horizontalCenter: parent.horizontalCenter
        visible: !!text
        text: FocusTimer.problem
        color: Colors.error
    }

    component PanelBody: Rectangle {
        Layout.fillWidth: true
        Layout.fillHeight: true
        implicitHeight: Tokens.overlayHeight / 2
        radius: Tokens.radius
        color: Colors.bar
        border.color: Colors.border
    }
    component TimerAction: Segment {
        width: Tokens.popupWidth / 4
        height: Tokens.rowHeight
    }
    RowLayout {
        width: parent.width
        uniformCellSizes: true
        spacing: Tokens.spacing
        enabled: FocusTimer.ready
        PanelBody {
            Column {
                anchors.centerIn: parent
                spacing: Tokens.spacing
                Caption {
                    anchors.horizontalCenter: parent.horizontalCenter
                    color: Colors.accent
                    font.bold: true
                    text: FocusTimer.label + "   /   Session " + Math.min(FocusTimer.contents.session, FocusTimer.settings?.sessions ?? FocusTimer.contents.session) + " of " + (FocusTimer.settings?.sessions ?? "")
                }
                Caption {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: FocusTimer.countdown
                    font.pixelSize: Tokens.rowHeight
                }
                Row {
                    spacing: Tokens.pillSpacing
                    TimerAction {
                        text: FocusTimer.contents.deadline ? "Pause" : FocusTimer.contents.paused ? "Resume" : "Start"
                        selected: true
                        onClicked: FocusTimer.togglePeriod()
                    }
                    TimerAction {
                        text: "Skip"
                        onClicked: FocusTimer.advance()
                    }
                    TimerAction {
                        text: "Reset"
                        hint: "Reset cycle"
                        onClicked: FocusTimer.change({
                            deadline: 0,
                            paused: 0,
                            session: 1,
                            period: "focus"
                        })
                    }
                }
            }
        }
        PanelBody {
            Column {
                anchors.centerIn: parent
                spacing: Tokens.spacing
                Caption {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: "Stopwatch"
                    color: Colors.accent
                    font.bold: true
                }
                Caption {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: FocusTimer.stopwatch
                    font.pixelSize: Tokens.rowHeight
                }
                Row {
                    spacing: Tokens.pillSpacing
                    TimerAction {
                        text: FocusTimer.contents.started ? "Pause" : FocusTimer.contents.elapsed ? "Resume" : "Start"
                        selected: true
                        onClicked: FocusTimer.toggleStopwatch()
                    }
                    TimerAction {
                        text: "Reset"
                        onClicked: FocusTimer.change({
                            started: 0,
                            elapsed: 0
                        })
                    }
                }
            }
        }
    }
    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: Tokens.padding
        Caption {
            text: FocusTimer.task?.title ?? "No task selected"
            width: Math.min(implicitWidth, Tokens.popupWidth)
            height: Tokens.pillHeight
        }
        Segment {
            text: FocusTimer.task ? "Unlink task" : "Choose task"
            onClicked: if (FocusTimer.task)
                FocusTimer.change({
                    task: ""
                })
            else
                root.openTasks()
        }
    }
}
