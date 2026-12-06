"""The HUD panels' brass corner fitting (design document, section 10: "dark wood panels edged in
brass"): an L-shaped strap of brass over a panel's corner, its arms ending in a round lobe, three
rivets, lit from the top left as the rest of the HUD is.

Drawn as vector shapes on a 128-unit square, the corner at the top left; the HUD flips it for the
other three corners:

    assets/ui/frame/corner.svg       the drawing
    assets/ui/frame/corner.png       128 px
    assets/ui/frame/corner@64.png    64 px, what the HUD loads

and a sheet of one wood panel with its four fittings at the sizes the HUD draws them
(docs/art/hud-frame.png).

    python3 tools/ui/frame.py

Needs rsvg-convert (librsvg) and Pillow.
"""

import subprocess
from pathlib import Path

from PIL import Image, ImageDraw

REPO = Path(__file__).resolve().parents[2]
OUT = REPO / "assets/ui/frame"
SHEET = REPO / "docs/art/hud-frame.png"

# The wireframe's brass (#b08d57) with a lit and a shaded tone of it, and the wood's dark for the
# outline.
BRASS_LIGHT, BRASS, BRASS_DARK, OUTLINE = "#e6c98f", "#b08d57", "#6f5229", "#24180e"
# The strap: how far each arm reaches, how wide it is, the lobe at its end.
ARM, WIDTH, LOBE = 112.0, 32.0, 20.0


def strap():
    """The L's outline: along the top and down the left, each arm ending in a round lobe."""
    w, a, r = WIDTH, ARM, LOBE
    # Clockwise from the outer corner: out along the top, round the top arm's lobe, back along its
    # inner edge to the inner corner, down the left arm's inner edge, round its lobe, up the outside.
    return (
        f"M 4,4 L {a - r},4 "
        f"A {r},{r} 0 1 1 {a - r},{4 + w} "
        f"L {4 + w},{4 + w} L {4 + w},{a - r} "
        f"A {r},{r} 0 1 1 4,{a - r} Z"
    )


def rivet(cx, cy, r=6.5):
    """A domed rivet: a dark rim, the dome lit from the top left, a glint."""
    return (
        f'<circle cx="{cx}" cy="{cy}" r="{r + 1.5}" fill="{OUTLINE}" opacity="0.8"/>'
        f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#dome)"/>'
        f'<circle cx="{cx - r * 0.35}" cy="{cy - r * 0.35}" r="{r * 0.3}" fill="#fff4d6" opacity="0.85"/>'
    )


def svg():
    w, a, r = WIDTH, ARM, LOBE
    mid = 4 + w / 2
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128">
  <defs>
    <linearGradient id="brass" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="{BRASS_LIGHT}"/>
      <stop offset="0.45" stop-color="{BRASS}"/>
      <stop offset="1" stop-color="{BRASS_DARK}"/>
    </linearGradient>
    <radialGradient id="dome" cx="0.35" cy="0.35" r="0.75">
      <stop offset="0" stop-color="{BRASS_LIGHT}"/>
      <stop offset="0.6" stop-color="{BRASS}"/>
      <stop offset="1" stop-color="{BRASS_DARK}"/>
    </radialGradient>
  </defs>
  <path d="{strap()}" transform="translate(2.5,3)" fill="#000" opacity="0.45"/>
  <path d="{strap()}" fill="url(#brass)" stroke="{OUTLINE}" stroke-width="3" stroke-linejoin="round"/>
  <path d="M 9,{4 + w - 5} L 9,9 L {a - r},9" fill="none" stroke="{BRASS_LIGHT}" stroke-width="2" opacity="0.7"/>
  <path d="M {4 + w - 3},{a - r} L {4 + w - 3},{4 + w - 3} L {a - r},{4 + w - 3}" fill="none" stroke="{BRASS_DARK}" stroke-width="2" opacity="0.8"/>
  {rivet(mid, mid, 9.5)}
  {rivet(a - r, mid, 8)}
  {rivet(mid, a - r, 8)}
</svg>
"""


def render(svg_path, px):
    out = subprocess.run(["rsvg-convert", "-w", str(px), "-h", str(px), str(svg_path)], check=True, capture_output=True)
    from io import BytesIO

    return Image.open(BytesIO(out.stdout)).convert("RGBA")


def sheet(corner):
    """One wood panel, 360 × 200, its fittings at the HUD's 36 px, on the ground's green."""
    img = Image.new("RGBA", (420, 260), "#6f7a4c")
    d = ImageDraw.Draw(img)
    x0, y0, x1, y1 = 30, 30, 390, 230
    for y in range(y0, y1):
        t = (y - y0) / (y1 - y0)
        top, bottom = (0x4a, 0x35, 0x23), (0x2a, 0x1d, 0x12)
        d.line([(x0, y), (x1, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    d.rectangle([x0, y0, x1 - 1, y1 - 1], outline="#b08d57", width=2)
    size = 36
    c = corner.resize((size, size), Image.LANCZOS)
    for fx, fy, x, y in [(0, 0, x0 - 4, y0 - 4), (1, 0, x1 - size + 4, y0 - 4), (0, 1, x0 - 4, y1 - size + 4), (1, 1, x1 - size + 4, y1 - size + 4)]:
        k = c
        if fx:
            k = k.transpose(Image.FLIP_LEFT_RIGHT)
        if fy:
            k = k.transpose(Image.FLIP_TOP_BOTTOM)
        img.alpha_composite(k, (x, y))
    return img


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / "corner.svg"
    path.write_text(svg())
    big = render(path, 128)
    big.save(OUT / "corner.png")
    render(path, 64).save(OUT / "corner@64.png")
    sheet(big).save(SHEET)
    print(f"wrote {OUT}/corner.svg, .png, @64.png and {SHEET.relative_to(REPO)}")


if __name__ == "__main__":
    main()
