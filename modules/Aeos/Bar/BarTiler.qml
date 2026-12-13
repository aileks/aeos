import QtQuick
import waku.services as S
import Aeos.Ui
import "layouts.js" as Layouts

Segment {
    readonly property string layoutName: Layouts.layoutName(S.Tiling.currentLayout)
    visible: S.Tiling.enabled
    glyph: ""
    text: layoutName
    hint: S.Tiling.active ? "Tiling layout " + layoutName : "Tiling paused"
    opacity: S.Tiling.active ? 1 : 0.5
    onClicked: S.Tiling.cycleLayout(1)
}
