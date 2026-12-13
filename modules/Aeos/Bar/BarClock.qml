// The date and time, redrawn once a minute. A click opens a greeting, a large time, an analog
// clock, the month with ISO week numbers, and how much of the day has passed.
pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Ui
import "calendar.js" as Calendar

Text {
    id: root

    property date now: new Date()
    // Months away from the current one in the popup's month view.
    property int monthShift: 0
    readonly property date shown: new Date(now.getFullYear(), now.getMonth() + monthShift, 1)
    readonly property int firstDay: Qt.locale().firstDayOfWeek % 7
    // Eight columns, the week number and seven days, fill the popup width.
    readonly property real cellSize: Tokens.popupWidth / 8
    // waku's Clock draws its large time at 88 px; the analog clock matches it.
    readonly property int clockSize: 88

    height: Tokens.pillHeight
    verticalAlignment: Text.AlignVCenter
    color: Colors.text
    font.family: Tokens.fontFamily
    font.pixelSize: Tokens.fontPixelSize
    text: Qt.formatDateTime(now, "ddd d MMM  HH:mm")
    Accessible.role: Accessible.Button
    Accessible.name: "Calendar"

    Timer {
        interval: 60020 - (root.now.getTime() % 60000)
        running: true
        repeat: true
        onTriggered: root.now = new Date()
    }
    TapHandler {
        onTapped: {
            root.now = new Date();
            root.monthShift = 0;
            popup.toggle();
        }
    }

    component Muted: Caption {
        color: Colors.textMuted
        font.pixelSize: Tokens.smallFontPixelSize
        horizontalAlignment: Text.AlignHCenter
    }

    BarPopup {
        id: popup
        anchor.item: root
        Caption {
            width: Tokens.popupWidth
            text: Calendar.greeting(root.now.getHours(), S.ControlCenter.userName)
            color: Colors.accent
        }
        Row {
            spacing: Tokens.spacing
            Item {
                id: face
                width: root.clockSize
                height: root.clockSize
                readonly property real center: width / 2
                Rectangle {
                    anchors.fill: parent
                    radius: width / 2
                    color: "transparent"
                    border.color: Colors.textMuted
                    border.width: 2
                }
                Repeater {
                    model: 12
                    delegate: Rectangle {
                        id: tick
                        required property int index
                        x: face.center - width / 2
                        y: 4
                        width: 2
                        height: tick.index % 3 === 0 ? 8 : 4
                        color: Colors.textMuted
                        transform: Rotation {
                            origin.x: 1
                            origin.y: face.center - 4
                            angle: 30 * tick.index
                        }
                    }
                }
                Rectangle {
                    x: face.center - width / 2
                    y: face.center - height
                    width: 4
                    height: face.center * 0.55
                    radius: 2
                    color: Colors.text
                    transform: Rotation {
                        origin.x: 2
                        origin.y: face.center * 0.55
                        angle: 30 * (root.now.getHours() % 12) + root.now.getMinutes() / 2
                    }
                }
                Rectangle {
                    x: face.center - width / 2
                    y: face.center - height
                    width: 2
                    height: face.center * 0.8
                    radius: 1
                    color: Colors.accent
                    transform: Rotation {
                        origin.x: 1
                        origin.y: face.center * 0.8
                        angle: 6 * root.now.getMinutes()
                    }
                }
                Rectangle {
                    x: face.center - 3
                    y: face.center - 3
                    width: 6
                    height: 6
                    radius: 3
                    color: Colors.accent
                }
            }
            Column {
                anchors.verticalCenter: parent.verticalCenter
                Caption {
                    text: Qt.formatTime(root.now, "HH:mm")
                    font.pixelSize: root.clockSize * 0.6
                    font.weight: Font.Black
                }
                Caption {
                    text: Qt.formatDate(root.now, "dddd d MMMM")
                }
                Muted {
                    text: "Week " + Calendar.isoWeek(root.now)
                }
            }
        }
        Column {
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
                            width: root.cellSize
                            height: Tokens.rowHeight
                            Rectangle {
                                anchors.centerIn: parent
                                width: Tokens.pillHeight + Tokens.pillSpacing
                                height: width
                                radius: width / 2
                                color: Colors.accent
                                visible: cell.isToday
                            }
                            Caption {
                                anchors.fill: parent
                                horizontalAlignment: Text.AlignHCenter
                                text: cell.modelData.day
                                color: cell.isToday ? Colors.surface : cell.modelData.inMonth ? Colors.text : Colors.textMuted
                                opacity: cell.modelData.inMonth ? 1 : 0.5
                            }
                        }
                    }
                }
            }
        }
        Muted {
            width: Tokens.popupWidth
            horizontalAlignment: Text.AlignLeft
            text: Math.floor(100 * Calendar.dayProgress(root.now)) + "% of the day has passed"
        }
        Rectangle {
            width: Tokens.popupWidth
            height: Tokens.pillSpacing
            radius: height / 2
            color: Colors.selection
            Rectangle {
                width: parent.width * Calendar.dayProgress(root.now)
                height: parent.height
                radius: parent.radius
                color: Colors.accent
            }
        }
    }
}
