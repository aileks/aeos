import QtQuick
import Aeos.Theme

Rectangle {
    id: root

    property string glyph: ""
    property string text: ""
    property string hint: ""
    property url image
    property bool selected: false
    property bool flat: false
    property bool scrollsText: false
    property int alignment: Qt.AlignHCenter
    property alias font: label.font
    readonly property alias hovered: hover.hovered
    signal clicked

    implicitWidth: label.implicitWidth + 2 * Tokens.padding + (glyph || image.toString() ? Tokens.iconSize + (text ? Tokens.pillSpacing : 0) : 0)
    implicitHeight: Tokens.pillHeight
    radius: Tokens.controlRadius
    color: tap.pressed || selected ? Colors.selection : hover.hovered ? Colors.hover : flat ? "transparent" : Colors.bar
    border.color: activeFocus || tap.pressed ? Colors.accent : hover.hovered ? Colors.textMuted : flat ? "transparent" : Colors.border
    Behavior on color {
        enabled: Tokens.animateControl(root)
        ColorAnimation {
            duration: Tokens.motionDuration
        }
    }
    opacity: enabled ? 1 : 0.5
    Behavior on opacity {
        enabled: Tokens.animateControl(root)
        NumberAnimation {
            duration: Tokens.motionDuration
        }
    }
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: hint || text
    Accessible.onPressAction: clicked()
    Keys.onReturnPressed: clicked()
    Keys.onEnterPressed: clicked()
    Keys.onSpacePressed: clicked()

    Row {
        anchors.verticalCenter: parent.verticalCenter
        x: root.alignment === Qt.AlignLeft ? Tokens.padding : (root.width - width) / 2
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
        Item {
            id: labelClip
            visible: root.text !== ""
            width: Math.min(label.implicitWidth, Math.max(0, root.width - 2 * Tokens.padding - (root.glyph || root.image.toString() ? Tokens.iconSize + Tokens.pillSpacing : 0)))
            height: label.implicitHeight
            clip: label.scrolls
            anchors.verticalCenter: parent.verticalCenter
            Caption {
                id: label
                readonly property real scrollDistance: Math.max(0, implicitWidth - labelClip.width)
                readonly property bool scrolls: root.scrollsText && visible && Tokens.motionDuration > 0 && scrollDistance > 0
                // The HTML <marquee> default speed: 6 px every 85 ms.
                readonly property real scrollSpeed: 6 / 0.085
                function restartScroll(): void {
                    scroll.stop();
                    x = 0;
                    if (scrolls)
                        scroll.start();
                }
                color: root.selected ? Colors.accent : Colors.text
                text: root.text
                width: scrolls ? implicitWidth : labelClip.width
                elide: scrolls ? Text.ElideNone : Text.ElideRight
                onScrollsChanged: restartScroll()
                onTextChanged: restartScroll()
                Component.onCompleted: restartScroll()

                SequentialAnimation {
                    id: scroll
                    loops: Animation.Infinite
                    PauseAnimation {
                        // waku's delay before it shows hover text.
                        duration: 600
                    }
                    NumberAnimation {
                        target: label
                        property: "x"
                        to: -label.scrollDistance
                        duration: Math.round(label.scrollDistance / label.scrollSpeed * 1000)
                    }
                    PauseAnimation {
                        duration: 2000
                    }
                    PropertyAction {
                        target: label
                        property: "x"
                        value: 0
                    }
                }
            }
        }
    }
    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
    }
    TapHandler {
        id: tap
        onTapped: root.clicked()
    }
    HoverHint {
        text: root.hint
    }
}
