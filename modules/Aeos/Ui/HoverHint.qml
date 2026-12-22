import QtQuick
import waku
import Aeos.Theme

/** Hover text that follows the window corner setting. */
Tooltip {
    // waku 0.13.4 always rounds the box in this window by 4 px.
    onTipChanged: {
        const box = tip?.contentItem.children[0];
        if (box)
            box.radius = Qt.binding(() => Tokens.controlRadius);
    }
}
