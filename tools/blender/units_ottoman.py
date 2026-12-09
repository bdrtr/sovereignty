"""The Ottoman dress of the common units: the same bodies, skeletons and clips, Ottoman headgear,
shields and cloth (design document: nation variants of the common units).

- **Headgear.** Workers and archers wear the *külah*, a tall felt cap, wound with a white *sarık*;
  a bare head becomes a turban; a soldier's helmet the *çiçak*: a pointed steel helmet with a
  turban wound round its brim, a nasal and a mail drop at the back.
- **Shield.** The round *kalkan*, domed, a gilded rim and boss, its field in the owner's colour.
- **Cloth.** A kaftan's skirt in the owner's colour below the tunic, an ochre sash at the waist;
  the long swordsman's plume is the *sorguç*, a jewel and a white feather at the helmet's front.
- **Banner.** The *sancak*: a long swallow-tailed flag in the owner's colour under a gilded *alem*.
- **Uniform.** The rifleman and the dragoon of the Tanzimat army wear the crimson *fes* with its
  black tassel, on foot and mounted; the coat keeps its tails.
- **Priest.** The imam: a great white *sarık* round a white cap, a short beard, a dark *cübbe* open
  over the robe, an ochre sash, a plain staff.

    blender --background --factory-startup --python tools/blender/units_ottoman.py -- [name ...]

builds each dressed unit into assets/models/ottoman/ and renders the common and the Ottoman side by
side (docs/art/ottoman-units.png): `dressed.run`.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import dressed  # noqa: E402
from blockout import PLAYER, Dress  # noqa: E402

TURBAN = "whitewash"
FELT = "ottoman_tile"
SASH = "ottoman_ochre"
GOLD = "gold_trim"
STEEL = "steel"
IRON = "iron"
FEZ = "berry"
BEARD = "dark_timber"
CUBBE = "dark_timber"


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


def banner(b, x, top):
    """The *sancak*: a long flag in the owner's colour, its fly cut into two tails, a gilded ball
    (the *alem*) over the pole."""
    length, depth = 1.2, 0.62
    b.box((0.5, 0.04, depth), (x - 0.27, 0, top - 0.42), PLAYER)
    for z, tilt in ((top - 0.27, 5), (top - 0.57, -5)):
        b.box((length - 0.45, 0.04, depth * 0.4), (x - 0.5 - (length - 0.45) / 2, 0, z), PLAYER, rot=(0, tilt, 0))
    b.ball(0.09, (x, 0, top + 0.08), GOLD)


def uniform(b, z, mounted):
    """The *fes*, on foot or mounted: crimson felt narrowing to a flat crown, a black tassel
    falling from the crown over the back."""
    b.cylinder(0.18, 0.34, (0, 0.01, z + 0.1), FEZ, segments=8, top=0.15)
    b.cylinder(0.025, 0.03, (0, 0.01, z + 0.28), IRON, segments=4)  # the tassel's knot
    b.box((0.05, 0.05, 0.24), (0, 0.085, z + 0.17), IRON, rot=(28, 0, 0))  # the tassel


def cleric(b):
    """The imam: a great white *sarık* wound round a white cap, a short dark beard, a dark *cübbe*
    open over the robe, an ochre sash; a plain staff with a turned knob."""
    with b.bone("head"):
        turban(b, 2.2, 0.26)
        b.cylinder(0.15, 0.14, (0, 0, 2.33), TURBAN, segments=8, top=0.12)  # the cap's crown
        b.box((0.2, 0.1, 0.18), (0, -0.14, 1.97), BEARD)
    with b.bone("spine"):
        for x in (-0.17, 0.17):
            b.box((0.14, 0.3, 0.85), (x, 0, 1.38), CUBBE)  # the cübbe's open fronts
    with b.bone("hips"):
        b.cylinder(0.275, 0.1, (0, 0, 1.03), SASH, segments=8)
    with b.bone("upper_arm.R"):
        b.cylinder(0.05, 0.1, (-0.38, 0, 2.63), BEARD, segments=6, top=0.03)


OTTOMAN = Dress(cap=cap, helmet=helmet, bare=bare, shield=shield, plume=plume, robe=robe, banner=banner, uniform=uniform, cleric=cleric,
                belt=SASH, nation="ottoman")


if __name__ == "__main__":
    dressed.run(OTTOMAN)
