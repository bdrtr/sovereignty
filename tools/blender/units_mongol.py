"""The Mongol dress of the common units: the same bodies, skeletons and clips, the dress of the steppe
(design document: nation variants of the common units).

- **Headgear.** Workers and archers wear the *malgai*, a peaked felt crown — the owner's colour on a
  worker, red on an archer — in a broad upturned brim of fur, a red knot at its tip; a soldier a
  steel bowl helmet under a tall spike with a red tuft, leather flaps over the nape and the ears.
  A bare head is shaven but for two black braids hanging behind the ears.
- **Shield.** A small round shield of wicker bound in hide, its face in the owner's colour, an iron
  boss.
- **Cloth.** The *deel*, a long robe in the owner's colour to the shin, its edge trimmed in orange
  down the front, and an orange sash; the plume is a black horsehair tassel falling back from the
  helmet's spike.
- **Banner.** The *tuğ*: a gilded point over a ring of black horsehair hanging round the pole, a
  pennant in the owner's colour under it.
- **Uniform.** The Bogd Khan's soldiers, after 1911: the rifleman and the dragoon in the red
  *malgai* with a brass badge on its fur brim; on foot the *deel* and its sash below the coat in
  place of its tails.
- **Priest.** A lama: the yellow crested hat, a red shawl over the left shoulder, a gilded point
  on his staff.

    blender --background --factory-startup --python tools/blender/units_mongol.py -- [name ...]

builds each dressed unit into assets/models/mongol/ and renders the common and the Mongol side by
side (docs/art/mongol-units.png): `dressed.run`.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import dressed  # noqa: E402
from blockout import PLAYER, Dress  # noqa: E402

FUR = "rawhide"
RED = "mongol_red"
HIDE = "rawhide"
HAIR = "horsehair"
SASH = "ger_door"
STEEL = "steel"
IRON = "iron"
YELLOW = "thatch"


def cap(b, z, size, swatch):
    """The *malgai*: a peaked crown in the hood's swatch (the owner's colour on a worker, red felt
    otherwise), a fur brim turned up round it, a red knot at the tip."""
    radius = size[0]
    crown = swatch if swatch == PLAYER else RED
    b.cylinder(radius * 0.86, 0.3, (0, 0.01, z + 0.09), crown, segments=8, top=radius * 0.3)
    b.cylinder(radius * 1.08, 0.12, (0, 0.01, z - 0.03), FUR, segments=10, top=radius * 1.26)
    b.ball(0.045, (0, 0.01, z + 0.26), RED)


def helmet(b, z, size):
    """A steel bowl under a tall spike with a red tuft, leather flaps over the nape and the ears."""
    radius, height, _ = size
    b.dome(radius, (0, 0, z - 0.06), STEEL, rise=height * 0.9)
    tip = z - 0.06 + height * 0.9
    b.cylinder(0.05, 0.07, (0, 0, tip + 0.02), RED, segments=6, top=0.03)  # the tuft
    b.cylinder(0.022, 0.24, (0, 0, tip + 0.14), STEEL, segments=4, top=0.0)  # the spike
    b.box((0.4, 0.05, 0.28), (0, radius + 0.01, z - 0.2), HIDE)  # over the nape
    for x in (-radius - 0.01, radius + 0.01):
        b.box((0.05, 0.22, 0.24), (x, 0.04, z - 0.19), HIDE)  # over the ears


def bare(b, z):
    """A shaven head but for two black braids hanging behind the ears to the shoulders."""
    for x in (-0.18, 0.18):
        b.box((0.07, 0.07, 0.26), (x, 0.05, z - 0.22), HAIR)


def shield(b, loc, size):
    """A small round shield on the left arm, facing out (+X): wicker bound in hide, the owner's
    colour on its face, an iron boss."""
    radius = min(size[1], size[2]) * 0.42
    x, y, z = loc
    b.cylinder(radius + 0.04, 0.04, (x - 0.02, y, z), HIDE, rot=(0, 90, 0), segments=10)
    b.cylinder(radius, 0.06, (x + 0.02, y, z), PLAYER, rot=(0, 90, 0), segments=10, top=radius * 0.85)
    b.ball(0.06, (x + 0.07, y, z), IRON)


def plume(b, loc):
    """A black horsehair tassel falling back from a gilded ring."""
    x, y, z = loc
    b.cylinder(0.05, 0.05, (x, y, z - 0.08), "gold_trim", segments=6)
    b.box((0.09, 0.09, 0.38), (x, y + 0.14, z - 0.16), HAIR, rot=(40, 0, 0))


def robe(b, z):
    """The *deel* to the shin, trimmed down the front, and an orange sash."""
    b.box((0.52, 0.32, 0.64), (0, 0, z + 0.69), PLAYER)
    b.box((0.08, 0.02, 0.64), (0.12, -0.165, z + 0.69), SASH)  # the robe's edge
    b.box((0.52, 0.32, 0.11), (0, 0, z + 1.04), SASH)


def banner(b, x, top):
    """The *tuğ*: a gilded point over a ring of black horsehair hanging round the pole, a pennant in
    the owner's colour under it, tapering from the pole."""
    b.cylinder(0.05, 0.26, (x, 0, top + 0.13), "gold_trim", segments=4, top=0.0)
    b.cylinder(0.08, 0.05, (x, 0, top - 0.02), "gold_trim", segments=6)
    b.cylinder(0.26, 0.6, (x, 0, top - 0.33), HAIR, segments=6, top=0.07)
    b.prism([(x - 0.9, top - 0.92), (x, top - 1.15), (x, top - 0.68)], 0.04, (0, 0, 0), PLAYER)


def uniform(b, z, mounted):
    """The red *malgai*, on foot or mounted, a brass badge at the front of its fur brim."""
    cap(b, z, (0.24, 0.28, 0.05), RED)
    b.box((0.08, 0.03, 0.08), (0, -0.29, z - 0.03), "gold_trim")


def cleric(b):
    """A lama: the yellow crested hat, its tall crest of wool curving forward from the back of the
    crown, its lappets hanging to the shoulders; a red shawl over the left shoulder, across the
    robe; a gilded point on his staff."""
    with b.bone("head"):
        b.dome(0.2, (0, 0.01, 2.14), YELLOW, rise=0.16)
        crest = [(-0.12, 0.0), (0.2, 0.0), (0.16, 0.16), (0.0, 0.34), (-0.2, 0.48), (-0.24, 0.3)]
        b.prism(crest, 0.16, (0, 0, 2.24), YELLOW, turn=90)
        for x in (-0.2, 0.2):
            b.box((0.06, 0.16, 0.42), (x, 0.04, 1.98), YELLOW)  # the lappets
    with b.bone("spine"):
        b.box((0.16, 0.3, 0.95), (0, 0, 1.42), RED, rot=(0, 28, 0))  # the shawl
    with b.bone("upper_arm.R"):
        b.ball(0.06, (-0.38, 0, 2.6), "gold_trim")
        b.cylinder(0.07, 0.22, (-0.38, 0, 2.73), "gold_trim", segments=6, top=0.0)


MONGOL = Dress(cap=cap, helmet=helmet, bare=bare, shield=shield, plume=plume, robe=robe, banner=banner, uniform=uniform, tails=robe,
               cleric=cleric, belt=SASH, nation="mongol")


if __name__ == "__main__":
    dressed.run(MONGOL)
