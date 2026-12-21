pragma Singleton
import QtQuick
import waku.services as S

QtObject {
    property bool enabled: false
    readonly property S.IdleInhibitor inhibitor: S.IdleInhibitor {
        enabled: KeepAwake.enabled
    }
}
