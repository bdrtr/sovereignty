"""The flat icons' kit: the palette every icon is painted from, the shapes they are built of, and
the rendering (rsvg-convert) and contact sheets.

An icon is a list of SVG elements on a 128-unit square, built by the functions below and grouped
with `group`. Shapes are flat fills — no gradient, no shadow, no outline; a part stands out from
its neighbour by its colour, or by the darker tone of the same colour on a plane turned away.
Corners are soft: a polygon can be drawn with a stroke of its own colour and round joins
(`soft`), which rounds every corner by half that width.
"""

import subprocess
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

REPO = Path(__file__).resolve().parents[3]
ICONS = REPO / "assets/ui/icons"
FONT = REPO / "assets/fonts/NotoSans-Regular.ttf"


class Tone:
    """A colour and the darker tone of it, for a plane turned away or a part set into it."""

    def __init__(self, base, dark, light=None):
        self.base, self.dark, self.light = base, dark, light or base

    def __str__(self):
        return self.base


# The palette. Mid and light tones: the icons stand on dark glass, where a dark part would sink.
TEAM = Tone("#4f8af7", "#3466d1", "#8fb5ff")  # the player's colour, as on the models
SKIN = Tone("#f2c6a0", "#d9a07a")
HAIR = Tone("#7a523a", "#5e3e2c")
STEEL = Tone("#e1e7ef", "#a9b5c6")
IRON = Tone("#97a2b3", "#717c8e")
BRONZE = Tone("#e0a458", "#b97c35")
WOOD = Tone("#d39a66", "#a66f45")
TIMBER = Tone("#a8744b", "#835a3a")
LEATHER = Tone("#bf8250", "#94603a")
GOLD = Tone("#f8cb4a", "#d9a31c", "#ffe58f")
RED = Tone("#ef6058", "#c4443e")
GREEN = Tone("#86cc70", "#5ba757")
FOREST = Tone("#4fa362", "#3b8250")
STONE = Tone("#d9d3c7", "#aca598")
PLASTER = Tone("#f4ebd9", "#ddcfb3")
ROOF = Tone("#e6845c", "#c16141")
THATCH = Tone("#f0c46b", "#c99a40")
CLOTH = Tone("#f7f4ee", "#d8d2c5")
WATER = Tone("#66c7ea", "#3f9ccc")
FIRE = Tone("#ff9a3d", "#f26b2e", "#ffd45c")
SOOT = Tone("#5b6475", "#454d5c")  # cannon iron, holes, rails: used small
FUR = Tone("#a17b57", "#7d5c40")
HORSE = Tone("#c48d5d", "#9a6840")
GRASS = Tone("#9fd47d", "#76b35f")
SOIL = Tone("#b7845a", "#8f6443")
SMOKE = Tone("#d7dce4", "#b3bac6")
WHITE = "#f7f9fc"
INK = "#2d3442"  # a slit, an eye: never a large area


def _pts(points):
    return " ".join(f"{x:.1f},{y:.1f}" for x, y in points)


def _paint(fill, soft):
    if soft:
        return f'fill="{fill}" stroke="{fill}" stroke-width="{soft}" stroke-linejoin="round"'
    return f'fill="{fill}"'


def rect(x, y, w, h, fill, r=0):
    return f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="{r}" {_paint(fill, 0)}/>'


def circle(cx, cy, r, fill):
    return f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r:.1f}" fill="{fill}"/>'


def ellipse(cx, cy, rx, ry, fill, turn=0):
    t = f' transform="rotate({turn} {cx} {cy})"' if turn else ""
    return f'<ellipse cx="{cx:.1f}" cy="{cy:.1f}" rx="{rx:.1f}" ry="{ry:.1f}" fill="{fill}"{t}/>'


def poly(points, fill, soft=0):
    return f'<polygon points="{_pts(points)}" {_paint(fill, soft)}/>'


def shape(d, fill, soft=0):
    """A filled path in SVG's path language."""
    return f'<path d="{d}" {_paint(fill, soft)}/>'


def line(points, color, width, cap="round"):
    """A stroke through `points`, round-ended: a stick, a string, a rope."""
    return (f'<polyline points="{_pts(points)}" fill="none" stroke="{color}" stroke-width="{width}" '
            f'stroke-linecap="{cap}" stroke-linejoin="round"/>')


def stroke(d, color, width, cap="round"):
    """A stroked path: a curve, an arc."""
    return (f'<path d="{d}" fill="none" stroke="{color}" stroke-width="{width}" '
            f'stroke-linecap="{cap}" stroke-linejoin="round"/>')


def group(parts, transform=""):
    body = "".join(flatten(parts))
    return f'<g transform="{transform}">{body}</g>' if transform else body


def mirror(parts, axis=64):
    """`parts` mirrored left to right about the upright line x = `axis`."""
    return group(parts, f"translate({2 * axis} 0) scale(-1 1)")


def place(parts, dx=0, dy=0, scale=1.0, turn=0, about=(64, 64)):
    """`parts` scaled and turned about `about`, then moved by (dx, dy)."""
    cx, cy = about
    return group(parts, f"translate({dx + cx} {dy + cy}) rotate({turn}) scale({scale}) translate({-cx} {-cy})")


def flatten(parts):
    if isinstance(parts, str):
        return [parts]
    out = []
    for p in parts:
        out.extend(flatten(p))
    return out


def svg(parts, size=128):
    body = "".join(flatten(parts))
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" '
            f'viewBox="0 0 128 128">{body}</svg>')


def render(parts, px):
    """The icon as a `px`-square RGBA image."""
    out = subprocess.run(["rsvg-convert", "-w", str(px), "-h", str(px)], input=svg(parts).encode(),
                         check=True, capture_output=True)
    return Image.open(BytesIO(out.stdout)).convert("RGBA")


# The HUD's glass and a button on it, in sRGB, for the sheets.
GLASS = (20, 25, 34, 255)
BUTTON = (40, 48, 64, 255)
BUTTON_EDGE = (64, 72, 88, 255)


def button(side, radius):
    img = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((0, 0, side - 1, side - 1), radius, fill=BUTTON, outline=BUTTON_EDGE)
    return img


def sheet(icons, path, columns=8, big=128, small=64, labels=True):
    """`icons` ([(name, parts)]) drawn at `big` and at `small` px, each on a button, on the glass."""
    font = ImageFont.truetype(str(FONT), 13)
    cell_w = big + 16 + small + 12
    cell_h = big + (34 if labels else 16)
    rows = (len(icons) + columns - 1) // columns
    img = Image.new("RGBA", (columns * cell_w + 12, rows * cell_h + 12), GLASS)
    d = ImageDraw.Draw(img)
    for i, (name, parts) in enumerate(icons):
        x = 12 + (i % columns) * cell_w
        y = 12 + (i // columns) * cell_h
        b = button(big + 8, 10)
        b.alpha_composite(render(parts, big), (4, 4))
        img.alpha_composite(b, (x, y))
        s = button(small + 6, 6)
        s.alpha_composite(render(parts, small), (3, 3))
        img.alpha_composite(s, (x + big + 14, y + big - small - 2))
        if labels:
            d.text((x, y + big + 12), name, font=font, fill=(200, 208, 220, 255))
    img.save(path)
