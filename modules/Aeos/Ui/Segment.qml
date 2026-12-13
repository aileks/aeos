import QtQuick
import waku
import Aeos.Theme

Rectangle {
    id: root

    property string glyph: ""
    property string text: ""
    property string hint: ""
    property url image
    property bool selected: false
    signal clicked

    implicitWidth: label.implicitWidth + 2 * Tokens.padding + (glyph || image.toString() ? Tokens.iconSize + (text ? Tokens.pillSpacing : 0) : 0)
    implicitHeight: Tokens.pillHeight
    radius: Tokens.radius
    color: tap.pressed || selected || activeFocus ? Colors.selection : hover.hovered ? Colors.hover : "transparent"
    opacity: enabled ? 1 : 0.5
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: hint || text
    Accessible.onPressAction: clicked()
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()

    Row {
        id: content
        anchors.centerIn: parent
        spacing: Tokens.pillSpacing
        Image {
            source: root.image
            visible: source.toString() !== ""
            width: Tokens.iconSize
            height: width
            anchors.verticalCenter: parent.verticalCenter
            mipmap: true
            cache: false
        }
        Caption {
            text: root.glyph
            visible: text !== ""
            font.family: Tokens.iconFamily
            font.pixelSize: Tokens.iconSize
            color: root.selected ? Colors.accent : Colors.text
            anchors.verticalCenter: parent.verticalCenter
        }
        Caption {
            id: label
            text: root.text
            visible: text !== ""
            width: Math.min(implicitWidth, Math.max(0, root.width - 2 * Tokens.padding - (root.glyph || root.image.toString() ? Tokens.iconSize + Tokens.pillSpacing : 0)))
            anchors.verticalCenter: parent.verticalCenter
        }
    }
    HoverHandler {
        id: hover
    }
    TapHandler {
        id: tap
        onTapped: root.clicked()
    }
    Tooltip {
        text: root.hint
    }
}
