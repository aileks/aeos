pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku.services as S
import Aeos.Theme
import Aeos.Settings
import Aeos.Ui

Segment {
    id: root
    flat: true
    glyph: ""
    hint: "Quick settings"
    property bool preferred: false
    onClicked: popup.toggle()

    // Win+A opens quick settings on the preferred bar only.
    Connections {
        target: Surfaces
        function onToggle(name: string): void {
            if (name === "quick" && root.preferred)
                popup.toggle();
            else
                popup.close();
        }
    }

    component Heading: Caption {
        color: Colors.textMuted
        font.pixelSize: Tokens.smallFontPixelSize
    }

    BarPopup {
        id: popup
        anchor.item: root
        onOpened: Levels.brightnessQuietUntil = Levels.quietUntil(true)
        onClosed: Levels.brightnessQuietUntil = Levels.quietUntil(false)
        Flow {
            width: Tokens.popupWidth
            spacing: Tokens.pillSpacing
            Segment {
                visible: S.ControlCenter.available
                text: "Do Not Disturb"
                selected: S.ControlCenter.dndActive
                onClicked: S.ControlCenter.toggleDnd()
            }
            Segment {
                visible: S.ControlCenter.available
                text: "Dark mode"
                selected: S.ControlCenter.darkMode
                onClicked: S.ControlCenter.toggleTheme()
            }
            Segment {
                text: "Keep awake"
                hint: "Keep the PC from sleeping or turning off the screen"
                selected: KeepAwake.enabled
                onClicked: KeepAwake.enabled = !KeepAwake.enabled
            }
        }
        Heading {
            visible: S.ControlCenter.brightnessAvailable
            text: "Brightness " + S.ControlCenter.brightness + "%"
        }
        Slider {
            visible: S.ControlCenter.brightnessAvailable
            width: Tokens.popupWidth
            to: 100
            stepSize: 1
            value: S.ControlCenter.brightness
            palette.highlight: Colors.accent
            onMoved: S.ControlCenter.setBrightness(value)
        }
        Heading {
            visible: S.ControlCenter.powerModeAvailable
            text: "Power mode"
        }
        Flow {
            visible: S.ControlCenter.powerModeAvailable
            width: Tokens.popupWidth
            spacing: Tokens.pillSpacing
            Repeater {
                model: S.ControlCenter.powerModes
                delegate: Segment {
                    required property var modelData
                    text: modelData.name
                    selected: modelData.active === true || modelData.name === S.ControlCenter.powerModeName
                    onClicked: S.ControlCenter.setPowerMode(modelData.id)
                }
            }
        }
        Heading {
            visible: S.AudioOutput.available
            text: "Audio output"
        }
        Repeater {
            model: S.AudioOutput.available ? S.AudioOutput.devices : []
            delegate: Segment {
                required property var modelData
                width: Tokens.popupWidth
                flat: true
                alignment: Qt.AlignLeft
                text: modelData.name
                selected: modelData.id === S.AudioOutput.defaultDevice
                onClicked: S.AudioOutput.setDefaultDevice(modelData.id)
            }
        }
    }
}
