pragma ComponentBehavior: Bound
import QtQuick
import waku
import Aeos.Theme
import Aeos.Services
import Aeos.Ui
import "overview.js" as Overview
import "switcher.js" as Switcher

/**
 * Win+Tab: the focused monitor's nine workspaces with their windows. A click or Enter focuses a
 * window and goes to its workspace. A click on a workspace's empty part goes there. Dragging a
 * window onto another workspace moves it there. Left and Right step through windows, Up and Down
 * through workspace rows.
 */
ShellOverlay {
    id: root
    name: "overview"
    /**
     * The overlay has no screen while hidden, so size it for the primary one, with spacing around
     * it and room for the bar.
     */
    readonly property var shownScreen: screen ?? ScreenList.screens.find(entry => entry.primary)
    implicitWidth: (shownScreen?.width ?? Tokens.overlayWidth) - 4 * Tokens.spacing
    implicitHeight: (shownScreen?.height ?? Tokens.overlayHeight) - 4 * Tokens.spacing - Tokens.barHeight

    property var entries: []
    property int selected: -1
    property double lastFocused: 0
    property var dragged: null
    /** Monitor the overview shows, read when it opens. */
    property var monitor: null
    readonly property var workspaces: monitor?.workspaces ?? []
    readonly property int columns: 3

    onVisibleChanged: if (visible) {
        WorkspaceState.refresh();
        refresh();
    }

    function refresh(): void {
        monitor = WorkspaceState.monitorFor(WorkspaceState.current) ?? WorkspaceState.monitors[0] ?? null;
        entries = Overview.entries(workspaces, windowList.snapshot());
        const focused = entries.findIndex(entry => entry.window?.hwnd === lastFocused);
        selected = focused >= 0 ? focused : entries.findIndex(entry => entry.workspace === monitor?.active);
    }

    function choose(index: int): void {
        const entry = entries[index];
        if (!entry)
            return;
        if (entry.window) {
            hide();
            WorkspaceState.run(["show", String(entry.window.hwnd)]);
        } else {
            goTo(entry.workspace);
        }
    }

    function goTo(number: int): void {
        hide();
        if (monitor)
            WorkspaceState.run(["workspace", String(number), "--monitor", String(monitor.handle)]);
    }

    function move(entry: var, number: int): void {
        if (entry?.window && monitor && entry.workspace !== number)
            WorkspaceState.run(["send", String(entry.window.hwnd), String(number), "--monitor", String(monitor.handle)]);
    }

    Connections {
        target: WorkspaceState
        function onMonitorsChanged(): void {
            if (root.visible)
                root.refresh();
        }
    }

    WindowList {
        id: windowList
        window: cards.Window.window
        onFocused: hwnd => root.lastFocused = hwnd
    }

    Item {
        anchors.fill: parent
        focus: true
        Keys.onLeftPressed: root.selected = Switcher.step(root.selected, root.entries.length, -1)
        Keys.onRightPressed: root.selected = Switcher.step(root.selected, root.entries.length, 1)
        Keys.onUpPressed: root.selected = Overview.workspaceStep(root.entries, root.selected, -root.columns, root.workspaces.length)
        Keys.onDownPressed: root.selected = Overview.workspaceStep(root.entries, root.selected, root.columns, root.workspaces.length)
        Keys.onReturnPressed: root.choose(root.selected)
        Keys.onEnterPressed: root.choose(root.selected)
    }

    Caption {
        anchors.centerIn: parent
        visible: root.monitor === null
        text: WorkspaceState.error || "Workspaces aren't running."
        color: Colors.textMuted
    }

    Grid {
        id: cards
        anchors.fill: parent
        anchors.margins: Tokens.spacing
        columns: root.columns
        spacing: Tokens.spacing
        rows: Math.max(1, Math.ceil(root.workspaces.length / columns))
        opacity: reveal.progress
        transform: Reveal {
            id: reveal
            shown: root.visible
        }

        Repeater {
            model: root.workspaces
            delegate: Rectangle {
                id: card
                required property var modelData
                readonly property int number: modelData.number
                readonly property var own: root.entries.filter(entry => entry.workspace === number && entry.window)
                width: (cards.width - (root.columns - 1) * cards.spacing) / root.columns
                height: (cards.height - (cards.rows - 1) * cards.spacing) / cards.rows
                z: root.dragged?.workspace === number ? 1 : 0
                radius: Tokens.radius
                color: drop.containsDrag || cardHover.hovered ? Colors.hover : "transparent"
                border.color: number === root.monitor?.active ? Colors.accent : Colors.border
                readonly property bool emptySelected: root.entries[root.selected]?.workspace === number && !root.entries[root.selected]?.window

                HoverHandler {
                    id: cardHover
                    cursorShape: Qt.PointingHandCursor
                }
                TapHandler {
                    onTapped: root.goTo(card.number)
                }
                DropArea {
                    id: drop
                    anchors.fill: parent
                    keys: ["aeos-window"]
                    onDropped: root.move(root.dragged, card.number)
                }
                Caption {
                    id: label
                    anchors.top: parent.top
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.margins: Tokens.padding
                    height: Tokens.rowHeight
                    text: String(card.number)
                    color: card.emptySelected ? Colors.accent : Colors.textMuted
                }
                Grid {
                    id: tiles
                    anchors.top: label.bottom
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    anchors.margins: Tokens.padding
                    columns: Math.max(1, Math.ceil(Math.sqrt(card.own.length)))
                    rows: Math.max(1, Math.ceil(card.own.length / columns))
                    spacing: Tokens.pillSpacing

                    Repeater {
                        model: card.own
                        delegate: WindowTile {
                            id: tile
                            required property var modelData
                            // The Repeater passes a copy of the entry, so it is found by its window.
                            readonly property int entryIndex: root.entries.findIndex(entry => entry.window?.hwnd === modelData.window.hwnd)
                            openWindow: modelData.window
                            selected: entryIndex === root.selected
                            border.color: selected ? Colors.accent : tileHover.hovered ? Colors.textMuted : "transparent"
                            HoverHandler {
                                id: tileHover
                                cursorShape: Qt.PointingHandCursor
                            }
                            live: root.visible
                            width: (tiles.width - (tiles.columns - 1) * tiles.spacing) / tiles.columns
                            height: (tiles.height - (tiles.rows - 1) * tiles.spacing) / tiles.rows
                            z: dragger.active ? 1 : 0
                            Drag.active: dragger.active
                            Drag.keys: ["aeos-window"]
                            Drag.hotSpot.x: width / 2
                            Drag.hotSpot.y: height / 2

                            DragHandler {
                                id: dragger
                                onActiveChanged: {
                                    if (active) {
                                        root.dragged = tile.modelData;
                                        return;
                                    }
                                    tile.Drag.drop();
                                    root.dragged = null;
                                    tiles.forceLayout();
                                }
                            }
                            TapHandler {
                                // Takes the tap, so the workspace under it doesn't get it too.
                                gesturePolicy: TapHandler.ReleaseWithinBounds
                                onTapped: root.choose(tile.entryIndex)
                            }
                        }
                    }
                }
            }
        }
    }
}
