// The look of what waku draws itself (the error pill of a failed reload, tooltips, waku's
// PopupWindow), filled from aeos's Colors and Tokens. aeos components never read waku's Theme.
import waku
import Aeos.Theme

ThemeSpec {
    text: Colors.text
    surface: Colors.bar
    accent: Colors.accent
    warn: Colors.error
    good: Colors.success
    caution: Colors.warning
    popupSurface: Colors.surface
    popupBorder: Colors.border
    popupRadius: Tokens.radius
    popupFadeMs: Tokens.motionDuration
    fontFamily: Tokens.fontFamily
    fontSize: Tokens.fontPixelSize
    smallFontSize: Tokens.smallFontPixelSize
    pillHeight: Tokens.pillHeight
    radius: Tokens.controlRadius
    padding: Tokens.padding
    spacing: Tokens.spacing
}
