pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import waku.services as S
import Aeos.Ui
import Aeos.Services
import "../Services/agenda.js" as Logic
import Aeos.Theme
import Aeos.Settings
import "../Settings/settings.js" as Settings

Flickable {
    id: root
    signal navigate(string destination)
    readonly property var dashboard: Preferences.current.dashboard
    readonly property var cards: dashboard.cards.filter(id => !dashboard.hidden.includes(id))
    readonly property var views: ({
            weather: weather,
            agenda: agenda,
            profile: profile,
            clock: clock,
            media: media,
            levels: levels,
            usage: usage,
            system: system,
            shortcuts: shortcuts
        })
    property date now: new Date()
    Timer {
        running: true
        repeat: true
        interval: 1000
        onTriggered: root.now = new Date()
    }
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    implicitHeight: grid.implicitHeight
    contentHeight: grid.height
    ScrollBar.vertical: ScrollBar {}
    GridLayout {
        id: grid
        x: Tokens.spacing / 2
        width: root.width - Tokens.spacing
        uniformCellWidths: true
        columns: width >= 2 * Tokens.popupWidth + Tokens.spacing ? 2 : 1
        rowSpacing: Tokens.spacing
        columnSpacing: Tokens.spacing
        Repeater {
            model: root.cards
            delegate: Rectangle {
                id: card
                required property string modelData
                required property int index
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.columnSpan: index === root.cards.length - 1 && index % 2 === 0 ? grid.columns : 1
                implicitHeight: body.height + 2 * Tokens.padding
                radius: Tokens.radius
                color: Colors.bar
                border.color: Colors.border
                Column {
                    id: body
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.top: parent.top
                    anchors.topMargin: Tokens.padding
                    width: parent.width - 2 * Tokens.padding
                    spacing: Tokens.padding
                    Caption {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: Settings.cardNames[card.modelData]
                        color: Colors.accent
                        font.bold: true
                    }
                    Loader {
                        width: body.width
                        sourceComponent: root.views[card.modelData]
                    }
                }
            }
        }
    }
    Segment {
        anchors.centerIn: parent
        visible: !root.cards.length
        text: "Choose cards"
        onClicked: root.navigate("dashboard")
    }
    Component {
        id: weather
        Column {
            id: outlook
            readonly property var reading: WeatherFeed.forecast
            spacing: Tokens.pillSpacing
            Segment {
                text: WeatherFeed.settings.location || "Choose a location"
                width: outlook.width
                onClicked: root.navigate("weather")
            }
            Caption {
                text: WeatherFeed.problem || (WeatherFeed.endpoint && !outlook.reading ? "Loading..." : "")
                visible: !!text
                color: Colors.textMuted
            }
            Caption {
                text: outlook.reading ? outlook.reading.temperature + (WeatherFeed.imperial ? "°F" : "°C") + "   " + outlook.reading.summary + "   H " + outlook.reading.high + "°  L " + outlook.reading.low + "°" : ""
                visible: !!text
                font.bold: true
            }
            Caption {
                text: outlook.reading ? "Humidity " + outlook.reading.humidity + "%   Wind " + outlook.reading.wind + (WeatherFeed.imperial ? " mph" : " km/h") : ""
                visible: !!text
            }
            Flow {
                width: outlook.width
                spacing: Tokens.padding
                Repeater {
                    model: outlook.reading?.hours ?? []
                    delegate: Caption {
                        required property var modelData
                        text: Preferences.displayWallTime(modelData.time) + "  " + modelData.temperature + "°"
                    }
                }
            }
            Segment {
                visible: !!WeatherFeed.endpoint
                text: outlook.reading ? "Open-Meteo  " + Preferences.displayDate(WeatherFeed.updated, Locale.ShortFormat) + "  " + Preferences.displayTime(WeatherFeed.updated) : "Open-Meteo"
                onClicked: S.Shell.open("https://open-meteo.com/")
            }
        }
    }
    Component {
        id: agenda
        Column {
            id: upcoming
            Segment {
                width: upcoming.width
                text: FocusTimer.label + "   " + FocusTimer.countdown
                onClicked: root.navigate("timer")
            }
            readonly property string today: Logic.dateKey(root.now)
            Segment {
                width: upcoming.width
                text: Agenda.notes.contents[upcoming.today]?.split("\n")[0] || "Add a note for today"
                onClicked: {
                    Agenda.selectedDay = upcoming.today;
                    root.navigate("calendar");
                }
            }
            spacing: Tokens.pillSpacing
            Repeater {
                model: Agenda.active.slice(0, 3)
                delegate: Segment {
                    required property var modelData
                    width: upcoming.width
                    text: [Preferences.displayDay(modelData.date), Preferences.displayWallTime(modelData.time), modelData.title].filter(Boolean).join("  ")
                    onClicked: root.navigate("tasks")
                }
            }
            Segment {
                width: upcoming.width
                text: Agenda.active.length === 1 ? "1 open task" : Agenda.active.length + " open tasks"
                onClicked: root.navigate("tasks")
            }
        }
    }
    Component {
        id: profile
        Column {
            spacing: Tokens.spacing
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: Tokens.padding
                Image {
                    source: S.ControlCenter.avatarUrl
                    width: Tokens.rowHeight
                    height: width
                    visible: status === Image.Ready
                    fillMode: Image.PreserveAspectCrop
                }
                Caption {
                    height: Tokens.rowHeight
                    text: S.ControlCenter.userName || "Windows"
                    font.bold: true
                }
            }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: Tokens.pillSpacing
                Segment {
                    text: "Dark mode"
                    selected: S.ControlCenter.darkMode
                    enabled: S.ControlCenter.available
                    onClicked: S.ControlCenter.toggleTheme()
                }
                Segment {
                    text: "Wallpaper"
                    onClicked: root.navigate("wallpaper")
                }
                Segment {
                    text: "Settings"
                    onClicked: root.navigate("bar")
                }
            }
        }
    }
    Component {
        id: clock
        Column {
            Caption {
                anchors.horizontalCenter: parent.horizontalCenter
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                fontSizeMode: Text.HorizontalFit
                minimumPixelSize: Tokens.fontPixelSize
                text: Preferences.displayTimeWithSeconds(root.now)
                font.pixelSize: Tokens.rowHeight
                font.bold: true
            }
            Caption {
                anchors.horizontalCenter: parent.horizontalCenter
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: Preferences.displayDate(root.now, Locale.LongFormat)
            }
        }
    }
    Component {
        id: media
        Column {
            spacing: Tokens.pillSpacing
            Row {
                width: parent.width
                spacing: Tokens.padding
                Image {
                    id: art
                    visible: status === Image.Ready
                    source: S.Media.thumbnailUrl
                    width: Tokens.rowHeight
                    height: width
                    fillMode: Image.PreserveAspectFit
                }
                Column {
                    width: parent.width - (art.visible ? art.width + Tokens.padding : 0)
                    Caption {
                        width: parent.width
                        text: S.Media.title || "Nothing playing"
                    }
                    Caption {
                        width: parent.width
                        text: S.Media.artist
                        color: Colors.textMuted
                    }
                }
            }
            Slider {
                width: parent.width
                to: Math.max(1, S.Media.duration)
                value: S.Media.position
                enabled: S.Media.duration > 0
                palette.highlight: Colors.accent
                onMoved: S.Media.seek(value)
            }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                Segment {
                    glyph: "\ue892"
                    hint: "Previous"
                    enabled: S.Media.canPrevious
                    onClicked: S.Media.previous()
                }
                Segment {
                    glyph: S.Media.playing ? "\ue769" : "\ue768"
                    hint: "Play or pause"
                    enabled: S.Media.canPlayPause
                    onClicked: S.Media.playPause()
                }
                Segment {
                    glyph: "\ue893"
                    hint: "Next"
                    enabled: S.Media.canNext
                    onClicked: S.Media.next()
                }
            }
        }
    }
    Component {
        id: levels
        Column {
            Component.onCompleted: Levels.dashboardQuietUntil = Levels.quietUntil(true)
            Component.onDestruction: Levels.dashboardQuietUntil = Levels.quietUntil(false)
            Caption {
                text: S.AudioOutput.available ? "Volume  " + S.AudioOutput.volume + "%" : "Audio unavailable"
            }
            Slider {
                width: parent.width
                enabled: S.AudioOutput.available
                palette.highlight: Colors.accent
                to: 100
                stepSize: 1
                value: S.AudioOutput.volume
                onMoved: S.AudioOutput.volume = value
            }
            Caption {
                text: S.ControlCenter.brightnessAvailable ? "Brightness  " + S.ControlCenter.brightness + "%" : "Brightness unavailable"
            }
            Slider {
                width: parent.width
                enabled: S.ControlCenter.brightnessAvailable
                palette.highlight: Colors.accent
                to: 100
                stepSize: 1
                value: S.ControlCenter.brightness
                onMoved: S.ControlCenter.setBrightness(value)
            }
        }
    }
    component Meter: Column {
        id: meter
        required property string label
        required property real percent
        Caption {
            text: parent.label + "   " + (parent.percent >= 0 ? Math.round(parent.percent) + "%" : "Unavailable")
        }
        Rectangle {
            width: parent.width
            height: Tokens.pillSpacing
            color: Colors.selection
            Rectangle {
                width: parent.width * Math.max(0, Math.min(100, meter.percent)) / 100
                Behavior on width {
                    NumberAnimation {
                        duration: Tokens.motionDuration
                        easing.type: Easing.OutCubic
                    }
                }
                height: parent.height
                color: Colors.accent
            }
        }
    }
    Component {
        id: usage
        Column {
            id: stats
            spacing: Tokens.padding
            S.Cpu {
                id: cpu
                interval: 2000
            }
            S.Memory {
                id: ram
                interval: 2000
            }
            S.Disks {
                id: disk
                interval: 2000
            }
            Meter {
                width: stats.width
                label: "CPU"
                percent: cpu.ready ? cpu.percent : -1
            }
            Meter {
                width: stats.width
                label: "RAM"
                percent: ram.ready ? ram.percent : -1
            }
            Meter {
                width: stats.width
                label: "System disk"
                percent: disk.ready ? (disk.primaryDisk.percent ?? -1) : -1
            }
        }
    }
    Component {
        id: system
        Column {
            id: specs
            spacing: Tokens.pillSpacing
            property string version: "Windows 11"
            property real boot: 0
            S.Process {
                running: true
                command: ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", "[Environment]::OSVersion.Version.ToString(); [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds() - [long]((Get-CimInstance Win32_OperatingSystem | ForEach-Object { (Get-Date) - $_.LastBootUpTime }).TotalMilliseconds)"]
                stdout: S.SplitParser {
                    onRead: line => {
                        if (line.includes("."))
                            specs.version = "Windows 11 (" + line + ")";
                        else if (Number(line) > 0)
                            specs.boot = Number(line);
                    }
                }
            }
            Caption {
                text: S.Shell.env("COMPUTERNAME") + "  /  " + specs.version
            }
            Caption {
                text: "Aeos  /  waku"
            }
            Caption {
                text: S.AppsService.ready ? S.AppsService.count + " installed apps" : "Loading apps..."
            }
            Caption {
                readonly property int minutes: specs.boot ? Math.max(0, Math.floor((root.now.getTime() - specs.boot) / 60000)) : 0
                text: specs.boot ? "Uptime  " + Math.floor(minutes / 60) + "h " + minutes % 60 + "m" : "Uptime unavailable"
            }
        }
    }
    Component {
        id: shortcuts
        GridLayout {
            columns: Math.max(1, Math.min(root.dashboard.shortcuts.length + 1, Math.floor(width / (Tokens.popupWidth / 3))))
            columnSpacing: Tokens.pillSpacing
            rowSpacing: Tokens.pillSpacing
            uniformCellWidths: true
            Repeater {
                model: root.dashboard.shortcuts
                delegate: Segment {
                    required property var modelData
                    Layout.fillWidth: true
                    Layout.minimumWidth: 0
                    text: modelData.name
                    onClicked: if (modelData.kind === "app")
                        S.AppsService.launch(modelData.target)
                    else
                        S.Shell.open(modelData.target)
                }
            }
            Segment {
                Layout.fillWidth: true
                text: "Edit shortcuts"
                onClicked: root.navigate("dashboard")
            }
        }
    }
}
