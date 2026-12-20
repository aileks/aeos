import QtQuick
import waku.services as S

Row {
    id: root
    property string playHint: S.Media.playing ? "Pause" : "Play"

    Segment {
        glyph: "\ue892"
        hint: "Previous"
        enabled: S.Media.canPrevious
        onClicked: S.Media.previous()
    }
    Segment {
        glyph: S.Media.playing ? "\ue769" : "\ue768"
        hint: root.playHint
        enabled: S.Media.canPlayPause
        onClicked: S.Media.playPause()
    }
    Segment {
        glyph: "\ue893"
        hint: "Next"
        enabled: S.Media.canNext
        onClicked: S.Media.next()
    }
}
