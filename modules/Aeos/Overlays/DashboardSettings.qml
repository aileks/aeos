pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Settings
import Aeos.Ui
import Aeos.Theme
import "../Settings/settings.js" as Settings

Column {
    id: root
    spacing: Tokens.pillSpacing
    readonly property var dashboard: Preferences.current.dashboard
    readonly property var shortcuts: dashboard.shortcuts
    function save(changes: var): void {
        Preferences.change("dashboard", changes);
    }

    Caption {
        text: "Home cards"
        color: Colors.accent
    }
    Repeater {
        model: root.dashboard.cards
        delegate: Row {
            id: card
            required property string modelData
            required property int index
            readonly property bool hidden: root.dashboard.hidden.includes(modelData)
            spacing: Tokens.pillSpacing
            Caption {
                width: Tokens.popupWidth / 2
                height: Tokens.pillHeight
                text: Settings.cardNames[card.modelData]
            }
            Segment {
                text: card.hidden ? "Off" : "On"
                selected: !card.hidden
                onClicked: root.save({
                    hidden: card.hidden ? root.dashboard.hidden.filter(id => id !== card.modelData) : root.dashboard.hidden.concat(card.modelData)
                })
            }
            Repeater {
                model: [-1, 1]
                delegate: Segment {
                    required property int modelData
                    glyph: modelData < 0 ? "\ue70e" : "\ue70d"
                    hint: modelData < 0 ? "Move up" : "Move down"
                    enabled: modelData < 0 ? card.index > 0 : card.index + 1 < root.dashboard.cards.length
                    onClicked: root.save({
                        cards: Settings.shiftCard(root.dashboard.cards, card.modelData, modelData)
                    })
                }
            }
        }
    }
    Segment {
        text: "Restore card layout"
        onClicked: root.save({
            cards: Preferences.defaults.dashboard.cards,
            hidden: []
        })
    }
    Caption {
        text: "Shortcuts"
        topPadding: Tokens.spacing
        color: Colors.accent
    }
    Repeater {
        model: root.shortcuts
        delegate: Row {
            id: shortcut
            required property var modelData
            required property int index
            Caption {
                width: Tokens.popupWidth
                height: Tokens.pillHeight
                text: shortcut.modelData.name
            }
            Segment {
                text: "Remove"
                onClicked: root.save({
                    shortcuts: root.shortcuts.filter((_, i) => i !== shortcut.index)
                })
            }
        }
    }
    EntryField {
        id: search
        width: Tokens.popupWidth
        placeholderText: "Search installed apps"
    }
    Repeater {
        model: search.text.trim() && S.AppsService.ready ? S.AppsService.search(search.text).slice(0, 5) : []
        delegate: Segment {
            required property var modelData
            text: "Add " + modelData.name
            width: Tokens.popupWidth
            flat: true
            alignment: Qt.AlignLeft
            onClicked: {
                root.save({
                    shortcuts: root.shortcuts.concat({
                        kind: "app",
                        name: modelData.name,
                        target: modelData.id
                    })
                });
                search.clear();
            }
        }
    }
    EntryField {
        id: label
        width: Tokens.popupWidth
        placeholderText: "Link name"
    }
    EntryField {
        id: address
        width: Tokens.popupWidth
        placeholderText: "https://example.com"
    }
    Segment {
        readonly property var link: ({
                kind: "link",
                name: label.text.trim(),
                target: address.text.trim()
            })
        text: "Add link"
        enabled: Settings.validShortcut(link)
        onClicked: {
            root.save({
                shortcuts: root.shortcuts.concat(link)
            });
            label.clear();
            address.clear();
        }
    }
}
