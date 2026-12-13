// The tiler's current layout. A click moves to the next layout until the shell reloads.
import QtQuick
import waku.services as S
import Aeos.Ui

Segment {
    visible: S.Tiling.enabled
    glyph: ""
    text: S.Tiling.currentLayout
    hint: "Tiling layout " + S.Tiling.currentLayout + (S.Tiling.active ? "" : " (paused)")
    opacity: S.Tiling.active ? 1 : 0.5
    onClicked: S.Tiling.cycleLayout(1)
}
