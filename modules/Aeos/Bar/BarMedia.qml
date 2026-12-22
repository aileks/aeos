import QtQuick
import waku.services as S
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui

Segment {
    id: root
    flat: true
    visible: S.Media.available && S.Media.title !== ""
    glyph: S.Media.playing ? "" : ""
    text: S.Media.title
    Accessible.name: S.Media.artist ? S.Media.artist + " - " + S.Media.title : S.Media.title
    scrollsText: Preferences.current.bar.mediaScroll === "always" || hovered
    width: Math.min(implicitWidth, Tokens.barTextMaxWidth)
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
        PlaybackControls {
            spacing: Tokens.pillSpacing
        }
    }
}
