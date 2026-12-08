"""The attack alert's edge arrow (design document, section 11: "Saldırı uyarısı ekranın kenarında
yön oku olarak görünür"): a dart pointing right — the HUD turns it toward the fight — in the alarm's
red, edged in the panels' brass, lit from the top left as the rest of the HUD is.

Drawn as vector shapes on a 128-unit square:

    assets/ui/frame/alert_arrow.svg       the drawing
    assets/ui/frame/alert_arrow.png       128 px
    assets/ui/frame/alert_arrow@64.png    64 px, what the HUD loads

and a sheet of it at the HUD's sizes, turned eight ways, over the ground's green and a dark
panel (docs/art/alert-arrow.png).

    python3 tools/ui/alert_arrow.py

Needs rsvg-convert (librsvg) and Pillow.
"""

import subprocess
from io import BytesIO
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parents[2]
OUT = REPO / "assets/ui/frame"
SHEET = REPO / "docs/art/alert-arrow.png"

# The alarm's red, lit and shaded; the frame's brass and the wood's dark for the outline.
RED_LIGHT, RED, RED_DARK = "#f0745c", "#c8352a", "#6e140d"
BRASS_LIGHT, BRASS, BRASS_DARK, OUTLINE = "#e6c98f", "#b08d57", "#6f5229", "#24180e"

# The dart: its tip, the two barbs, the notch at the back.
TIP = (116, 64)
BARBS = ((20, 18), (20, 110))
NOTCH = (46, 64)


def dart():
    (tx, ty), ((ax, ay), (bx, by)), (nx, ny) = TIP, BARBS, NOTCH
    return f"M {tx},{ty} L {ax},{ay} L {nx},{ny} L {bx},{by} Z"


def svg():
    (tx, ty), ((ax, ay), _), (nx, ny) = TIP, BARBS, NOTCH
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128">
  <defs>
    <linearGradient id="red" x1="0" y1="0" x2="0.4" y2="1">
      <stop offset="0" stop-color="{RED_LIGHT}"/>
      <stop offset="0.5" stop-color="{RED}"/>
      <stop offset="1" stop-color="{RED_DARK}"/>
    </linearGradient>
    <linearGradient id="brass" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="{BRASS_LIGHT}"/>
      <stop offset="0.45" stop-color="{BRASS}"/>
      <stop offset="1" stop-color="{BRASS_DARK}"/>
    </linearGradient>
  </defs>
  <path d="{dart()}" transform="translate(3,4)" fill="#000" opacity="0.45" stroke="#000" stroke-width="12" stroke-linejoin="round"/>
  <path d="{dart()}" fill="none" stroke="{OUTLINE}" stroke-width="15" stroke-linejoin="round"/>
  <path d="{dart()}" fill="url(#red)" stroke="url(#brass)" stroke-width="9" stroke-linejoin="round"/>
  <path d="M {ax + 9},{ay + 14} L {nx + 4},{ny - 2} L {tx - 16},{ty - 2}" fill="none" stroke="{RED_LIGHT}" stroke-width="3" stroke-linecap="round" opacity="0.8"/>
</svg>
"""


def render(svg_path, px):
    out = subprocess.run(["rsvg-convert", "-w", str(px), "-h", str(px), str(svg_path)], check=True, capture_output=True)
    return Image.open(BytesIO(out.stdout)).convert("RGBA")


def sheet(arrow):
    """Eight turns at the HUD's 56 px and two at a phone's 72, on the ground and on a panel."""
    img = Image.new("RGBA", (720, 220), "#6f7a4c")
    panel = Image.new("RGBA", (720, 110), (0x2a, 0x1d, 0x12, 255))
    img.alpha_composite(panel, (0, 110))
    for row, y in enumerate((27, 137)):
        for i in range(8):
            k = arrow.resize((56, 56), Image.LANCZOS).rotate(-45 * i, resample=Image.BICUBIC, expand=False)
            img.alpha_composite(k, (20 + i * 70, y))
        for i in range(2):
            k = arrow.resize((72, 72), Image.LANCZOS).rotate(-90 * i * (row + 1), resample=Image.BICUBIC)
            img.alpha_composite(k, (580 + i * 70, y - 8))
    return img


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / "alert_arrow.svg"
    path.write_text(svg())
    big = render(path, 128)
    big.save(OUT / "alert_arrow.png")
    render(path, 64).save(OUT / "alert_arrow@64.png")
    sheet(big).save(SHEET)
    print(f"wrote {OUT.relative_to(REPO)}/alert_arrow.svg, .png, @64.png and {SHEET.relative_to(REPO)}")


if __name__ == "__main__":
    main()
