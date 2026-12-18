pragma Singleton
import QtQuick
import waku.services as S

/** One keep-awake switch for every bar, so every monitor's quick settings agree. */
QtObject {
    property bool enabled: false
    readonly property S.IdleInhibitor inhibitor: S.IdleInhibitor {
        enabled: KeepAwake.enabled
    }
}
