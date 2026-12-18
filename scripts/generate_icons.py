#!/usr/bin/env python3
"""Generate legacy launcher PNGs for RustPad without third-party libraries.

The adaptive icon (API 26+) is pure XML in app/android-res. These PNGs mirror
the same artwork for older tooling and launchers. Run from the repo root:

    python3 scripts/generate_icons.py
"""

from __future__ import annotations

import math
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RES = ROOT / "app" / "android-res"

AMBER = (0xF2, 0xB3, 0x5D)
INK = (0x10, 0x14, 0x1C)
CREAM = (0xF4, 0xF0, 0xE6)

DENSITIES = {
    "mdpi": 48,
    "hdpi": 72,
    "xhdpi": 96,
    "xxhdpi": 144,
    "xxxhdpi": 192,
}


def inside_rounded_rect(x: float, y: float, x0: float, y0: float, x1: float, y1: float, r: float) -> bool:
    cx = min(max(x, x0 + r), x1 - r)
    cy = min(max(y, y0 + r), y1 - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def inside_triangle(x: float, y: float, ax: float, ay: float, bx: float, by: float, cx: float, cy: float) -> bool:
    def sign(px: float, py: float, qx: float, qy: float, rx: float, ry: float) -> float:
        return (px - rx) * (qy - ry) - (qx - rx) * (py - ry)

    d1 = sign(x, y, ax, ay, bx, by)
    d2 = sign(x, y, bx, by, cx, cy)
    d3 = sign(x, y, cx, cy, ax, ay)
    has_neg = d1 < 0 or d2 < 0 or d3 < 0
    has_pos = d1 > 0 or d2 > 0 or d3 > 0
    return not (has_neg and has_pos)


def on_capsule(x: float, y: float, x0: float, y0: float, x1: float, y1: float, radius: float) -> bool:
    dx, dy = x1 - x0, y1 - y0
    length_sq = dx * dx + dy * dy
    t = 0.0 if length_sq == 0 else max(0.0, min(1.0, ((x - x0) * dx + (y - y0) * dy) / length_sq))
    px, py = x0 + t * dx, y0 + t * dy
    return (x - px) ** 2 + (y - py) ** 2 <= radius * radius


def sample(u: float, v: float) -> tuple[int, int, int, int]:
    # Rounded amber tile.
    if not inside_rounded_rect(u, v, 0.0, 0.0, 1.0, 1.0, 0.225):
        return (0, 0, 0, 0)

    color = AMBER

    # Ink note sheet with rounded corners.
    if inside_rounded_rect(u, v, 0.27, 0.20, 0.73, 0.80, 0.065):
        color = INK

    # Dog-ear cut in the top-right corner (amber shows through).
    if inside_triangle(u, v, 0.595, 0.20, 0.73, 0.20, 0.73, 0.345):
        color = AMBER

    # Three cream ruled lines.
    for y, x_end in ((0.425, 0.61), (0.525, 0.665), (0.625, 0.575)):
        if on_capsule(u, v, 0.365, y, x_end, y, 0.0235):
            color = CREAM

    return (*color, 255)


def render(size: int, supersample: int = 4) -> bytes:
    rows = bytearray()
    scale = 1.0 / (size * supersample)
    for py in range(size):
        rows.append(0)  # PNG filter type: None
        for px in range(size):
            r = g = b = a = 0
            for sy in range(supersample):
                v = (py * supersample + sy + 0.5) * scale
                for sx in range(supersample):
                    u = (px * supersample + sx + 0.5) * scale
                    sr, sg, sb, sa = sample(u, v)
                    # Premultiplied average avoids dark fringes on transparent edges.
                    r += sr * sa
                    g += sg * sa
                    b += sb * sa
                    a += sa
            if a == 0:
                rows.extend((0, 0, 0, 0))
            else:
                rows.extend((round(r / a), round(g / a), round(b / a), round(a / (supersample * supersample))))
    return bytes(rows)


def chunk(tag: bytes, data: bytes) -> bytes:
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)


def write_png(path: Path, size: int) -> None:
    raw = render(size)
    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(raw, 9))
    png += chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def main() -> None:
    for density, size in DENSITIES.items():
        path = RES / f"mipmap-{density}" / "ic_launcher.png"
        write_png(path, size)
        print(f"wrote {path.relative_to(ROOT)} ({size}x{size})")


if __name__ == "__main__":
    main()
