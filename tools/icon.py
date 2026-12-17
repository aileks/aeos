"""Render icons/aeos.svg into icons/aeos.ico. Run with the PySide6 environment that tools/dev.sh check uses."""

import struct
from pathlib import Path

from PySide6.QtCore import QBuffer, QByteArray, QIODevice, Qt
from PySide6.QtGui import QImage, QPainter
from PySide6.QtSvg import QSvgRenderer

ROOT = Path(__file__).resolve().parents[1]
SIZES_PX = [16, 20, 24, 32, 40, 48, 64, 256]


def render_png(renderer: QSvgRenderer, size_px: int) -> bytes:
    image = QImage(size_px, size_px, QImage.Format.Format_ARGB32)
    image.fill(Qt.GlobalColor.transparent)
    painter = QPainter(image)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    renderer.render(painter)
    painter.end()
    png = QByteArray()
    buffer = QBuffer(png)
    buffer.open(QIODevice.OpenModeFlag.WriteOnly)
    image.save(buffer, "PNG")
    return bytes(png)


def main() -> None:
    renderer = QSvgRenderer(str(ROOT / "icons" / "aeos.svg"))
    if not renderer.isValid():
        raise SystemExit("icons/aeos.svg is not a valid SVG")
    pngs = [render_png(renderer, size_px) for size_px in SIZES_PX]
    # ICO layout: a header, one 16-byte directory entry per image, then the PNG data. A size of 0 means 256.
    offset = 6 + 16 * len(pngs)
    header = struct.pack("<HHH", 0, 1, len(pngs))
    entries = b""
    for size_px, png in zip(SIZES_PX, pngs):
        entries += struct.pack("<BBBBHHII", size_px % 256, size_px % 256, 0, 0, 1, 32, len(png), offset)
        offset += len(png)
    (ROOT / "icons" / "aeos.ico").write_bytes(header + entries + b"".join(pngs))


if __name__ == "__main__":
    main()
