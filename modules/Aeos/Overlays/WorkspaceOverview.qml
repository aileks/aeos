pragma ComponentBehavior: Bound
import QtQuick
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Settings
import Aeos.Ui
import "overview.js" as Overview
import "switcher.js" as Switcher

// Win+Tab: every workspace with its windows. A click or Enter focuses a window and goes to its
// workspace, a click on the empty part of a workspace goes there, and dragging a window onto
// another workspace moves it there. Left and Right step through windows, Up and Down through rows
// of workspaces.
ShellOverlay {
    id: root
    name: "overview"
    // Moving a window focuses it, which would otherwise close the overview.
    dismissOnBlur: !moving
    // The overlay has no screen while hidden, so size it for the primary one. It leaves a spacing
    // around it and room for the bar.
    readonly property var shownScreen: screen ?? ScreenList.screens.find(entry => entry.primary)
    implicitWidth: (shownScreen?.width ?? Tokens.overlayWidth) - 4 * Tokens.spacing
    implicitHeight: (shownScreen?.height ?? Tokens.overlayHeight) - 4 * Tokens.spacing - Tokens.barHeight

    property var entries: []
    property int selected: -1
    property double lastFocused: 0
    property var dragged: null
    property bool moving: false
    property int returnTo: 0
    readonly property int desktopCount: S.VirtualDesktops.desktops.length
    readonly property int columns: Math.max(1, Math.ceil(Math.sqrt(desktopCount)))
    readonly property string wakuc: S.Shell.env("LOCALAPPDATA") + "/Microsoft/WindowsApps/wakuc.exe"

    onVisibleChanged: if (visible)
        refresh()

    function refresh(): void {
        S.VirtualDesktops.refresh();
        entries = Overview.entries(S.VirtualDesktops.desktops, windowList.snapshot());
        const focused = entries.findIndex(entry => entry.window?.hwnd === lastFocused);
        selected = focused >= 0 ? focused : entries.findIndex(entry => entry.desktop === S.VirtualDesktops.current);
    }

    function choose(index: int): void {
        const entry = entries[index];
        if (!entry)
            return;
        hide();
        if (entry.desktop !== S.VirtualDesktops.current)
            S.VirtualDesktops.switchTo(entry.desktop);
        if (entry.window)
            S.WindowControl.activate(entry.window.hwnd);
    }

    function goTo(desktop: int): void {
        hide();
        if (desktop !== S.VirtualDesktops.current)
            S.VirtualDesktops.switchTo(desktop);
    }

    // wakuc moves only the focused window, so focus it first, on its own workspace, and come
    // back afterward. Those switches happen at once, without Windows' sliding animation.
    function move(entry: var, desktop: int): void {
        if (!entry?.window || entry.desktop === desktop || moving)
            return;
        moving = true;
        S.VirtualDesktops.animate = false;
        returnTo = S.VirtualDesktops.current;
        if (entry.desktop !== returnTo)
            S.VirtualDesktops.switchTo(entry.desktop);
        if (!S.WindowControl.activate(entry.window.hwnd)) {
            finishMove();
            return;
        }
        mover.command = [wakuc, "--config-home", Preferences.configHome, "desktop", "move", String(desktop + 1)];
        mover.running = true;
    }

    function finishMove(): void {
        // current follows a switch only after a short delay, so read it again.
        S.VirtualDesktops.refresh();
        if (S.VirtualDesktops.current !== returnTo)
            S.VirtualDesktops.switchTo(returnTo);
        S.VirtualDesktops.animate = true;
        moving = false;
        refresh();
    }

    S.Process {
        id: mover
        onExited: root.finishMove()
    }

    WindowList {
        id: windowList
        window: desktops.Window.window
        onFocused: hwnd => root.lastFocused = hwnd
    }

    Item {
        anchors.fill: parent
        focus: true
        Keys.onLeftPressed: root.selected = Switcher.step(root.selected, root.entries.length, -1)
        Keys.onRightPressed: root.selected = Switcher.step(root.selected, root.entries.length, 1)
        Keys.onUpPressed: root.selected = Overview.desktopStep(root.entries, root.selected, -root.columns, root.desktopCount)
        Keys.onDownPressed: root.selected = Overview.desktopStep(root.entries, root.selected, root.columns, root.desktopCount)
        Keys.onReturnPressed: root.choose(root.selected)
        Keys.onEnterPressed: root.choose(root.selected)
    }

    Grid {
        id: desktops
        anchors.fill: parent
        anchors.margins: Tokens.spacing
        columns: root.columns
        spacing: Tokens.spacing
        rows: Math.max(1, Math.ceil(root.desktopCount / columns))
        opacity: reveal.progress
        transform: Reveal {
            id: reveal
            shown: root.visible
        }

        Repeater {
            model: S.VirtualDesktops.desktops
            delegate: Rectangle {
                id: card
                required property var modelData
                required property int index
                readonly property var own: root.entries.filter(entry => entry.desktop === index && entry.window)
                width: (desktops.width - (root.columns - 1) * desktops.spacing) / root.columns
                height: (desktops.height - (desktops.rows - 1) * desktops.spacing) / desktops.rows
                // The card holding a dragged window draws above the others.
                z: root.dragged?.desktop === index ? 1 : 0
                radius: Tokens.radius
                color: drop.containsDrag ? Colors.hover : "transparent"
                border.color: index === S.VirtualDesktops.current ? Colors.accent : Colors.border
                readonly property bool emptySelected: root.entries[root.selected]?.desktop === index && !root.entries[root.selected]?.window

                TapHandler {
                    onTapped: root.goTo(card.index)
                }
                DropArea {
                    id: drop
                    anchors.fill: parent
                    keys: ["aeos-window"]
                    onDropped: root.move(root.dragged, card.index)
                }
                Caption {
                    id: label
                    anchors.top: parent.top
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.margins: Tokens.padding
                    height: Tokens.rowHeight
                    text: card.modelData.label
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
                            openWindow: modelData.window
                            selected: root.entries.indexOf(modelData) === root.selected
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
                                // Takes the tap, so the workspace under it doesn't also get it.
                                gesturePolicy: TapHandler.ReleaseWithinBounds
                                onTapped: root.choose(root.entries.indexOf(tile.modelData))
                            }
                        }
                    }
                }
            }
        }
    }
}
