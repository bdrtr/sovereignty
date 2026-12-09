"""The English dress of the common units: the same bodies, skeletons and clips, the dress of an
Anglo-Norman and Plantagenet army and its people (design document: nation variants of the common
units).

- **Headgear.** A worker wears a wide straw hat with a band in the owner's colour; an archer the
  green hood, its cape over the shoulders and its long tail hanging behind; a soldier on foot the
  *kettle hat*, a round steel crown under a broad sloping brim; a knight the flat-topped *great
  helm* with its eye slit. A bare head has a bowl of brown hair.
- **Shield.** The *heater*, flat above and pointed below, its field in the owner's colour under a
  white cross the breadth of it (as the English sails, `ships_nations.py`), a steel rim.
- **Cloth.** A linen tunic's skirt to above the knee, a leather belt; the plume is a fan crest in
  the owner's colour, front to back.
- **Banner.** A square heraldic banner in the owner's colour under a white cross, flown from a
  lance-headed pole.
- **Uniform.** The Victorian line: the rifleman in the white foreign-service helmet, a tall cork
  dome with its peaks sloping before and behind, a brass spike; the dragoon in a brass helmet with a
  white plume falling from its spike. The coat keeps its tails.
- **Priest.** A bishop: the white mitre banded in gold, the gilded stole, the crozier.

    blender --background --factory-startup --python tools/blender/units_england.py -- [name ...]

builds each dressed unit into assets/models/england/ and renders the common and the English side by
side (docs/art/england-units.png): `dressed.run`.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import dressed  # noqa: E402
from blockout import PLAYER, Dress  # noqa: E402

STRAW = "english_thatch"
HOOD = "turf"
STEEL = "steel"
IRON = "iron"
CROSS = "whitewash"
LINEN = "daub"
LEATHER = "oak_frame"
HAIR = "oak_frame"
BRASS = "gold_trim"
#: Above this height the helmet is a rider's (`blockout.rider` builds it at 3.15 m): a knight's.
MOUNTED = 3.0


def cap(b, z, size, swatch):
    """A worker's straw hat, banded in the hood's swatch (the owner's colour); an archer's hood."""
    radius = size[0]
    if swatch == PLAYER:
        b.cylinder(radius * 1.55, 0.03, (0, 0.01, z - 0.02), STRAW, segments=10)
        b.cylinder(radius * 0.78, 0.17, (0, 0.01, z + 0.07), STRAW, segments=8, top=radius * 0.62)
        b.cylinder(radius * 0.8, 0.05, (0, 0.01, z + 0.02), PLAYER, segments=8)
        return
    b.dome(radius, (0, 0.03, z - 0.09), HOOD, rise=0.26)
    b.box((0.36, 0.08, 0.3), (0, radius - 0.02, z - 0.16), HOOD)  # down the back of the head
    b.cylinder(0.31, 0.12, (0, 0.03, z - 0.33), HOOD, segments=8, top=0.21)  # the cape
    b.box((0.06, 0.06, 0.42), (0, radius + 0.12, z - 0.28), HOOD, rot=(-20, 0, 0))  # the tail


def helmet(b, z, size):
    """A foot soldier's kettle hat; a rider's great helm."""
    radius, height, _ = size
    if z > MOUNTED:
        b.cylinder(radius * 1.08, height * 1.3, (0, 0, z - 0.02), STEEL, segments=8)
        b.box((0.32, 0.04, 0.035), (0, -radius * 1.06, z + 0.06), LEATHER)  # the eye slit
        b.box((0.035, 0.04, 0.2), (0, -radius * 1.06, z - 0.08), LEATHER)  # the breaths, a cross
        return
    b.dome(radius, (0, 0, z - 0.03), STEEL, rise=height * 0.85)
    b.cylinder(radius * 1.6, 0.07, (0, 0, z - 0.05), STEEL, segments=10, top=radius * 1.05)  # the brim
    b.box((0.34, 0.05, 0.2), (0, radius - 0.01, z - 0.18), IRON)  # the coif's mail at the nape


def bare(b, z):
    """A bowl of brown hair."""
    b.dome(0.205, (0, 0.02, z - 0.08), HAIR, rise=0.17)


def shield(b, loc, size):
    """The heater on the left arm, facing out (+X): flat above, pointed below, a white cross over
    the owner's colour."""
    x, y, z = loc
    w, top, bottom = size[1] * 0.4, size[2] * 0.42, -size[2] * 0.52
    outline = [(0, bottom), (w * 0.72, bottom * 0.45), (w, 0.04), (w, top), (-w, top), (-w, 0.04), (-w * 0.72, bottom * 0.45)]
    rim = [(px * 1.1, pz * 1.07) for px, pz in outline]
    b.prism(rim, 0.04, (x - 0.03, y, z), STEEL, turn=90)
    b.prism(outline, 0.06, (x + 0.01, y, z), PLAYER, turn=90)
    b.box((0.02, 0.08, top - bottom * 0.8), (x + 0.05, y, z + (top + bottom * 0.8) / 2), CROSS)
    b.box((0.02, w * 1.9, 0.08), (x + 0.05, y, z + top * 0.4), CROSS)


def plume(b, loc):
    """A fan crest in the owner's colour, front to back, on a white wreath."""
    x, y, z = loc
    b.cylinder(0.12, 0.05, (x, y, z - 0.08), CROSS, segments=8)
    fan = [(0.2 * math.cos(math.pi * i / 6), 0.2 * math.sin(math.pi * i / 6)) for i in range(7)]
    b.prism(fan, 0.05, (x, y, z - 0.06), PLAYER, turn=90)


def robe(b, z):
    """A linen tunic's skirt to above the knee, and a leather belt."""
    b.box((0.5, 0.3, 0.46), (0, 0, z + 0.78), LINEN)
    b.box((0.5, 0.3, 0.08), (0, 0, z + 1.04), LEATHER)


def banner(b, x, top):
    """A square heraldic banner flown from the pole, a white cross over the owner's colour, a lance
    head over the pole."""
    side, mid = 0.75, x - 0.42
    b.box((side, 0.04, side), (mid, 0, top - 0.5), PLAYER)
    b.box((0.13, 0.06, side), (mid, 0, top - 0.5), CROSS)
    b.box((side, 0.06, 0.13), (mid, 0, top - 0.5), CROSS)
    b.cylinder(0.05, 0.22, (x, 0, top + 0.11), STEEL, segments=4, top=0.0)


def uniform(b, z, mounted):
    """On foot the white cork helmet, its peaks sloping before and behind, a brass spike; mounted a
    brass helmet and peak, a white plume falling back from its spike."""
    if mounted:
        b.dome(0.215, (0, 0, z - 0.05), BRASS, rise=0.26)
        b.box((0.3, 0.14, 0.03), (0, -0.2, z - 0.05), BRASS, rot=(-15, 0, 0))  # its peak
        b.cylinder(0.03, 0.12, (0, 0, z + 0.25), BRASS, segments=4, top=0.01)  # the spike
        b.box((0.12, 0.12, 0.44), (0, 0.1, z + 0.12), CROSS, rot=(28, 0, 0))  # the plume
        return
    b.dome(0.2, (0, 0, z - 0.04), CROSS, rise=0.3)
    b.box((0.3, 0.13, 0.03), (0, -0.24, z - 0.09), CROSS, rot=(-20, 0, 0))  # the peak before
    b.box((0.3, 0.15, 0.03), (0, 0.25, z - 0.11), CROSS, rot=(25, 0, 0))  # and behind
    b.cylinder(0.05, 0.04, (0, 0, z + 0.27), BRASS, segments=6)  # the spike's rose
    b.cylinder(0.025, 0.14, (0, 0, z + 0.35), BRASS, segments=4, top=0.0)  # the spike


def cleric(b):
    """A bishop: the white *mitre*, pointed, banded in gold at its foot and up its middle; the gilded
    stole; the crozier's gilded crook over his staff."""
    with b.bone("head"):
        b.prism([(-0.16, 0.0), (0.16, 0.0), (0.16, 0.2), (0.0, 0.4), (-0.16, 0.2)], 0.3, (0, 0, 2.18), CROSS)
        b.box((0.34, 0.32, 0.05), (0, 0, 2.21), BRASS)  # the band at its foot
        b.box((0.05, 0.32, 0.3), (0, 0, 2.33), BRASS)  # and up its middle
    with b.bone("spine"):
        b.box((0.14, 0.05, 0.8), (0, -0.15, 1.4), BRASS)  # the stole
    with b.bone("upper_arm.R"):
        b.ball(0.06, (-0.38, 0, 2.6), BRASS)  # the knop
        b.box((0.05, 0.05, 0.3), (-0.38, 0, 2.75), BRASS)  # the crook: up,
        b.box((0.22, 0.05, 0.05), (-0.29, 0, 2.9), BRASS)  # over,
        b.box((0.05, 0.05, 0.14), (-0.2, 0, 2.84), BRASS)  # and down


ENGLAND = Dress(cap=cap, helmet=helmet, bare=bare, shield=shield, plume=plume, robe=robe, banner=banner, uniform=uniform, cleric=cleric,
                belt=LEATHER, nation="england")


if __name__ == "__main__":
    dressed.run(ENGLAND)
