"""Icons for the technologies that have none of their own (roadmap phase 7, "Son simge seti"): what
a technology is about — the unit, the building or the ship it improves, by that thing's own icon —
with a brass badge at its lower right carrying a four-pointed star: "better". The tiers' numerals
(`tier_icons.py`) and the upgrade lines' chevrons (`line_icons.py`) are the badge's other glyphs.

    python3 tools/ui/tech_icons.py

Reads `assets/ui/icons/<subject>.png` (128 px) for each technology in TECHS and writes
`<tech>.png` and `@64`. Drawn rather than generated: one with the rest, and costs nothing.
"""

from pathlib import Path

from PIL import Image, ImageDraw

ICONS = Path(__file__).resolve().parents[2] / "assets/ui/icons"
#: technology id → the icon of what it is about.
TECHS = {
    # The barracks, the stable, the archery range.
    "drill": "militia",
    "mobilisation": "spearman",
    "shoeing": "light_cavalry",
    "bloodline": "heavy_cavalry",
    "thumb_ring": "archer",
    # The foundry and the siege workshop.
    "gunpowder_casting": "cannon",
    "matchlock": "rifleman",
    "steel_casting": "field_gun",
    "siege_engineering": "mangonel",
    # The town center.
    "watch_lantern": "watch_tower",
    "divan": "kulliye",
    "post_relays": "scout",
    "telegraph_network": "telegraph_tower",
    # The university.
    "architecture": "town_center",
    "ballistics": "crossbowman",
    "murder_holes": "stone_tower",
    "hot_oil": "stone_gate",
    "chemistry": "foundry",
    # The temple.
    "holy_banner": "standard_bearer",
    "healing_mastery": "priest",
    # The castle: each nation's own and the shared ones.
    "fortified_bastions": "castle",
    "devshirme": "janissary",
    "imperial_gunners": "shahi_cannon",
    "tumen": "keshik",
    "theodosian_walls": "stone_wall",
    "statute_of_archery": "longbowman",
    "magna_carta": "villager",
    # The market.
    "tax_ledger": "market",
    "banking": "caravan",
    # The station.
    "switch": "wagon_rail",
    "iron_rail": "horse_wagon",
    "steam_engine": "steam_locomotive",
    # The harbour and the dockyard.
    "fishing_net": "fishing_boat",
    "compass": "transport",
    "merchant_fleet": "trade_ship",
    "caulking": "dockyard",
    "long_oars": "galley",
    "naval_gunnery": "galleon",
    "steam_ship": "steam_frigate",
    # The factory.
    "mass_production": "factory",
}
SIZES = (128, 64)
#: The badge, in the 128 px icon: the line icons' disc, place and brass.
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
    # The star: four long points and four short between them.
    long, short = 13 * k, 4 * k
    points = []
    for i in range(8):
        reach = long if i % 2 == 0 else short
        # (pointing up first, clockwise)
        import math

        a = math.pi / 2 - i * math.pi / 4
        points.append((cx + reach * math.cos(a), cy - reach * math.sin(a)))
    d.polygon(points, fill=OUTLINE)
    return big.resize(icon.size, Image.Resampling.LANCZOS)


def main():
    for tech, subject in TECHS.items():
        source = ICONS / f"{subject}.png"
        if not source.exists():
            print(f"{tech}: {subject} has no icon; left out")
            continue
        out = badge(Image.open(source).convert("RGBA"))
        for size in SIZES:
            path = ICONS / (f"{tech}.png" if size == SIZES[0] else f"{tech}@{size}.png")
            out.resize((size, size), Image.Resampling.LANCZOS).save(path, optimize=True)
        print(f"{tech}: {subject} with the star")


if __name__ == "__main__":
    main()
