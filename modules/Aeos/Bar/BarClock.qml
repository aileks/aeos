pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Settings
import Aeos.Services
import Aeos.Ui
import "calendar.js" as Calendar

Text {
    id: root

    property date now: new Date()
    // waku's Clock draws its large time at 88 px; the analog clock matches it.
    readonly property int clockSize: 88

    height: Tokens.pillHeight
    verticalAlignment: Text.AlignVCenter
    color: hover.hovered ? Colors.accent : Colors.text
    Behavior on color {
        ColorAnimation {
            duration: Tokens.motionDuration
        }
    }
    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
    }
    font.family: Tokens.fontFamily
    font.pixelSize: Tokens.fontPixelSize
    text: Preferences.displayDate(now, Locale.ShortFormat) + "  " + Preferences.displayTime(now)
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
            month.monthShift = 0;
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
                width: Tokens.popupWidth - root.clockSize - Tokens.spacing
                anchors.verticalCenter: parent.verticalCenter
                Caption {
                    width: parent.width
                    fontSizeMode: Text.HorizontalFit
                    minimumPixelSize: Tokens.fontPixelSize
                    text: Preferences.displayTime(root.now)
                    font.pixelSize: root.clockSize * 0.6
                    font.weight: Font.Black
                }
                Caption {
                    width: parent.width
                    wrapMode: Text.Wrap
                    text: Preferences.displayDate(root.now, Locale.LongFormat)
                }
                Muted {
                    text: "Week " + Calendar.isoWeek(root.now)
                }
            }
        }
        MonthGrid {
            id: month
            now: root.now
            onPicked: day => {
                Agenda.selectedDay = day;
                popup.toggle();
                Surfaces.toggle("calendar");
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
            radius: Tokens.rounded ? height / 2 : 0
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
