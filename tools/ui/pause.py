"""The pause button's two faces (a match stopped and gone on with, docs/art/ui.md, "Pausing"): two
upright bars while the match plays, a triangle pointing on while it is stopped — flat, in the
HUD's light text colour with a faint shade to the lower right, as the settings' cog is drawn
(`tools/ui/gear.py`, whose colours and rendering these share). The button sits left of the
technology page's at the strip's right end.

Drawn as vector shapes on a 128-unit square:

    assets/ui/frame/pause.svg, play.svg        the drawings
    assets/ui/frame/pause.png, play.png        128 px
    assets/ui/frame/pause@64.png, play@64.png  64 px, what the HUD loads

and a sheet of both at the HUD's sizes, on the strip's glass and on its button
(docs/art/pause-button.png).

    python3 tools/ui/pause.py

Needs rsvg-convert (librsvg) and Pillow.
"""

from pathlib import Path

from PIL import Image

from gear import BUTTON, EDGE, GLASS_BOTTOM, GLASS_TOP, LIGHT, OUT, REPO, SHADE, render

SHEET = REPO / "docs/art/pause-button.png"

# The bars: each one's width, the gap between them, their height; the corners' rounding.
BAR, BAR_GAP, BAR_HEIGHT, ROUND = 23, 17, 78, 6
# The triangle: its back edge's x, its height, its point's x — its middle on the square's, by
# area, so it does not look pushed left.
BACK, TALL, POINT = 41, 82, 110


def bars():
    left = 64 - BAR_GAP / 2 - BAR
    top = 64 - BAR_HEIGHT / 2
    return "".join(
        f'<rect x="{x:.1f}" y="{top:.1f}" width="{BAR}" height="{BAR_HEIGHT}" rx="{ROUND}"/>' for x in (left, 64 + BAR_GAP / 2)
    )


def triangle():
    top, bottom = 64 - TALL / 2, 64 + TALL / 2
    return f'<path d="M {BACK},{top} L {POINT},64 L {BACK},{bottom} Z"/>'


def svg(shape):
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128">
  <defs>
    <linearGradient id="light" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0.3" stop-color="{LIGHT}"/>
      <stop offset="1" stop-color="{SHADE}"/>
    </linearGradient>
  </defs>
  <g transform="translate(0,3)" fill="#000" opacity="0.30" stroke="#000" stroke-width="7" stroke-linejoin="round">{shape}</g>
  <g fill="url(#light)" stroke="url(#light)" stroke-width="7" stroke-linejoin="round">{shape}</g>
</svg>
"""


def sheet(faces):
    """Each face as the HUD draws it — at 40 px in the strip and 56 on a phone — and large, on the
    strip's glass."""
    img = Image.new("RGBA", (640, 150), GLASS_BOTTOM)
    img.alpha_composite(Image.new("RGBA", (640, 44), GLASS_TOP), (0, 0))
    for i, face in enumerate(faces):
        x0 = i * 320
        for x, side, y in ((x0 + 20, 40, 2), (x0 + 80, 56, 6)):
            button = Image.new("RGBA", (side, side), EDGE)
            button.alpha_composite(Image.new("RGBA", (side - 2, side - 2), BUTTON), (1, 1))
            button.alpha_composite(face.resize((side - 6, side - 6), Image.LANCZOS), (3, 3))
            img.alpha_composite(button, (x, y))
        img.alpha_composite(face, (x0 + 170, 12))
    return img


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    faces = []
    for name, shape in (("pause", bars()), ("play", triangle())):
        path = OUT / f"{name}.svg"
        path.write_text(svg(shape))
        big = render(path, 128)
        big.save(OUT / f"{name}.png")
        render(path, 64).save(OUT / f"{name}@64.png")
        faces.append(big)
    sheet(faces).save(SHEET)
    print(f"wrote {Path(OUT).relative_to(REPO)}/pause and play (.svg, .png, @64.png) and {SHEET.relative_to(REPO)}")


if __name__ == "__main__":
    main()
