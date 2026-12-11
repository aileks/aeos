// aeos: one top bar per screen. Start waku with --config-home pointing at this folder.
import waku
import Aeos.Theme
import Aeos.Bar

ShellRoot {
    Panel {
        screens: ["all"]
        edge: Panel.Top
        thickness: Tokens.barHeight
        exclusive: true
        background: Tokens.barBackground
        content: BarSections {
            start: [
                BarWorkspaces {}
            ]
            end: [
                BarClock {}
            ]
        }
    }
}
