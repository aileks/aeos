pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import Aeos.Services
import Aeos.Theme
import Aeos.Ui
import "../Services/updates.js" as Schedule

/** What changed in the available update or the installed build. Scrolls when it's taller than `maximumHeight`. */
Flickable {
    id: root
    property real maximumHeight: Tokens.overlayHeight
    implicitHeight: Math.min(lines.implicitHeight, maximumHeight)
    contentHeight: lines.implicitHeight
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ScrollBar {}
    Column {
        id: lines
        width: root.width - Tokens.spacing
        spacing: Tokens.pillSpacing
        Caption {
            visible: text !== ""
            width: parent.width
            wrapMode: Text.Wrap
            color: Colors.textMuted
            text: !Updates.hasNotes ? "Loading..." : Updates.notesProblem ? "Couldn't load the release notes." : Updates.notes ? "" : "No release notes."
        }
        Repeater {
            model: Schedule.noteLines(Updates.notes)
            delegate: Caption {
                required property var modelData
                width: lines.width
                wrapMode: Text.Wrap
                font.bold: modelData.heading
                topPadding: modelData.heading ? Tokens.pillSpacing : 0
                text: modelData.text
            }
        }
    }
}
