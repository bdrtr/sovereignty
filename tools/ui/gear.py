"""The settings' button (roadmap phase 7, "Ayarlar menüsü"): a cog in the panels' brass, eight
teeth round a dark hub, outlined in the wood's dark and lit from the top left as the rest of the
HUD is. It sits at the strip's right end; on a phone it hangs a little below it.

Drawn as vector shapes on a 128-unit square:

    assets/ui/frame/settings.svg       the drawing
    assets/ui/frame/settings.png       128 px
    assets/ui/frame/settings@64.png    64 px, what the HUD loads

and a sheet of it at the HUD's sizes, on the strip's wood and on its ink button
(docs/art/settings-button.png).

    python3 tools/ui/gear.py

Needs rsvg-convert (librsvg) and Pillow.
"""

import math
import subprocess
from io import BytesIO
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parents[2]
OUT = REPO / "assets/ui/frame"
SHEET = REPO / "docs/art/settings-button.png"

BRASS_LIGHT, BRASS, BRASS_DARK, OUTLINE = "#e6c98f", "#b08d57", "#6f5229", "#24180e"
INK, WOOD_TOP, WOOD_BOTTOM = "#2b2118", "#4a3524", "#2a1d12"

CENTRE = 64
TEETH = 8
# The teeth's tips and roots, the hub's ring, the hole.
TIP, ROOT, HUB, HOLE = 54, 41, 24, 13
# How much of each tooth's share of the circle its tip and its root take.
TIP_SHARE, ROOT_SHARE = 0.28, 0.5


def cog():
    """The cog's outline: for each tooth, its root's two corners and its tip's two; the root
    between two teeth a straight line (eight teeth: the arc it stands for is short)."""
    points = []
    step = 2 * math.pi / TEETH
    for i in range(TEETH):
        a = i * step - math.pi / 2
        for angle, radius in (
            (a - step * ROOT_SHARE / 2, ROOT),
            (a - step * TIP_SHARE / 2, TIP),
            (a + step * TIP_SHARE / 2, TIP),
            (a + step * ROOT_SHARE / 2, ROOT),
        ):
            points.append((CENTRE + radius * math.cos(angle), CENTRE + radius * math.sin(angle)))
    return "M " + " L ".join(f"{x:.2f},{y:.2f}" for x, y in points) + " Z"


def svg():
    hole = f"M {CENTRE - HOLE},{CENTRE} a {HOLE},{HOLE} 0 1,0 {2 * HOLE},0 a {HOLE},{HOLE} 0 1,0 {-2 * HOLE},0 Z"
    body = cog() + " " + hole
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128">
  <defs>
    <linearGradient id="brass" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="{BRASS_LIGHT}"/>
      <stop offset="0.45" stop-color="{BRASS}"/>
      <stop offset="1" stop-color="{BRASS_DARK}"/>
    </linearGradient>
  </defs>
  <path d="{body}" fill-rule="evenodd" transform="translate(3,4)" fill="#000" opacity="0.45" stroke="#000" stroke-width="8" stroke-linejoin="round"/>
  <path d="{body}" fill-rule="evenodd" fill="none" stroke="{OUTLINE}" stroke-width="10" stroke-linejoin="round"/>
  <path d="{body}" fill-rule="evenodd" fill="url(#brass)" stroke="{BRASS_DARK}" stroke-width="2" stroke-linejoin="round"/>
  <circle cx="{CENTRE}" cy="{CENTRE}" r="{HUB}" fill="none" stroke="{BRASS_DARK}" stroke-width="3" opacity="0.8"/>
  <path d="M {CENTRE - HUB + 4},{CENTRE - 6} A {HUB - 4},{HUB - 4} 0 0,1 {CENTRE + 6},{CENTRE - HUB + 4}" fill="none" stroke="{BRASS_LIGHT}" stroke-width="3" stroke-linecap="round" opacity="0.9"/>
</svg>
"""


def render(svg_path, px):
    out = subprocess.run(["rsvg-convert", "-w", str(px), "-h", str(px), str(svg_path)], check=True, capture_output=True)
    return Image.open(BytesIO(out.stdout)).convert("RGBA")


def sheet(cog_image):
    """The button as the HUD draws it — on ink, at 40 px in the strip and 56 on a phone — and the
    bare cog large, on the strip's wood."""
    img = Image.new("RGBA", (420, 150), WOOD_BOTTOM)
    strip = Image.new("RGBA", (420, 44), WOOD_TOP)
    img.alpha_composite(strip, (0, 0))
    for x, side, y in ((20, 40, 2), (90, 56, 6)):
        button = Image.new("RGBA", (side, side), BRASS)
        button.alpha_composite(Image.new("RGBA", (side - 4, side - 4), INK), (2, 2))
        icon = cog_image.resize((side - 6, side - 6), Image.LANCZOS)
        button.alpha_composite(icon, (3, 3))
        img.alpha_composite(button, (x, y))
    img.alpha_composite(cog_image, (240, 12))
    return img


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / "settings.svg"
    path.write_text(svg())
    big = render(path, 128)
    big.save(OUT / "settings.png")
    render(path, 64).save(OUT / "settings@64.png")
    sheet(big).save(SHEET)
    print(f"wrote {OUT.relative_to(REPO)}/settings.svg, .png, @64.png and {SHEET.relative_to(REPO)}")


if __name__ == "__main__":
    main()
