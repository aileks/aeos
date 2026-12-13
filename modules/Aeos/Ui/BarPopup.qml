import waku
import Aeos.Theme

PopupWindow {
    id: popup
    padding: Tokens.padding
    spacing: Tokens.spacing
    contentItem.transform: Reveal {
        shown: popup.visible
    }
}
