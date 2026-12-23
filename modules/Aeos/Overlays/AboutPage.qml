pragma ComponentBehavior: Bound
import QtQuick
import waku.services as S
import Aeos.Theme
import Aeos.Ui
import "credits.js" as Credits

Column {
    id: root
    spacing: Tokens.pillSpacing

    component Link: Segment {
        required property string url
        visible: url !== ""
        hint: url
        onClicked: S.Shell.open(url)
    }
    component Credit: Row {
        property alias name: label.text
        spacing: Tokens.pillSpacing
        Caption {
            id: label
            width: Tokens.popupWidth / 3
            height: Tokens.pillHeight
        }
    }

    SectionTitle {
        text: "Aeos"
    }
    Row {
        spacing: Tokens.pillSpacing
        Link {
            text: "GitHub"
            url: "https://github.com/aileks/aeos"
        }
        Link {
            text: "GPL-3.0"
            url: "https://github.com/aileks/aeos/blob/main/LICENSE"
        }
    }
    SectionTitle {
        text: "Included Software"
    }
    Repeater {
        model: Credits.software
        delegate: Credit {
            id: software
            required property var modelData
            name: modelData.name
            Caption {
                width: Tokens.popupWidth / 2
                height: Tokens.pillHeight
                color: Colors.textMuted
                text: software.modelData.author
            }
            Link {
                text: "GitHub"
                url: software.modelData.url
            }
            Link {
                text: software.modelData.license ?? ""
                url: software.modelData.licenseUrl ?? ""
            }
        }
    }
    SectionTitle {
        text: "Themes and Wallpapers"
    }
    Repeater {
        model: Credits.themes
        delegate: Credit {
            id: theme
            required property var modelData
            name: modelData.name
            Link {
                text: "Colors"
                url: theme.modelData.colors
            }
            Link {
                text: "Wallpapers"
                url: theme.modelData.wallpapers
            }
        }
    }
}
