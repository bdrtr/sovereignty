"""The Ottoman dress of the common units: the same bodies, skeletons and clips, Ottoman headgear,
shields and cloth (design document: nation variants of the common units).

- **Headgear.** Workers and archers wear the *külah*, a tall felt cap, wound with a white *sarık*;
  a bare head becomes a turban; a soldier's helmet the *çiçak*: a pointed steel helmet with a
  turban wound round its brim, a nasal and a mail drop at the back.
- **Shield.** The round *kalkan*, domed, a gilded rim and boss, its field in the owner's colour.
- **Cloth.** A kaftan's skirt in the owner's colour below the tunic, an ochre sash at the waist;
  the long swordsman's plume is the *sorguç*, a jewel and a white feather at the helmet's front.

    blender --background --factory-startup --python tools/blender/units_ottoman.py -- [name ...]

builds each dressed unit through the whole pipeline (build_models.build_one: skinned, animated,
checked, exported) into assets/models/ottoman/, where the game finds it for an Ottoman owner, and
renders the common and the Ottoman side by side (docs/art/ottoman-units.png). Exits 1 if any fails.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import blockout  # noqa: E402
import build_models  # noqa: E402
import sov  # noqa: E402
from blockout import PLAYER, Dress  # noqa: E402

TURBAN = "whitewash"
FELT = "ottoman_tile"
SASH = "ottoman_ochre"
GOLD = "gold_trim"
STEEL = "steel"
IRON = "iron"


def turban(b, z, radius=0.22):
    """A white *sarık* wound round the head: two wraps, the upper one narrower."""
    b.cylinder(radius, 0.13, (0, 0, z - 0.02), TURBAN, segments=8)
    b.cylinder(radius * 0.88, 0.1, (0, 0, z + 0.09), TURBAN, segments=8, rot=(0, 0, 22.5))


def cap(b, z, size, swatch):
    """The *külah* in the hood's swatch (the owner's colour on a worker), felt red otherwise,
    wound with a turban."""
    radius = size[0]
    b.cylinder(radius * 0.7, 0.42, (0, 0, z + 0.14), swatch if swatch == PLAYER else FELT, segments=6, top=radius * 0.45)
    turban(b, z, radius * 0.95)


def helmet(b, z, size):
    """The *çiçak*: a pointed steel helmet, a turban round its brim, a nasal and a mail drop."""
    radius, height, _ = size
    b.cylinder(radius, height * 1.25, (0, 0, z + 0.04), STEEL, segments=8, top=0.02)
    b.cylinder(0.025, 0.22, (0, 0, z + height * 0.62 + 0.14), STEEL, segments=4, top=0.0)  # the spike
    b.cylinder(radius + 0.03, 0.1, (0, 0, z - 0.08), TURBAN, segments=8)
    b.box((0.04, 0.04, 0.2), (0, -radius - 0.02, z - 0.16), STEEL)  # the nasal
    b.box((0.36, 0.06, 0.24), (0, radius - 0.02, z - 0.2), IRON)  # the mail at the back of the neck


def bare(b, z):
    """A turban with a little red crown, on a head the common model leaves bare."""
    turban(b, z)
    b.cylinder(0.13, 0.12, (0, 0, z + 0.18), FELT, segments=6, top=0.1)


def shield(b, loc, size):
    """The round *kalkan* on the left arm, facing out (+X): as tall as the common plate is broad."""
    radius = min(size[1], size[2]) * 0.55
    x, y, z = loc
    b.cylinder(radius + 0.03, 0.05, (x - 0.02, y, z), GOLD, rot=(0, 90, 0), segments=10)  # the rim
    b.cylinder(radius, 0.1, (x + 0.03, y, z), PLAYER, rot=(0, 90, 0), segments=10, top=radius * 0.55)
    b.ball(0.08, (x + 0.1, y, z), GOLD)  # the boss


def plume(b, loc):
    """The *sorguç*: a gilded jewel at the helmet's front holding a white feather, leaning back."""
    x, y, z = loc
    b.box((0.1, 0.05, 0.1), (x, y - 0.22, z - 0.15), GOLD, rot=(0, 45, 0))
    b.box((0.05, 0.06, 0.45), (x, y - 0.2, z + 0.1), TURBAN, rot=(18, 0, 0))


def robe(b, z):
    """A kaftan's skirt below the tunic, to the knee, and an ochre sash at the waist."""
    b.box((0.5, 0.3, 0.42), (0, 0, z + 0.8), PLAYER)
    b.box((0.5, 0.3, 0.12), (0, 0, z + 1.04), SASH)


OTTOMAN = Dress(cap=cap, helmet=helmet, bare=bare, shield=shield, plume=plume, robe=robe, belt=SASH, nation="ottoman")


def render(names, out: Path):
    """The common and the Ottoman of each unit, in pairs, through the game camera."""
    import sheet

    scene = sov.reset_scene()
    objs = []
    for name in names:
        for d in (blockout.COMMON, OTTOMAN):
            obj = blockout.build_unit(name, d)
            obj.name = f"{name}_{d.nation or 'common'}"
            objs.append(obj)
    sheet.render_sheet(scene, objs, out, per_row=8)


def main():
    names = sov.args() or list(blockout.DRESSED)
    prints = build_models.footprints()
    failed = [n for n in names if not build_models.build_one(n, prints, make=lambda n: blockout.build_unit(n, OTTOMAN), folder="ottoman", kind="unit")]
    render(names, sov.REPO / "docs/art/ottoman-units.png")
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
