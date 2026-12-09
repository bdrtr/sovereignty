"""The attack alert's edge arrow (design document, section 11: "Saldırı uyarısı ekranın kenarında
yön oku olarak görünür"): a dart pointing right — the HUD turns it toward the fight — in the alarm's
red, flat as the icons are (its upper half a lighter red), rimmed in the glass's dark so it stands
off any ground.

Drawn as vector shapes on a 128-unit square:

    assets/ui/frame/alert_arrow.svg       the drawing
    assets/ui/frame/alert_arrow.png       128 px
    assets/ui/frame/alert_arrow@64.png    64 px, what the HUD loads

and a sheet of it at the HUD's sizes, turned eight ways, over the ground's green and the
glass (docs/art/alert-arrow.png).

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

# The alarm's red, the lighter red of its upper half, and the glass's dark for the rim that keeps
# it apart from whatever ground it lies on (tools/ui/flat/kit.py's palette).
RED_LIGHT, RED, RIM = "#f47a71", "#ef6058", "#141922"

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
  <path d="{dart()}" fill="{RIM}" stroke="{RIM}" stroke-width="14" stroke-linejoin="round"/>
  <path d="{dart()}" fill="{RED}" stroke="{RED}" stroke-width="4" stroke-linejoin="round"/>
  <path d="M {tx},{ty} L {ax},{ay} L {nx},{ny} Z" fill="{RED_LIGHT}"/>
</svg>
"""


def render(svg_path, px):
    out = subprocess.run(["rsvg-convert", "-w", str(px), "-h", str(px), str(svg_path)], check=True, capture_output=True)
    return Image.open(BytesIO(out.stdout)).convert("RGBA")


def sheet(arrow):
    """Eight turns at the HUD's 56 px and two at a phone's 72, on the ground and on a panel."""
    img = Image.new("RGBA", (720, 220), "#6f7a4c")
    panel = Image.new("RGBA", (720, 110), (0x14, 0x19, 0x22, 255))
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
