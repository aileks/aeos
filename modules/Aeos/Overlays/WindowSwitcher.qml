pragma ComponentBehavior: Bound
import QtQuick
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Ui
import Aeos.Services
import "switcher.js" as Switcher

/** The agent handles Alt+Tab so the switcher can leave keyboard focus with the app. */
ShellOverlay {
    id: root
    name: "switcher"
    keyboardFocus: WlrKeyboardFocus.None
    dismissOnEscape: false
    dismissOnBlur: false
    readonly property int tileWidth: Tokens.popupWidth * 2 / 3
    readonly property int thumbnailHeight: tileWidth * 9 / 16
    readonly property int screenWidth: shownScreen?.width ?? Tokens.overlayWidth
    implicitWidth: Math.min(windows.length * (tileWidth + Tokens.spacing) + Tokens.spacing, screenWidth - 2 * Tokens.spacing)
    implicitHeight: thumbnailHeight + Tokens.rowHeight + 3 * Tokens.spacing

    property var history: []
    property var windows: []
    property int selected: -1

    function step(name: string): void {
        if (name === "cancel")
            hide();
        else if (name === "commit")
            choose(selected);
        else if (visible)
            selected = Switcher.step(selected, windows.length, name === "previous" ? -1 : 1);
        else
            open(name === "previous" ? -1 : 1);
    }

    function open(delta: int): void {
        windows = Switcher.order(history, Switcher.merge(tracked.snapshot(), WorkspaceState.windows()));
        if (windows.length === 0)
            return;
        // First window usually has the focus, so Alt+Tab starts on the one before it.
        const focused = WorkspaceState.isAway(windows[0].hwnd) ? -1 : 0;
        selected = delta > 0 ? Switcher.step(focused, windows.length, 1) : windows.length - 1;
        show();
    }

    /** The agent also switches workspaces if the window is hidden. Releasing Alt after a click does nothing. */
    function choose(index: int): void {
        const target = visible ? windows[index] : undefined;
        hide();
        if (!target)
            return;
        if (WorkspaceState.isHidden(target.hwnd))
            WorkspaceState.run(["show", String(target.hwnd)]);
        else
            S.WindowControl.activate(target.hwnd);
    }

    function focusedWindow(): var {
        return tracked.focusedWindow();
    }

    WindowList {
        id: tracked
        window: tiles.Window.window
        onFocused: hwnd => root.history = Switcher.remember(root.history, hwnd)
    }

    ListView {
        id: tiles
        anchors.fill: parent
        anchors.margins: Tokens.spacing
        orientation: ListView.Horizontal
        spacing: Tokens.spacing
        interactive: false
        model: root.windows
        currentIndex: root.selected
        highlightMoveDuration: Tokens.motionDuration
        opacity: reveal.progress
        transform: Reveal {
            id: reveal
            shown: root.visible
        }
        delegate: WindowTile {
            id: tile
            required property var modelData
            required property int index
            openWindow: modelData
            selected: index === root.selected
            live: root.visible
            width: root.tileWidth
            height: tiles.height
            TapHandler {
                onTapped: root.choose(tile.index)
            }
        }
    }
}
