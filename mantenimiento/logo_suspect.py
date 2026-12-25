# SPDX-License-Identifier: GPL-3.0-or-later
"""Takes the SUSPECT mark (the S of launcher\\branding\\SUSPECT.svg) to the places that cannot read an SVG.

    python logo_suspect.py            writes launcher\\ui\\logo.png and logo-mark.png, and in launcher\\branding
                                      victory-suspect.ico and .png and SUSPECT-Discord-Fluxer.png
    python logo_suspect.py --outline  prints the points of engine\\crates\\suspect-ingame-ui\\src\\logo.rs

The programs' icon is launcher\\branding\\victory-suspect.ico, with a copy in engine\\crates\\suspect-gpu\\assets: that one
is copied by hand. launcher\\ui\\suspect-mark.svg is the same drawing without its margin.
"""
import io
import struct
import sys
from pathlib import Path

from PIL import Image, ImageDraw

LAUNCHER = Path(__file__).resolve().parent.parent / "launcher"
RED = (0xD1, 0x0A, 0x0B)
BLACK = (0x0B, 0x0B, 0x0B)
ICON = (16, 24, 32, 48, 64, 128, 256)
# The mark's box in the SVG, whose drawing is 1280 by 1280, and the units of logo.rs: ten of the SVG's.
LEFT, TOP, WIDE, HIGH = 100.0, 332.0, 1080.0, 616.0
UNIT = 10.0
# How much of the picture's width the mark takes: in the SVG, in the icon's small sizes, which need it larger, and in the
# round pictures of Discord and Fluxer.
IN_SVG, IN_SMALL, IN_ROUND = WIDE / 1280, 0.926, 782 / 1024


def curve(a, b, c, d, steps):
    for i in range(1, steps + 1):
        t = i / steps
        yield tuple((1 - t) ** 3 * p + 3 * (1 - t) ** 2 * t * q + 3 * (1 - t) * t * t * r + t ** 3 * s for p, q, r, s in zip(a, b, c, d))


def half():
    """The upper half of the S, its curves as short lines; the lower one is the same turned half round."""
    return [(1180, 332), (478, 332), *curve((478, 332), (339, 332), (190, 443), (190, 571), 20), *curve((190, 571), (190, 657), (253, 718), (343, 718), 12),
            (520, 718), (696, 562), (451, 562), *curve((451, 562), (424, 562), (410, 551), (413, 534), 7), *curve((413, 534), (417, 512), (451, 488), (484, 488), 8),
            (1046, 488)]


def halves():
    upper = [(x - LEFT, y - TOP) for x, y in half()]
    return upper, [(WIDE - x, HIGH - y) for x, y in upper]


def picture(side, part=1.0, ground=None):
    """The mark in the middle of a square, over `part` of its width, on nothing or on the colour `ground`."""
    big = 8 * side
    scale = part * big / WIDE
    left, top = (big - WIDE * scale) / 2, (big - HIGH * scale) / 2
    mask = Image.new("L", (big, big), 0)
    draw = ImageDraw.Draw(mask)
    for points in halves():
        draw.polygon([(left + x * scale, top + y * scale) for x, y in points], fill=255)
    image = Image.new("RGBA", (side, side), (*RED, 0))
    image.putalpha(mask.resize((side, side), Image.Resampling.BOX))
    return image if ground is None else Image.alpha_composite(Image.new("RGBA", image.size, (*ground, 255)), image)


def icon():
    """An .ico of PNGs, each size drawn for itself."""
    parts = []
    for side in ICON:
        out = io.BytesIO()
        picture(side, IN_SVG if side > 64 else IN_SMALL).save(out, "PNG", optimize=True)
        parts.append(out.getvalue())
    at = 6 + 16 * len(parts)
    head = struct.pack("<HHH", 0, 1, len(parts))
    for side, data in zip(ICON, parts):
        head += struct.pack("<BBBBHHII", side % 256, side % 256, 0, 0, 1, 32, len(data), at)
        at += len(data)
    return head + b"".join(parts)


def main():
    if "--outline" in sys.argv[1:]:
        points = [f"({x / UNIT:.2f}, {y / UNIT:.2f})" for x, y in halves()[0]]
        print(f"{len(points)} points, {WIDE / UNIT} by {HIGH / UNIT}")
        for i in range(0, len(points), 7):
            print("    " + ", ".join(points[i:i + 7]) + ",")
        return
    for name, side in [("logo.png", 640), ("logo-mark.png", 96)]:
        picture(side).save(LAUNCHER / "ui" / name)
        print("written", name)
    branding = LAUNCHER / "branding"
    picture(1024, IN_SVG).save(branding / "victory-suspect.png", optimize=True)
    picture(1024, IN_ROUND, BLACK).save(branding / "SUSPECT-Discord-Fluxer.png", optimize=True)
    (branding / "victory-suspect.ico").write_bytes(icon())
    print("written victory-suspect.png, SUSPECT-Discord-Fluxer.png and victory-suspect.ico")


if __name__ == "__main__":
    main()
