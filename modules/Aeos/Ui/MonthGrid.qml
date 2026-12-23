pragma ComponentBehavior: Bound
import QtQuick
import Aeos.Theme
import Aeos.Services
import "../Bar/calendar.js" as Calendar
import "../Services/agenda.js" as Logic

Column {
    id: root
    property date now: new Date()
    property string selectedDay: ""
    signal picked(string day)
    property int monthShift: 0
    readonly property date shown: new Date(now.getFullYear(), now.getMonth() + monthShift, 1)
    readonly property int firstDay: Qt.locale().firstDayOfWeek % 7
    // Eight columns, week number plus seven days, fill the popup width.
    readonly property real cellSize: Tokens.popupWidth / 8
    add: FadeIn {
        enabled: Tokens.animateControl(root)
    }

    component Muted: Caption {
        color: Colors.textMuted
        font.pixelSize: Tokens.smallFontPixelSize
        horizontalAlignment: Text.AlignHCenter
    }

    function monthsBetween(from: date, to: date): int {
        return (to.getFullYear() - from.getFullYear()) * 12 + to.getMonth() - from.getMonth();
    }
    function showDay(day: string): void {
        now = new Date();
        monthShift = day ? monthsBetween(now, new Date(day + "T12:00:00")) : 0;
    }
    /** Moves the highlight after midnight and keeps the month on screen. */
    function followDate(): void {
        const today = new Date();
        // A new date rebuilds the grid, so leave it alone the rest of the day.
        if (Logic.dateKey(today) === Logic.dateKey(now))
            return;
        const passed = monthsBetween(now, today);
        now = today;
        monthShift -= passed;
    }
    Timer {
        interval: 60020 - Date.now() % 60000
        running: root.visible
        triggeredOnStart: true
        repeat: true
        onTriggered: {
            root.followDate();
            interval = 60020 - Date.now() % 60000;
        }
    }
    Row {
        Segment {
            width: root.cellSize
            glyph: ""
            hint: "Previous month"
            onClicked: root.monthShift--
        }
        Segment {
            width: 6 * root.cellSize
            text: Qt.locale().standaloneMonthName(root.shown.getMonth()) + " " + root.shown.getFullYear()
            hint: "Back to this month"
            onClicked: root.monthShift = 0
        }
        Segment {
            width: root.cellSize
            glyph: ""
            hint: "Next month"
            onClicked: root.monthShift++
        }
    }
    Row {
        Muted {
            width: root.cellSize
            height: Tokens.rowHeight
            text: "Wk"
        }
        Repeater {
            model: 7
            delegate: Muted {
                required property int index
                width: root.cellSize
                height: Tokens.rowHeight
                text: Qt.locale().dayName((root.firstDay + index) % 7, Locale.ShortFormat)
            }
        }
    }
    Repeater {
        model: Calendar.monthWeeks(root.shown.getFullYear(), root.shown.getMonth(), root.firstDay)
        delegate: Row {
            id: week
            required property var modelData
            Muted {
                width: root.cellSize
                height: Tokens.rowHeight
                text: week.modelData.week
                Rectangle {
                    anchors.right: parent.right
                    width: 1
                    height: parent.height
                    color: Colors.selection
                }
            }
            Repeater {
                model: week.modelData.days
                delegate: Item {
                    id: cell
                    required property var modelData
                    readonly property bool isToday: modelData.day === root.now.getDate() && modelData.month === root.now.getMonth() && modelData.year === root.now.getFullYear()
                    readonly property string dayKey: Logic.dateKey(new Date(modelData.year, modelData.month, modelData.day))
                    width: root.cellSize
                    height: Tokens.rowHeight
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button
                    Accessible.name: dayKey
                    Accessible.onPressAction: root.picked(dayKey)
                    Keys.onReturnPressed: root.picked(dayKey)
                    Keys.onSpacePressed: root.picked(dayKey)
                    HoverHandler {
                        id: hover
                        cursorShape: Qt.PointingHandCursor
                    }
                    TapHandler {
                        onTapped: root.picked(cell.dayKey)
                    }
                    Rectangle {
                        anchors.centerIn: parent
                        width: Tokens.pillHeight + Tokens.pillSpacing
                        height: width
                        radius: Tokens.rounded ? width / 2 : 0
                        color: cell.isToday ? Colors.accent : cell.dayKey === root.selectedDay ? Colors.selection : Colors.hover
                        border.color: cell.activeFocus || hover.hovered ? (cell.isToday ? Colors.text : Colors.accent) : color
                        opacity: hover.hovered || cell.isToday || cell.activeFocus || cell.dayKey === root.selectedDay ? 1 : 0
                        Behavior on opacity {
                            enabled: Tokens.animateControl(root)
                            NumberAnimation {
                                duration: Tokens.motionDuration
                            }
                        }
                        Behavior on border.color {
                            enabled: Tokens.animateControl(root)
                            ColorAnimation {
                                duration: Tokens.motionDuration
                            }
                        }
                    }
                    Rectangle {
                        anchors.horizontalCenter: parent.horizontalCenter
                        anchors.bottom: parent.bottom
                        width: Tokens.pillSpacing
                        height: width
                        radius: width / 2
                        color: Colors.accent
                        visible: !!Agenda.notes.contents[cell.dayKey] || Agenda.taskDates.has(cell.dayKey)
                    }
                    Caption {
                        anchors.fill: parent
                        horizontalAlignment: Text.AlignHCenter
                        text: cell.modelData.day
                        color: cell.isToday ? Colors.textOnAccent : cell.modelData.inMonth || hover.hovered ? Colors.text : Colors.textMuted
                        opacity: cell.modelData.inMonth || hover.hovered ? 1 : 0.5
                    }
                }
            }
        }
    }
}
