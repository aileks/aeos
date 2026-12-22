// 2000 ms is waku's Cpu widget default.
import QtQuick
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Ui

Caption {
    id: root
    height: Tokens.pillHeight
    leftPadding: Tokens.padding
    rightPadding: Tokens.padding
    readonly property S.Cpu source: S.Cpu {
        interval: 2000
    }
    text: "CPU " + (source.ready ? Math.round(source.percent) + "%" : "-")
    HoverHint {
        text: root.source.ready ? root.source.cores + " cores" + (root.source.frequency > 0 ? " at " + (root.source.frequency / 1000).toFixed(1) + " GHz" : "") : "CPU"
    }
}
