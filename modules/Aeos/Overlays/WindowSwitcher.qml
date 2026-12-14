pragma ComponentBehavior: Bound
import QtQuick
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Ui
import Aeos.Services
import "switcher.js" as Switcher

// Alt+Tab. The agent's keyboard hook sends next and previous while Alt is held, commit when Alt is
// released, and cancel on Esc, so the switcher never takes keyboard focus.
ShellOverlay {
    id: root
    name: "switcher"
    keyboardFocus: WlrKeyboardFocus.None
    dismissOnEscape: false
    dismissOnBlur: false
    // Two thirds of a popup wide, with a 16:9 thumbnail.
    readonly property int tileWidth: Tokens.popupWidth * 2 / 3
    readonly property int thumbnailHeight: tileWidth * 9 / 16
    // The overlay has no screen while hidden, so size it for the primary one.
    readonly property int screenWidth: (screen ?? ScreenList.screens.find(entry => entry.primary))?.width ?? Tokens.overlayWidth
    implicitWidth: Math.min(windows.length * (tileWidth + Tokens.spacing) + Tokens.spacing, screenWidth - 2 * Tokens.spacing)
    implicitHeight: thumbnailHeight + Tokens.rowHeight + 3 * Tokens.spacing

    property var history: []
    property var windows: []
    property int selected: -1

    function step(name: string): void {
        if (name === "cancel")
            hide();
        else if (name === "commit")
            commit();
        else if (visible)
            selected = Switcher.step(selected, windows.length, name === "previous" ? -1 : 1);
        else
            open(name === "previous" ? -1 : 1);
    }

    function open(delta: int): void {
        windows = Switcher.order(history, Switcher.merge(tracked.snapshot(), WorkspaceState.windows()));
        if (windows.length === 0)
            return;
        // The first window is the focused one, so Alt+Tab starts on the one before it.
        selected = delta > 0 ? Switcher.step(0, windows.length, 1) : windows.length - 1;
        show();
    }

    // A window on a hidden workspace brings its workspace along. The agent shows it and gives it
    // the focus.
    function commit(): void {
        const target = visible ? windows[selected] : undefined;
        hide();
        if (!target)
            return;
        const place = WorkspaceState.locate(target.hwnd);
        if (place && !place.shown)
            WorkspaceState.run(["show", String(target.hwnd)]);
        else
            S.WindowControl.activate(target.hwnd);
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
            required property var modelData
            required property int index
            openWindow: modelData
            selected: index === root.selected
            live: root.visible
            width: root.tileWidth
            height: tiles.height
        }
    }
}
