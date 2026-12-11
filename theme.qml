// The look of what waku draws itself (the error pill of a failed reload, tooltips, waku's
// PopupWindow), filled from aeos's tokens. aeos components read Tokens, never waku's Theme.
import waku
import Aeos.Theme

ThemeSpec {
    text: Tokens.text
    surface: Tokens.barBackground
    accent: Tokens.accent
    warn: Tokens.error
    good: Tokens.success
    caution: Tokens.warning
    popupSurface: Tokens.popupBackground
    popupBorder: Tokens.border
    fontFamily: Tokens.fontFamily
    fontSize: Tokens.fontPixelSize
    smallFontSize: Tokens.smallFontPixelSize
    pillHeight: Tokens.pillHeight
    radius: Tokens.radius
    padding: Tokens.padding
    spacing: Tokens.spacing
}
