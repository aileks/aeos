/** Maps Aeos colors and sizes to waku's own controls. */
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
