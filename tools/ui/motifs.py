"""The four nations' banner motifs (design document, section 6): the Ottoman crescent and star, the
Mongol tug (a horsetail standard), the Byzantine tetragrammic cross (a cross between four
firesteels) and the English lion passant guardant.

Each is drawn here as vector shapes on a 128-unit square and kept as a mask — white on clear — so
that whatever shows it (a banner in the owner's colour, the nation screen) tints it:

    assets/ui/motifs/<nation>.svg         the drawing
    assets/ui/motifs/<nation>.png         128 px
    assets/ui/motifs/<nation>@64.png      64 px

and a sheet of the four on banners in two players' colours, gold on cloth (docs/art/motifs.png).

    python3 tools/ui/motifs.py

Needs rsvg-convert (librsvg) and Pillow.
"""

import math
import subprocess
from pathlib import Path

from PIL import Image, ImageDraw

REPO = Path(__file__).resolve().parents[2]
OUT = REPO / "assets/ui/motifs"
SHEET = REPO / "docs/art/motifs.png"
INK = "#ffffff"


def star(cx, cy, outer, inner, points=5, turn=0.0):
    """A star's outline: `points` tips at `outer`, the notches at `inner`, the first tip `turn`
    degrees from straight up."""
    pts = []
    for i in range(points * 2):
        a = math.radians(turn + i * 180 / points)
        r = outer if i % 2 == 0 else inner
        pts.append(f"{cx + r * math.sin(a):.2f},{cy - r * math.cos(a):.2f}")
    return f'<polygon points="{" ".join(pts)}"/>'


def ottoman():
    # A crescent opening to the right — the disc less a disc set off to its right — and a star in
    # its mouth with a tip toward it.
    return f"""
  <mask id="m"><rect width="128" height="128" fill="#000"/>
    <circle cx="54" cy="64" r="42" fill="#fff"/>
    <circle cx="67" cy="64" r="34" fill="#000"/></mask>
  <rect width="128" height="128" mask="url(#m)"/>
  {star(95, 64, 17, 7, turn=-90)}"""


def mongol():
    # The tug: a spear blade over a disc and a cross-guard, and below them the horsetail falling
    # and flaring, parted into strands.
    strands = "".join(
        f'<path d="M64,44 Q{64 + dx * 0.35:.1f},80 {64 + dx:.1f},118" fill="none" stroke="#000" stroke-width="2.6"/>'
        for dx in (-22, -11, 0, 11, 22)
    )
    return f"""
  <path d="M64,4 C70,14 72,22 64,34 C56,22 58,14 64,4 Z"/>
  <path d="M50,14 C50,24 56,30 64,30 C72,30 78,24 78,14 C74,22 70,25 64,25 C58,25 54,22 50,14 Z"/>
  <rect x="61" y="32" width="6" height="12"/>
  <circle cx="64" cy="38" r="6"/>
  <rect x="48" y="43" width="32" height="5" rx="2"/>
  <mask id="m"><rect width="128" height="128" fill="#000"/>
    <path d="M56,48 C46,70 34,96 22,114 L32,110 L36,121 L46,111 L54,122 L62,112 L70,122 L78,111 L88,121 L94,110 L106,114 C94,96 82,70 72,48 Z" fill="#fff"/>
    {strands}</mask>
  <rect width="128" height="128" mask="url(#m)"/>"""


def firesteel(x, y, mirror):
    # A firesteel: an upright bar with two bows off it, as a B; the bows face away from the cross.
    s = -1 if mirror else 1
    return (
        f'<path d="M{x},{y - 17} L{x},{y + 17} M{x},{y - 17} C{x + s * 20},{y - 17} {x + s * 20},{y} {x},{y} '
        f'M{x},{y} C{x + s * 22},{y} {x + s * 22},{y + 17} {x},{y + 17}" fill="none" stroke="{INK}" '
        f'stroke-width="6" stroke-linejoin="round" stroke-linecap="round"/>'
    )


def byzantine():
    # The tetragrammic cross of the Palaiologoi: a cross of equal arms, its ends flared, and a
    # firesteel in each quarter, the left two turned about.
    arm = "M58,8 L70,8 L68,58 L120,56 L120,72 L68,70 L70,120 L58,120 L60,70 L8,72 L8,56 L60,58 Z"
    return f"""
  <path d="{arm}"/>
  {firesteel(41, 33, True)}{firesteel(87, 33, False)}
  {firesteel(41, 95, True)}{firesteel(87, 95, False)}"""


def england():
    # A lion passant guardant: walking to the left, its face to us, the near forepaw raised, a deep
    # chest narrowing to the waist, the tail curled up over its back to a tuft. Drawn as a herald
    # would, from shapes laid together.
    return """
  <path d="M28,60 C30,48 46,44 58,50 C70,56 82,60 94,56 C104,52 112,58 110,68 C108,78 98,82 90,78 C80,74 68,72 58,78 C46,84 30,78 28,60 Z"/>
  <path d="M34,70 L44,72 L42,100 L46,106 L44,112 L26,112 L28,106 L34,104 Z"/>
  <path d="M50,66 L58,74 L42,86 L36,84 L26,90 L20,86 L24,80 L32,78 Z"/>
  <path d="M84,72 L96,74 L88,92 L94,104 L92,112 L76,112 L78,106 L86,104 L80,92 Z"/>
  <path d="M100,70 L110,66 L112,94 L118,104 L116,112 L100,112 L102,106 L108,104 L102,90 Z"/>
  <path d="M106,58 C118,54 122,44 116,34 C112,28 114,20 120,18" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round"/>
  <path d="M120,20 L110,12 L118,12 L118,4 L124,12 L127,6 L126,22 Z"/>
  <path d="M24,40 L22,26 L30,32 L32,18 L40,28 L46,16 L50,30 L58,24 L56,36 L64,38 L56,46 L62,54 L50,52 L48,62 L40,56 L32,64 L30,54 L20,56 L24,48 L14,44 Z"/>
  <mask id="face"><rect width="128" height="128" fill="#fff"/>
    <circle cx="35" cy="38" r="2.4" fill="#000"/><circle cx="45" cy="38" r="2.4" fill="#000"/>
    <path d="M36,47 L40,50 L44,47" fill="none" stroke="#000" stroke-width="2"/></mask>
  <circle cx="40" cy="42" r="11" mask="url(#face)"/>"""


MOTIFS = {"ottoman": ottoman, "mongol": mongol, "byzantine": byzantine, "england": england}


def svg(body: str) -> str:
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128" fill="{INK}">{body}\n</svg>\n'


def rasterise(src: Path, out: Path, size: int):
    subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), "-o", str(out), str(src)], check=True)


def banner(motif: Image.Image, cloth, size=(220, 300)) -> Image.Image:
    """`motif` in gold on a swallow-tailed banner of `cloth`, as a banner would carry it."""
    w, h = size
    img = Image.new("RGBA", size, (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    shape = [(0, 0), (w, 0), (w, h), (w // 2, h - 60), (0, h)]
    d.polygon(shape, fill=cloth, outline=(40, 28, 18), width=4)
    d.rectangle((0, 0, w, 14), fill=(176, 132, 52))
    gold = Image.new("RGBA", motif.size, (226, 182, 72, 255))
    gold.putalpha(motif.getchannel("A"))
    img.alpha_composite(gold, ((w - motif.width) // 2, 50))
    return img


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    masks = {}
    for nation, draw in MOTIFS.items():
        src = OUT / f"{nation}.svg"
        src.write_text(svg(draw()))
        rasterise(src, OUT / f"{nation}.png", 128)
        rasterise(src, OUT / f"{nation}@64.png", 64)
        big = OUT / f"{nation}_sheet.png"
        rasterise(src, big, 170)
        masks[nation] = Image.open(big).convert("RGBA")
        big.unlink()
        print(f"  {nation}: {src.relative_to(REPO)}, 128 and 64 px")

    # The sheet: each motif on a blue and a red player's banner, and its 64 px mask, white on
    # the panel's dark wood, at true size.
    panel = (52, 38, 26, 255)
    sheet = Image.new("RGBA", (4 * 480, 420), (110, 122, 84, 255))
    for i, nation in enumerate(MOTIFS):
        x = i * 480 + 10
        for j, cloth in enumerate(((4, 67, 255), (200, 30, 30))):
            sheet.alpha_composite(banner(masks[nation], cloth), (x + j * 230, 10))
        tile = Image.new("RGBA", (84, 84), panel)
        small = Image.open(OUT / f"{nation}@64.png").convert("RGBA")
        tile.alpha_composite(small, (10, 10))
        sheet.alpha_composite(tile, (x + 188, 326))
    sheet.save(SHEET)
    print(f"  sheet: {SHEET.relative_to(REPO)}")


if __name__ == "__main__":
    main()
