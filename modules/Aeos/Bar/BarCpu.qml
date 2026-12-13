// CPU use, updated every 2 seconds (waku's Cpu widget default).
import QtQuick
import waku.services as S
import Aeos.Ui

Segment {
    id: root
    readonly property S.Cpu source: S.Cpu {
        interval: 2000
    }
    text: "CPU " + (source.ready ? Math.round(source.percent) + "%" : "-")
    hint: source.ready ? source.cores + " cores" + (source.frequency > 0 ? " at " + (source.frequency / 1000).toFixed(1) + " GHz" : "") : "CPU"
}
