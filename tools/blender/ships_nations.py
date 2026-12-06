"""The nations' ships: the common hulls (blockout.SHIPS) under each nation's sail pattern and flag
(design document, section 8: "ulusa göre yelken deseni ve sancak"; their colours from the
moodboards).

- **Ottomans.** White stripes down the sails, as the galleys of the Tersane ran them; a long
  swallow-tailed flag under a gilded *alem*.
- **Byzantines.** A gold cross on the square sails and a purple hem along the lateens; the flag a
  *labarum*: a square banner hung from a crossbar, a gilded ball over it.
- **England.** A white cross the breadth of the square sails, a white band across the lateens; the
  flag a long tapering pennant with a white hoist.
- **Mongols.** Battened sails, as the junks of their fleets: dark battens across every sail; the
  flag a *tuğ*, a black horsetail standard under a gilded point.

    blender --background --factory-startup --python tools/blender/ships_nations.py -- [nation ...]

builds each nation's seven ships through the whole pipeline (build_models.build_one: checked as
ships, exported) into assets/models/<nation>/, where the game finds them for that nation's owner,
and renders them a nation to a row (docs/art/nation-ships.png). Exits 1 if any fails.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import blockout  # noqa: E402
import build_models  # noqa: E402
import sov  # noqa: E402
from blockout import PLAYER, Rigging  # noqa: E402

#: How much thicker than the sail its pattern is: a hair proud of each face.
PROUD = 0.12
GOLD = "gold_trim"
WHITE = "whitewash"


def stripes(swatch, count):
    """`count` vertical stripes of `swatch` down a square sail, a tenth of its width each."""
    def draw(b, x, top, width, drop):
        for i in range(count):
            y = width * ((i + 1) / (count + 1) - 0.5)
            b.box((PROUD, width * 0.1, drop * 0.96), (x, y, top - drop / 2), swatch)
    return draw


def foot_band(swatch, rise=0.25, depth=0.16):
    """A band of `swatch` along a lateen's foot, `rise` above it."""
    def draw(b, a, f, foot, height):
        length = (f - a) * 0.72
        b.box((length, PROUD * 0.6, depth), (a + (f - a) * 0.4, 0, foot + rise), swatch)
    return draw


def cross(swatch, bar=0.13, arm_at=0.4):
    """A cross of `swatch` on a square sail: an upright the sail's drop, an arm across it
    `arm_at` of the way down, each `bar` of the width broad."""
    def draw(b, x, top, width, drop):
        b.box((PROUD, width * bar, drop * 0.96), (x, 0, top - drop / 2), swatch)
        b.box((PROUD, width * 0.96, width * bar), (x, 0, top - drop * arm_at), swatch)
    return draw


def battens(swatch, count):
    """`count` dark battens across a square sail, evenly down it."""
    def draw(b, x, top, width, drop):
        for i in range(count):
            b.box((PROUD + 0.04, width + 0.1, 0.07), (x, 0, top - drop * (i + 1) / (count + 1)), swatch)
    return draw


def lateen_battens(swatch, count):
    """Battens across a lateen, each as long as the triangle is wide at its height."""
    def draw(b, a, f, foot, height):
        for i in range(count):
            k = (i + 1) / (count + 1)
            span = (f - a) * (1 - k) * 0.85
            b.box((span, PROUD * 0.6, 0.07), (a + (f - a) * 0.12 * k + span / 2 + (f - a) * 0.05, 0, foot + height * k), swatch)
    return draw


def swallowtail(b, x, top, size):
    """A long swallow-tailed flag in the player's colour, a gilded alem over the masthead."""
    length, depth = size[0] * 1.6, size[1]
    for z, tilt in ((top - depth * 0.3, 6), (top - depth * 0.7, -6)):
        b.box((length, 0.04, depth * 0.42), (x - length / 2, 0, z), PLAYER, rot=(0, tilt, 0))
    b.ball(0.1, (x, 0, top + 0.12), GOLD)


def labarum(b, x, top, size):
    """A square banner in the player's colour hung from a crossbar, a gilded ball over it."""
    side = max(size) * 0.9
    b.box((0.04, side * 1.1, 0.05), (x, 0, top), "dark_timber")  # the crossbar, across the ship
    b.box((0.04, side, side), (x, 0, top - side / 2 - 0.03), PLAYER)
    b.box((0.05, side * 0.9, 0.08), (x, 0, top - side + 0.05), GOLD)  # its gilded hem
    b.ball(0.1, (x, 0, top + 0.12), GOLD)


def long_pennant(b, x, top, size):
    """A long pennant in the player's colour tapering aft, a white band at its hoist."""
    length, depth = size[0] * 2.0, size[1]
    b.prism([(x - length, top - depth * 0.45), (x, top - depth), (x, top)], 0.04, (0, 0, 0), PLAYER)
    b.box((0.18, 0.06, depth), (x - 0.09, 0, top - depth / 2), WHITE)


def tug(b, x, top, size):
    """A tuğ: a short staff over the masthead, a black horsetail hanging from a gilded point."""
    b.cylinder(0.03, 0.6, (x, 0, top + 0.3), "dark_timber", segments=4)
    b.cylinder(0.04, 0.22, (x, 0, top + 0.68), GOLD, segments=4, top=0.0)
    b.cylinder(0.22, 0.55, (x, 0, top + 0.28), "horsehair", segments=6, top=0.05)
    b.box((size[0], 0.04, size[1] * 0.8), (x - size[0] / 2, 0, top - size[1] / 2), PLAYER)


RIGGINGS = {
    "ottoman": Rigging(square=stripes("ottoman_plaster", 3), lateen=foot_band("ottoman_plaster"), flag=swallowtail, nation="ottoman"),
    "byzantine": Rigging(square=cross(GOLD), lateen=foot_band("imperial_purple", rise=0.12, depth=0.2), flag=labarum, nation="byzantine"),
    "england": Rigging(square=cross(WHITE, bar=0.14, arm_at=0.5), lateen=foot_band(WHITE, rise=0.6), flag=long_pennant, nation="england"),
    "mongol": Rigging(square=battens("horsehair", 4), lateen=lateen_battens("horsehair", 4), flag=tug, nation="mongol"),
}


def render(nations, out: Path):
    """Each nation's ships in a row. A file holds one `atlas` material (blockout.atlas_material), and
    these sample several nations' atlases: each nation gets its own copy, pinned to its atlas."""
    import atlas
    import bpy
    import sheet

    scene = sov.reset_scene()
    objs = []
    for nation in nations:
        mat = None
        for name in blockout.SHIPS:
            obj = blockout.build_ship(name, RIGGINGS[nation])
            if mat is None:
                mat = obj.data.materials[0].copy()
                mat.name = f"atlas_{nation}_sheet"
                for node in mat.node_tree.nodes:
                    if node.type == "TEX_IMAGE":
                        node.image = bpy.data.images.load(str(atlas.out(nation)), check_existing=True)
            obj.data.materials[0] = mat
            objs.append(obj)
    sheet.render_sheet(scene, objs, out, per_row=len(blockout.SHIPS))


def main():
    nations = sov.args() or list(RIGGINGS)
    prints = build_models.footprints()
    failed = []
    for nation in nations:
        rigging = RIGGINGS[nation]
        for name in blockout.SHIPS:
            if not build_models.build_one(name, prints, make=lambda n, r=rigging: blockout.build_ship(n, r), folder=nation, kind="ship"):
                failed.append(f"{nation}/{name}")
    render(nations, sov.REPO / "docs/art/nation-ships.png")
    total = len(nations) * len(blockout.SHIPS)
    print(f"built {total - len(failed)} of {total}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
