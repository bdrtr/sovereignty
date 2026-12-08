"""The tutorial's arrow (roadmap, phase 7: "Eğitim için vurgu oku ve ipucu kutusu görselleri"): a
broad arrow with a shaft pointing right — the HUD turns it down over what the step is about, or
toward it from the screen's edge — in bright gold, so it reads as the guide's and not as the attack
alert's red dart; outlined in the wood's dark, lit from the top left as the rest of the HUD is.

Drawn as vector shapes on a 128-unit square:

    assets/ui/frame/guide_arrow.svg       the drawing
    assets/ui/frame/guide_arrow.png       128 px
    assets/ui/frame/guide_arrow@64.png    64 px, what the HUD loads

and a sheet of it at the HUD's sizes: turned down and four ways, over the ground's green, the
wood's dark and the parchment (docs/art/guide-arrow.png).

    python3 tools/ui/guide_arrow.py

Needs rsvg-convert (librsvg) and Pillow.
"""

import subprocess
from io import BytesIO
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parents[2]
OUT = REPO / "assets/ui/frame"
SHEET = REPO / "docs/art/guide-arrow.png"

# The guide's gold, lit and shaded; the parchment for the light on its top edge; the wood's dark
# for the outline.
GOLD_LIGHT, GOLD, GOLD_DARK = "#ffe9a6", "#e7b347", "#8e5f16"
SHINE, OUTLINE = "#fff6d8", "#24180e"

# The arrow: its tip, the head's two corners, the shaft's ends and width.
TIP = (118, 64)
HEAD_BACK, HEAD_HALF = 66, 46
SHAFT_BACK, SHAFT_HALF = 14, 17


def arrow():
    tx, ty = TIP
    return (
        f"M {tx},{ty} L {HEAD_BACK},{ty - HEAD_HALF} L {HEAD_BACK},{ty - SHAFT_HALF} "
        f"L {SHAFT_BACK},{ty - SHAFT_HALF} L {SHAFT_BACK},{ty + SHAFT_HALF} L {HEAD_BACK},{ty + SHAFT_HALF} "
        f"L {HEAD_BACK},{ty + HEAD_HALF} Z"
    )


def svg():
    tx, ty = TIP
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128">
  <defs>
    <linearGradient id="gold" x1="0" y1="0" x2="0.3" y2="1">
      <stop offset="0" stop-color="{GOLD_LIGHT}"/>
      <stop offset="0.5" stop-color="{GOLD}"/>
      <stop offset="1" stop-color="{GOLD_DARK}"/>
    </linearGradient>
  </defs>
  <path d="{arrow()}" transform="translate(3,4)" fill="#000" opacity="0.45" stroke="#000" stroke-width="12" stroke-linejoin="round"/>
  <path d="{arrow()}" fill="none" stroke="{OUTLINE}" stroke-width="12" stroke-linejoin="round"/>
  <path d="{arrow()}" fill="url(#gold)" stroke="{GOLD_DARK}" stroke-width="3" stroke-linejoin="round"/>
  <path d="M {SHAFT_BACK + 5},{ty - SHAFT_HALF + 5} L {HEAD_BACK + 4},{ty - SHAFT_HALF + 5} M {HEAD_BACK + 5},{ty - HEAD_HALF + 12} L {tx - 14},{ty - 3}"
        fill="none" stroke="{SHINE}" stroke-width="3.5" stroke-linecap="round" opacity="0.85"/>
</svg>
"""


def render(svg_path, px):
    out = subprocess.run(["rsvg-convert", "-w", str(px), "-h", str(px), str(svg_path)], check=True, capture_output=True)
    return Image.open(BytesIO(out.stdout)).convert("RGBA")


def sheet(big):
    """Down, at the HUD's 48 px and a phone's 64, and four ways at 48, over each ground it meets."""
    grounds = [("#6f7a4c", 0), ("#2a1d12", 1), ("#d9c79c", 2)]
    img = Image.new("RGBA", (560, 3 * 100), "#000")
    for colour, row in grounds:
        band = Image.new("RGBA", (560, 100), colour)
        img.alpha_composite(band, (0, row * 100))
        y = row * 100
        for i, px in enumerate((48, 64)):
            a = big.resize((px, px), Image.LANCZOS).rotate(-90, resample=Image.BICUBIC)
            img.alpha_composite(a, (20 + i * 80, y + (100 - px) // 2))
        for i in range(4):
            a = big.resize((48, 48), Image.LANCZOS).rotate(-90 * i, resample=Image.BICUBIC)
            img.alpha_composite(a, (200 + i * 80, y + 26))
    return img


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / "guide_arrow.svg"
    path.write_text(svg())
    big = render(path, 128)
    big.save(OUT / "guide_arrow.png")
    render(path, 64).save(OUT / "guide_arrow@64.png")
    sheet(big).save(SHEET)
    print(f"wrote {OUT.relative_to(REPO)}/guide_arrow.svg, .png, @64.png and {SHEET.relative_to(REPO)}")


if __name__ == "__main__":
    main()
