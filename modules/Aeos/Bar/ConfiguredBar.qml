pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Settings
import Aeos.Ui
import "../Settings/settings.js" as Settings

BarSections {
    id: root
    property Item bellButton
    /** Whether key-opened popups, such as quick settings, open on this bar. */
    property bool preferred: false
    signal bellClicked
    readonly property var layout: Preferences.current.bar
    readonly property var registry: ({
            tasks: tasks,
            central: central,
            launcher: launcher,
            workspaces: desktops,
            apps: apps,
            tray: tray,
            volume: volume,
            network: network,
            bluetooth: bluetooth,
            battery: battery,
            quick: quick,
            clock: clock,
            notifications: bell,
            power: power,
            media: media,
            title: title,
            cpu: cpu,
            memory: memory,
            tiler: tiler,
            weather: weather
        })

    component Widgets: Repeater {
        required property var widgets
        model: Settings.widgets(widgets, root.layout.disabled)
        delegate: Item {
            id: slot
            required property string modelData
            width: (widget.item as Item)?.visible ? widget.width : 0
            height: widget.height
            Loader {
                id: widget
                sourceComponent: root.registry[slot.modelData]
            }
        }
    }
    start: [
        Widgets {
            widgets: root.layout.start
        }
    ]
    center: [
        Widgets {
            widgets: root.layout.center
        }
    ]
    end: [
        Widgets {
            widgets: root.layout.end
        }
    ]

    component SurfaceButton: Segment {
        required property string surface
        flat: true
        hint: Settings.widgetNames[surface]
        onClicked: Surfaces.toggle(surface)
    }
    Component {
        id: tasks
        SurfaceButton {
            surface: "tasks"
            glyph: "\ue73e"
        }
    }
    Component {
        id: central
        SurfaceButton {
            surface: "central"
            glyph: "\ue80f"
        }
    }
    Component {
        id: launcher
        SurfaceButton {
            surface: "launcher"
            glyph: "\ue721"
        }
    }
    Component {
        id: desktops
        BarWorkspaces {}
    }
    Component {
        id: apps
        BarApps {}
    }
    Component {
        id: tray
        BarTray {}
    }
    Component {
        id: volume
        BarVolume {}
    }
    Component {
        id: network
        BarNetwork {}
    }
    Component {
        id: bluetooth
        BarBluetooth {}
    }
    Component {
        id: battery
        Segment {
            flat: true
            property S.Battery source: S.Battery {}
            visible: source.available
            glyph: source.charging ? "\ue945" : "\ue850"
            text: source.percent + "%"
            hint: source.charging ? "Charging" : "Battery"
            onClicked: S.Shell.open("ms-settings:powersleep")
        }
    }
    Component {
        id: quick
        BarQuick {
            preferred: root.preferred
        }
    }
    Component {
        id: media
        BarMedia {}
    }
    Component {
        id: title
        BarTitle {}
    }
    Component {
        id: cpu
        BarCpu {}
    }
    Component {
        id: memory
        BarMemory {}
    }
    Component {
        id: tiler
        BarTiler {}
    }
    Component {
        id: weather
        BarWeather {}
    }
    Component {
        id: clock
        BarClock {}
    }
    Component {
        id: bell
        Segment {
            id: button
            flat: true
            Component.onCompleted: root.bellButton = button
            glyph: S.Notifications.unread ? "\ued0c" : "\ue91c"
            hint: S.Notifications.available ? "Notifications" : "Notification access unavailable"
            onClicked: root.bellClicked()
        }
    }
    Component {
        id: power
        SurfaceButton {
            surface: "power"
            glyph: "\ue7e8"
        }
    }
}
