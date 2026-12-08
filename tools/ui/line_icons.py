"""Icons for the upgrade-line technologies: the unit a line turns into, with a brass badge of two
upward chevrons at its lower right — "these become those".

    python3 tools/ui/line_icons.py

Reads `assets/ui/icons/<unit>.png` (128 px, cut by `cut_icons.py`) and writes
`assets/ui/icons/<unit>_line.png` and `@64`, one per technology in LINES. Drawn rather than
generated: the unit's own icon keeps them one with the rest, and costs nothing.
"""

from pathlib import Path

from PIL import Image, ImageDraw

ICONS = Path(__file__).resolve().parents[2] / "assets/ui/icons"
#: technology id → the unit it makes.
LINES = {
    "spearman_line": "spearman",
    "pikeman_line": "pikeman",
    "long_swordsman_line": "long_swordsman",
    "crossbowman_line": "crossbowman",
    "cavalry_company_line": "cavalry_company",
    # The Empire age's lines (phase 7), their units' icons drawn from the models.
    "halberdier_line": "halberdier",
    "guard_line": "guard",
    "heavy_crossbowman_line": "heavy_crossbowman",
    "elite_light_cavalry_line": "elite_light_cavalry",
    "armoured_cavalry_line": "armoured_cavalry",
    # Firearm Reform turns those lines' units into riflemen: the rifleman, "these become those".
    "firearm_reform": "rifleman",
}
SIZES = (128, 64)
#: The badge, in the 128 px icon: a disc of this radius at this centre.
CENTRE, RADIUS = (100, 100), 24
BRASS, BRASS_DARK, OUTLINE = (214, 170, 72, 255), (150, 108, 38, 255), (52, 34, 20, 255)


def badge(icon: Image.Image) -> Image.Image:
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
    for dy in (-6 * k, 6 * k):  # two chevrons, pointing up
        w, h, t = 12 * k, 8 * k, 4 * k
        top = cy + dy - h // 2
        pts = [(cx - w, top + h), (cx, top), (cx + w, top + h), (cx + w - t, top + h + t // 2), (cx, top + t), (cx - w + t, top + h + t // 2)]
        d.polygon(pts, fill=OUTLINE)
    return big.resize(icon.size, Image.Resampling.LANCZOS)


def main():
    for tech, unit in LINES.items():
        icon = Image.open(ICONS / f"{unit}.png").convert("RGBA")
        out = badge(icon)
        for size in SIZES:
            path = ICONS / (f"{tech}.png" if size == SIZES[0] else f"{tech}@{size}.png")
            out.resize((size, size), Image.Resampling.LANCZOS).save(path, optimize=True)
        print(f"{tech}: {unit} with the badge")


if __name__ == "__main__":
    main()
