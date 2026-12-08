"""Icons for a technology's later tiers (the blacksmith's second and third: `fletching_2`,
`fletching_3`): the first tier's own icon with a brass badge at its lower right carrying the
tier's Roman numeral — "the same, further".

    python3 tools/ui/tier_icons.py

Reads `assets/ui/icons/<tech>.png` (128 px) for every technology in data/techs.ron whose id ends
in `_2` or `_3` and whose first tier has an icon, and writes `<tech>_<n>.png` and `@64`. Drawn
rather than generated, as the upgrade lines' are (`line_icons.py`, whose badge this is): one with
the rest, and costs nothing.
"""

import re
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
ICONS = ROOT / "assets/ui/icons"
SIZES = (128, 64)
#: The badge, in the 128 px icon: a disc of this radius at this centre (the line icons' place).
CENTRE, RADIUS = (100, 100), 24
BRASS, BRASS_DARK, OUTLINE = (214, 170, 72, 255), (150, 108, 38, 255), (52, 34, 20, 255)


def numeral(d: ImageDraw.ImageDraw, cx: int, cy: int, tier: int, k: int):
    """The tier's Roman numeral as upright bars with serifs, drawn: two or three, centred."""
    bar_w, bar_h, gap, serif = 4 * k, 18 * k, 3 * k, 2 * k
    across = tier * bar_w + (tier - 1) * gap
    left = cx - across // 2
    top = cy - bar_h // 2
    for i in range(tier):
        x = left + i * (bar_w + gap)
        d.rectangle((x, top, x + bar_w, top + bar_h), fill=OUTLINE)
    # Serifs top and bottom, joined across the bars as a numeral is cut on a coin.
    d.rectangle((left - serif, top - serif, left + across + serif, top + serif), fill=OUTLINE)
    d.rectangle((left - serif, top + bar_h - serif, left + across + serif, top + bar_h + serif), fill=OUTLINE)


def badge(icon: Image.Image, tier: int) -> Image.Image:
    # Drawn at 4× and shrunk, for smooth edges.
    k = 4
    big = icon.resize((icon.width * k, icon.height * k), Image.Resampling.LANCZOS)
    d = ImageDraw.Draw(big)
    cx, cy, r = CENTRE[0] * k, CENTRE[1] * k, RADIUS * k
    d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=OUTLINE)
    r2 = r - 3 * k
    d.ellipse((cx - r2, cy - r2, cx + r2, cy + r2), fill=BRASS_DARK)
    r3 = r2 - 3 * k
    d.ellipse((cx - r3, cy - r3, cx + r3, cy + r3), fill=BRASS)
    numeral(d, cx, cy, tier, k)
    return big.resize(icon.size, Image.Resampling.LANCZOS)


def tiers() -> list[tuple[str, str, int]]:
    """(the tier's id, the first tier's id, the tier) for every later tier in techs.ron."""
    ids = re.findall(r'\n        id: "([a-z_0-9]+)"', (ROOT / "data/techs.ron").read_text())
    found = []
    for tech in ids:
        m = re.fullmatch(r"(.+)_([23])", tech)
        if m and m.group(1) in ids:
            found.append((tech, m.group(1), int(m.group(2))))
    return found


def main():
    for tech, first, tier in tiers():
        source = ICONS / f"{first}.png"
        if not source.exists():
            print(f"{tech}: {first} has no icon; left out")
            continue
        out = badge(Image.open(source).convert("RGBA"), tier)
        for size in SIZES:
            path = ICONS / (f"{tech}.png" if size == SIZES[0] else f"{tech}@{size}.png")
            out.resize((size, size), Image.Resampling.LANCZOS).save(path, optimize=True)
        print(f"{tech}: {first} with a badge of {'I' * tier}")


if __name__ == "__main__":
    main()
