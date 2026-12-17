pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Settings
import Aeos.Services
import Aeos.Theme
import Aeos.Ui
import "launcher.js" as Launcher
import "calculator.js" as Calculator

ShellOverlay {
    id: root
    name: "launcher"
    readonly property var run: Launcher.parseRun(query.text)
    S.ClipboardText {
        id: clipboard
    }
    readonly property var entries: {
        if (run)
            return [
                {
                    name: run.command ? (run.terminal ? "Run in Windows Terminal: " : "Run: ") + run.command : (run.terminal ? "Type a command to run in Windows Terminal" : "Type a command to run"),
                    glyph: ""
                }
            ];
        const apps = S.AppsService.ready ? S.AppsService.search(query.text) : [];
        const matches = Launcher.entries(apps.concat(Launcher.extras(SteamGames.games.concat(MissedApps.apps), apps, query.text)), query.text);
        const result = Calculator.calculate(query.text);
        return result === null ? matches : [
            {
                name: "= " + result + "    Enter to copy",
                glyph: "\ue8ef",
                result: result
            }
        ].concat(matches);
    }

    S.Process {
        id: elevatedShortcut
        elevated: true
    }

    function runAsAdmin(index: int): void {
        const entry = entries[index];
        if (!Launcher.canRunAsAdmin(entry))
            return;
        if (entry.id) {
            if (S.AppsService.launchAsAdmin(entry.id))
                hide();
        } else {
            elevatedShortcut.command = [entry.target];
            elevatedShortcut.startDetached();
            hide();
        }
    }

    function launch(index: int): void {
        const entry = entries[index];
        if (!entry)
            return;
        if (run) {
            if (run.command && (run.terminal ? S.Shell.start("wt", ["cmd", "/k", run.command]) : S.Shell.command(run.command)))
                hide();
        } else if (entry.result !== undefined) {
            clipboard.text = entry.result;
            hide();
        } else if (entry.surface) {
            hide();
            Surfaces.toggle(entry.surface);
        } else if (entry.power) {
            S.ControlCenter.requestAction(entry.power);
            if (!S.ControlCenter.pendingAction)
                hide();
        } else if (entry.target) {
            S.Shell.open(entry.target);
            hide();
        } else if (S.AppsService.launch(entry.id)) {
            hide();
        }
    }
    onShown: {
        MissedApps.refresh();
        query.clear();
        results.currentIndex = 0;
        query.forceActiveFocus();
    }
    onVisibleChanged: if (!visible)
        S.ControlCenter.cancelAction()
    Rectangle {
        anchors.fill: parent
        color: "transparent"
        border.color: Colors.border
        radius: Tokens.radius
    }
    Item {
        anchors.fill: parent
        anchors.margins: Tokens.spacing
        opacity: reveal.progress
        transform: Reveal {
            id: reveal
            shown: root.visible
        }
        Rectangle {
            id: field
            width: parent.width
            height: Tokens.barHeight
            color: Colors.selection
            radius: Tokens.controlRadius
            TextInput {
                id: query
                anchors.fill: parent
                anchors.leftMargin: Tokens.padding
                anchors.rightMargin: Tokens.padding
                color: Colors.text
                selectionColor: Colors.accent
                selectedTextColor: Colors.textOnAccent
                font.family: Tokens.fontFamily
                font.pixelSize: Tokens.fontPixelSize
                verticalAlignment: TextInput.AlignVCenter
                clip: true
                focus: true
                onTextChanged: {
                    results.currentIndex = 0;
                    S.ControlCenter.cancelAction();
                }
                onAccepted: root.launch(results.currentIndex)
                Keys.onPressed: event => {
                    if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && (event.modifiers & ~Qt.KeypadModifier) === (Qt.ControlModifier | Qt.ShiftModifier)) {
                        event.accepted = true;
                        if (!event.isAutoRepeat)
                            root.runAsAdmin(results.currentIndex);
                        return;
                    }
                    if (event.modifiers !== Qt.ControlModifier)
                        return;
                    if (event.key === Qt.Key_N)
                        results.incrementCurrentIndex();
                    else if (event.key === Qt.Key_P)
                        results.decrementCurrentIndex();
                    else if (event.key === Qt.Key_G)
                        root.hide();
                    else
                        return;
                    event.accepted = true;
                }
                Keys.onDownPressed: results.incrementCurrentIndex()
                Keys.onUpPressed: results.decrementCurrentIndex()
                Caption {
                    anchors.fill: parent
                    color: Colors.textMuted
                    visible: !query.text
                    text: "Search, calculate, or start with > to run a command"
                }
            }
        }
        ListView {
            id: results
            highlightMoveDuration: Tokens.motionDuration
            anchors.top: field.bottom
            anchors.topMargin: Tokens.spacing
            anchors.bottom: parent.bottom
            width: parent.width
            clip: true
            model: root.entries
            Caption {
                visible: results.count === 0
                text: S.AppsService.ready ? "No matches" : "Loading apps..."
                color: Colors.textMuted
            }
            delegate: Row {
                id: resultRow
                required property var modelData
                required property int index
                width: results.width
                height: Tokens.rowHeight
                spacing: Tokens.pillSpacing
                HoverHandler {
                    id: hover
                }
                Segment {
                    width: resultRow.width - (admin.visible ? admin.width + resultRow.spacing : 0)
                    height: resultRow.height
                    flat: true
                    alignment: Qt.AlignLeft
                    text: (resultRow.modelData.power && S.ControlCenter.pendingAction === resultRow.modelData.power ? "Confirm " : "") + resultRow.modelData.name
                    image: resultRow.modelData.icon ?? ""
                    glyph: resultRow.modelData.glyph ?? ""
                    selected: resultRow.ListView.isCurrentItem
                    onClicked: root.launch(resultRow.index)
                }
                Segment {
                    id: admin
                    anchors.verticalCenter: parent.verticalCenter
                    visible: (resultRow.ListView.isCurrentItem || hover.hovered) && Launcher.canRunAsAdmin(resultRow.modelData)
                    text: "Run as admin"
                    hint: "Run as admin with Ctrl+Shift+Enter"
                    onClicked: root.runAsAdmin(resultRow.index)
                }
            }
        }
    }
}
