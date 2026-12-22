// 2000 ms is waku's Memory widget default.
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
    readonly property S.Memory source: S.Memory {
        interval: 2000
    }
    function gigabytes(bytes: real): string {
        return (bytes / 1073741824).toFixed(1);
    }
    text: "RAM " + (source.ready ? Math.round(source.percent) + "%" : "-")
    HoverHint {
        text: root.source.ready ? root.gigabytes(root.source.used) + " of " + root.gigabytes(root.source.total) + " GB in use" : "Memory"
    }
}
