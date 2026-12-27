pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui
import "../Services/agenda.js" as Logic

Flickable {
    id: root
    signal openTasks
    clip: true
    contentHeight: body.height
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ScrollBar {}
    onVisibleChanged: if (visible) {
        followDate();
        month.showDay(Agenda.selectedDay);
    }
    /** A new date is moving the selection, so the grid keeps the month on screen. */
    property bool isFollowing: false
    /** Leaves the day alone while the user writes its note. */
    function followDate(): void {
        if (note.activeFocus)
            return;
        isFollowing = true;
        Agenda.followDate();
        isFollowing = false;
    }
    Connections {
        target: Agenda
        function onSelectedDayChanged(): void {
            if (!root.isFollowing)
                month.showDay(Agenda.selectedDay);
        }
    }
    Row {
        id: body
        width: root.width - Tokens.spacing
        spacing: Tokens.spacing
        MonthGrid {
            id: month
            selectedDay: Agenda.selectedDay
            onPicked: day => Agenda.select(day)
            onNowChanged: root.followDate()
        }
        Column {
            id: dayView
            width: body.width - month.width - body.spacing
            spacing: Tokens.padding
            Caption {
                text: Preferences.displayDay(Agenda.selectedDay)
                color: Colors.accent
                font.bold: true
            }
            Notice {
                text: Agenda.notes.problem
            }
            TextArea {
                id: note
                width: dayView.width
                implicitHeight: Math.max(Tokens.rowHeight * 4, contentHeight + 2 * Tokens.padding)
                padding: Tokens.padding
                color: Colors.text
                placeholderText: "Day note"
                placeholderTextColor: Colors.textMuted
                font.family: Tokens.fontFamily
                font.pixelSize: Tokens.fontPixelSize
                wrapMode: TextEdit.Wrap
                textFormat: TextEdit.PlainText
                background: Rectangle {
                    color: Colors.selection
                    radius: Tokens.controlRadius
                }
                enabled: Agenda.notes.ready
                readonly property string dayText: Agenda.drafts[Agenda.selectedDay] ?? Agenda.notes.contents[Agenda.selectedDay] ?? ""
                text: dayText
                onTextChanged: if (activeFocus && text !== dayText)
                    Agenda.editNote(Agenda.selectedDay, text)
                onActiveFocusChanged: root.followDate()
            }
            Segment {
                text: "Save"
                enabled: Agenda.notes.ready && Agenda.hasDrafts
                onClicked: Agenda.saveNotes()
            }
            Caption {
                text: "Due tasks"
                color: Colors.accent
            }
            Repeater {
                model: Logic.dayTasks(Agenda.tasks.contents, Agenda.selectedDay)
                delegate: Segment {
                    required property var modelData
                    width: dayView.width
                    flat: true
                    alignment: Qt.AlignLeft
                    text: [modelData.done ? "Done" : "", Preferences.displayWallTime(modelData.time), modelData.title].filter(Boolean).join("  ")
                    onClicked: root.openTasks()
                }
            }
            Segment {
                text: "Tasks"
                onClicked: root.openTasks()
            }
        }
    }
}
