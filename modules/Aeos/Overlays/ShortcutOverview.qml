pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui
import "../Settings/bindings.js" as Bindings

/** Every shortcut in use, with a search. Settings > Keys changes them. */
ShellOverlay {
    id: root
    name: "shortcuts"
    required property HotkeyStatus hotkeys
    implicitHeight: Math.min(1.5 * Tokens.overlayHeight, (shownScreen?.height ?? Tokens.overlayHeight) - 4 * Tokens.spacing - Tokens.barHeight)
    readonly property var actions: Bindings.withNames(hotkeys.actions, Preferences.current?.shellActions ?? {})
    readonly property var rows: Bindings.overview(actions, hotkeys.extras, search.text)

    onShown: {
        hotkeys.check();
        search.clear();
        list.positionViewAtBeginning();
        contentItem.Window.window?.requestActivate();
        search.forceActiveFocus();
    }

    function scroll(distance: real): void {
        list.contentY = Math.max(0, Math.min(list.contentHeight - list.height, list.contentY + distance));
    }

    Item {
        anchors.fill: parent
        anchors.margins: Tokens.spacing
        opacity: reveal.progress
        transform: Reveal {
            id: reveal
            shown: root.visible
        }
        EntryField {
            id: search
            width: parent.width
            height: Tokens.barHeight
            placeholderText: "Search shortcuts"
            onTextChanged: list.positionViewAtBeginning()
            Keys.onDownPressed: root.scroll(Tokens.rowHeight)
            Keys.onUpPressed: root.scroll(-Tokens.rowHeight)
            Keys.onPressed: event => {
                if (event.key !== Qt.Key_PageDown && event.key !== Qt.Key_PageUp)
                    return;
                root.scroll(event.key === Qt.Key_PageDown ? list.height : -list.height);
                event.accepted = true;
            }
        }
        ListView {
            id: list
            anchors.top: search.bottom
            anchors.topMargin: Tokens.spacing
            anchors.bottom: recovery.top
            anchors.bottomMargin: Tokens.spacing
            width: parent.width
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {}
            model: root.rows
            Caption {
                visible: list.count === 0
                color: Colors.textMuted
                text: root.actions.length > 0 ? "No matches" : root.hotkeys.checked ? "The agent lists shortcuts once it is running." : "Loading..."
            }
            delegate: Item {
                id: shortcut
                required property var modelData
                width: list.width - Tokens.spacing
                height: Tokens.rowHeight
                Caption {
                    anchors.left: parent.left
                    anchors.right: keys.left
                    anchors.rightMargin: Tokens.spacing
                    anchors.verticalCenter: parent.verticalCenter
                    text: shortcut.modelData.heading ?? shortcut.modelData.name
                    font.bold: !!shortcut.modelData.heading
                }
                Row {
                    id: keys
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: Tokens.pillSpacing
                    Repeater {
                        model: shortcut.modelData.keys ?? []
                        delegate: Rectangle {
                            id: keyCap
                            required property string modelData
                            width: Math.max(height, keyName.implicitWidth + 2 * Tokens.padding)
                            height: Tokens.pillHeight
                            radius: Tokens.controlRadius
                            color: Colors.bar
                            border.color: Colors.border
                            Caption {
                                id: keyName
                                anchors.centerIn: parent
                                text: keyCap.modelData
                            }
                        }
                    }
                }
            }
        }
        Caption {
            id: recovery
            anchors.bottom: parent.bottom
            width: parent.width
            color: Colors.textMuted
            text: "Win+Ctrl+Alt+Backspace disables shortcuts until your next sign-in."
        }
    }
}
