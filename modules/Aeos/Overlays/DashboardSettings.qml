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
    function save(changes: var): bool {
        return Preferences.change("dashboard", changes);
    }

    Repeater {
        model: ["shown", "hidden"]
        delegate: ReorderGroup {
            required property string modelData
            width: Tokens.popupWidth
            title: modelData === "shown" ? "Home cards" : "Hidden"
            ids: root.dashboard.cards.filter(id => root.dashboard.hidden.includes(id) === (modelData === "hidden"))
            names: Settings.cardNames
            dragKey: "aeos-card"
            muted: modelData === "hidden"
            onMoved: (id, beforeId) => root.save(Settings.moveCard(root.dashboard, id, modelData, beforeId))
        }
    }
    Segment {
        text: "Restore card layout"
        onClicked: root.save({
            cards: Preferences.defaults.dashboard.cards,
            hidden: []
        })
    }
    SaveNotice {
        settings: ["dashboard.cards", "dashboard.hidden"]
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
                const saved = root.save({
                    shortcuts: root.shortcuts.concat({
                        kind: "app",
                        name: modelData.name,
                        target: modelData.id
                    })
                });
                if (saved)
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
            const saved = root.save({
                shortcuts: root.shortcuts.concat(link)
            });
            if (!saved)
                return;
            label.clear();
            address.clear();
        }
    }
    SaveNotice {
        settings: ["dashboard.shortcuts"]
    }
}
