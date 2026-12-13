// Memory use, updated every 2 seconds (waku's Memory widget default).
import QtQuick
import waku.services as S
import Aeos.Ui

Segment {
    id: root
    readonly property S.Memory source: S.Memory {
        interval: 2000
    }
    function gigabytes(bytes: real): string {
        return (bytes / 1073741824).toFixed(1);
    }
    text: "RAM " + (source.ready ? Math.round(source.percent) + "%" : "-")
    hint: source.ready ? gigabytes(source.used) + " of " + gigabytes(source.total) + " GB in use" : "Memory"
}
