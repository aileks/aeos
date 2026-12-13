// The playing track. A click opens the artist, title and playback buttons.
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Ui

Segment {
    id: root
    visible: S.Media.available && S.Media.title !== ""
    glyph: S.Media.playing ? "" : ""
    text: S.Media.title
    hint: S.Media.artist ? S.Media.artist + " - " + S.Media.title : S.Media.title
    width: Math.min(implicitWidth, Tokens.popupWidth)
    onClicked: popup.toggle()

    BarPopup {
        id: popup
        anchor.item: root
        Caption {
            width: Tokens.popupWidth
            text: S.Media.title
        }
        Caption {
            width: Tokens.popupWidth
            visible: text !== ""
            text: S.Media.artist
            color: Colors.textMuted
        }
        Row {
            spacing: Tokens.pillSpacing
            Segment {
                glyph: ""
                hint: "Previous"
                enabled: S.Media.canPrevious
                onClicked: S.Media.previous()
            }
            Segment {
                glyph: S.Media.playing ? "" : ""
                hint: S.Media.playing ? "Pause" : "Play"
                enabled: S.Media.canPlayPause
                onClicked: S.Media.playPause()
            }
            Segment {
                glyph: ""
                hint: "Next"
                enabled: S.Media.canNext
                onClicked: S.Media.next()
            }
        }
    }
}
