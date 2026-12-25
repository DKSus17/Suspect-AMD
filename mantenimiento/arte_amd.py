# SPDX-License-Identifier: GPL-3.0-or-later
"""Makes the pictures of the AMD edition's launcher.

    python arte_amd.py cover REFERENCE.webp   writes launcher\\ui\\vs-cover.png: the reference picture without the
                                              words, buttons and lines drawn over it
    python arte_amd.py garage FIRST SECOND    writes launcher\\ui\\garage\\*.jpg but the titles: the eight photographs of
                                              the two sheets, four on each

Needs Pillow and numpy. The boxes of `cover` are those of the 1536 by 1024 reference.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

UI = Path(__file__).resolve().parent.parent / "launcher" / "ui"

# (left, top, right, bottom, how much lighter than its surroundings a pixel is drawn over, how far the mark spreads).
DRAWN = [
    (40, 8, 1536, 78, 14, 4),       # the bar: logo, pages, links, window buttons and the line under them
    (50, 184, 492, 226, 14, 4),     # AMD RADEON EDITION
    (46, 232, 624, 344, 14, 5),     # the name
    (46, 344, 560, 360, 14, 5),     # its foot, short of the wing
    (262, 408, 456, 454, 14, 4),    # Launch options
    (46, 954, 1500, 968, 7, 2),     # the line over the foot
    (46, 970, 330, 1006, 14, 4),    # the state
    (1018, 968, 1500, 1006, 14, 4), # the card and the last session
]
SOLID = [(44, 392, 243, 472)]       # PLAY

# The photographs of each sheet: above left and right, then below left and right.
SHEETS = [("lamp", "wheel", "wing", "back"), ("engine", "cabin", "mirror", "front")]
# How much of a photograph's edges is left out, in the sheet's pixels: they run into the one beside it.
EDGE = 10
HEIGHT = 1152


def mean_along(a, radius, axis):
    """The mean of the 2 * radius + 1 values round each one along `axis`; the ends repeat their last value."""
    a = np.moveaxis(a.astype(np.float64), axis, 0)
    wide = np.concatenate([np.repeat(a[:1], radius + 1, 0), a, np.repeat(a[-1:], radius, 0)])
    total = np.cumsum(wide, 0)
    return np.moveaxis((total[2 * radius + 1:] - total[:-2 * radius - 1]) / (2 * radius + 1), 0, axis).astype(np.float32)


def blurred(a, radius):
    return mean_along(mean_along(a, radius, 0), radius, 1)


def spread(mask, by):
    return np.asarray(Image.fromarray(mask.astype(np.uint8) * 255).filter(ImageFilter.MaxFilter(2 * by + 1))) > 0


def drawn_over(a):
    """Where the reference has something drawn over the photograph."""
    light = a.max(-1)
    mask = np.zeros(light.shape, bool)
    for left, top, right, bottom, above, by in DRAWN:
        box = light[top:bottom, left:right]
        ground = np.asarray(Image.fromarray(box.astype(np.uint8)).filter(ImageFilter.MedianFilter(3)), np.float32)
        # The photograph under a box is dark: its low quarter, column by column, says how dark.
        low = mean_along(np.percentile(ground, 25, axis=0, keepdims=True), 12, 1)
        found = np.zeros_like(mask)
        found[top:bottom, left:right] = box > low + above
        mask |= spread(found, by)
    for left, top, right, bottom in SOLID:
        mask[top:bottom, left:right] = True
    return mask


def filled(a, mask):
    """`a` with the masked pixels taken smoothly from round them, coarse to fine."""
    if min(mask.shape) <= 4 or not mask.any():
        out = a.copy()
        out[mask] = a[~mask].mean(0) if (~mask).any() else 0
        return out
    h, w = mask.shape
    ph, pw = h + h % 2, w + w % 2
    pad = np.pad(a * ~mask[..., None], ((0, ph - h), (0, pw - w), (0, 0)))
    know = np.pad((~mask).astype(np.float32), ((0, ph - h), (0, pw - w)))
    four = lambda x: x[0::2, 0::2] + x[1::2, 0::2] + x[0::2, 1::2] + x[1::2, 1::2]
    n = four(know)
    small = filled(four(pad) / np.maximum(n, 1)[..., None], n == 0)
    big = np.stack([np.asarray(Image.fromarray(small[..., i].astype(np.float32), "F").resize((pw, ph), Image.Resampling.BILINEAR))
                    for i in range(a.shape[2])], -1)[:h, :w]
    out = np.where(mask[..., None], big, a)
    for _ in range(60):
        p = np.pad(out, ((1, 1), (1, 1), (0, 0)), mode="edge")
        out = np.where(mask[..., None], (p[:-2, 1:-1] + p[2:, 1:-1] + p[1:-1, :-2] + p[1:-1, 2:]) / 4, a)
    return out


def cover(reference):
    a = np.asarray(Image.open(reference).convert("RGB"), np.float32)
    if a.shape[:2] != (1024, 1536):
        sys.exit(f"the reference is {a.shape[1]} by {a.shape[0]}: the boxes are those of 1536 by 1024")
    mask = drawn_over(a)
    smooth = filled(a, mask)
    # The concrete's grain, from the nearest place beside it that nothing is drawn over.
    base = blurred(smooth, 5)
    grain = (a - blurred(a, 5)) / np.maximum(base, 6)
    clean = ~spread(mask, 6)
    left = mask.copy()
    out = smooth.copy()
    for dy, dx in [(56, 0), (-56, 0), (88, 0), (-88, 0), (120, 20), (-120, 20), (150, -30), (0, 230), (0, -230), (200, 0), (-200, 0)]:
        from_y = np.clip(np.arange(a.shape[0]) + dy, 0, a.shape[0] - 1)
        from_x = np.clip(np.arange(a.shape[1]) + dx, 0, a.shape[1] - 1)
        g, ok = grain[from_y][:, from_x], clean[from_y][:, from_x]
        take = left & ok & (np.abs(g).max(-1) < 0.6)
        out[take] = (smooth + g * np.maximum(base, 6))[take]
        left &= ~take
    Image.fromarray(np.clip(out + 0.5, 0, 255).astype(np.uint8)).save(UI / "vs-cover.png", optimize=True)
    print(f"written vs-cover.png: {mask.mean():.1%} of it made again, {left.sum()} pixels without grain")


def garage(first, second):
    """The pictures of the pages: the photographs of the two sheets, at the size the pages show them."""
    for path, names in zip((first, second), SHEETS):
        sheet = Image.open(path).convert("RGB")
        if sheet.width != sheet.height:
            sys.exit(f"{path} is {sheet.width} by {sheet.height}: a sheet is a square of four photographs")
        half = sheet.width // 2
        grows = HEIGHT / (half - 2 * EDGE)
        for i, name in enumerate(names):
            left, top = i % 2 * half + EDGE, i // 2 * half + EDGE
            part = sheet.resize((HEIGHT, HEIGHT), Image.Resampling.LANCZOS, (left, top, left + half - 2 * EDGE, top + half - 2 * EDGE))
            # What is made larger looks soft: its edges a little firmer, by how much it grows.
            part = part.filter(ImageFilter.UnsharpMask(radius=0.8 * grows, percent=int(30 * grows), threshold=2))
            part.save(UI / "garage" / f"{name}.jpg", quality=90, subsampling=0, optimize=True)
        print(f"written {', '.join(names)}: {grows:.2f} times their size")


if __name__ == "__main__":
    if sys.argv[1:2] == ["cover"] and len(sys.argv) == 3:
        cover(sys.argv[2])
    elif sys.argv[1:2] == ["garage"] and len(sys.argv) == 4:
        garage(*sys.argv[2:])
    else:
        sys.exit(__doc__)
