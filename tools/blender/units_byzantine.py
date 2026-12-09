"""The Byzantine dress of the common units: the same bodies, skeletons and clips, the dress of the
Komnenian army and its people (design document: nation variants of the common units).

- **Headgear.** A worker wears the *pilos*, a round cap, in the owner's colour; an archer the same
  in felt, banded in porphyry; a soldier the conical *spangenhelm*, gilded at the brim and the
  crown, its mail falling over the neck and the sides of the face, the face itself open. A bare
  head is dark-haired, bound with a purple fillet.
- **Shield.** The tall almond *skoutarion*, rounded above and pointed below, its field in the
  owner's colour under a gilded cross, a gilded rim and boss.
- **Cloth.** A tunic's skirt in the owner's colour to above the knee, hemmed in gold, a porphyry
  belt; the plume is a dark-red crest arched along the helmet, front to back, on a gilded ridge.
- **Banner.** The *labarum*: a square banner in the owner's colour hung from a crossbar before
  the pole, a gilded cross on it and a gilded hem, a gilded ball over all.
- **Uniform.** An army that lived on into the Industrial Age: the rifleman in a purple kepi with
  a gilded band and a gilded cross at its front; the dragoon in a steel helmet with a gilded brim
  under the porphyry crest. The coat keeps its tails.
- **Priest.** The Orthodox priest: the black *kalimavkion*, a long beard, the gilded
  *epitrachelion* with porphyry crosses, a gilded cross on his staff.

    blender --background --factory-startup --python tools/blender/units_byzantine.py -- [name ...]

builds each dressed unit into assets/models/byzantine/ and renders the common and the Byzantine side
by side (docs/art/byzantine-units.png): `dressed.run`.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import dressed  # noqa: E402
from blockout import PLAYER, Dress  # noqa: E402

FELT = "felt"
GOLD = "gold_trim"
STEEL = "steel"
IRON = "iron"
HAIR = "dark_timber"
FILLET = "imperial_purple"
CREST = "porphyry"
BELT = "porphyry"


def cap(b, z, size, swatch):
    """The round *pilos*: in the hood's swatch (the owner's colour) on a worker; in felt, banded in
    porphyry, on an archer."""
    radius = size[0]
    if swatch == PLAYER:
        b.dome(radius * 0.92, (0, 0.01, z - 0.06), PLAYER, rise=0.22)
        b.cylinder(radius * 0.95, 0.05, (0, 0.01, z - 0.05), PLAYER, segments=8)
    else:
        b.dome(radius * 0.92, (0, 0.01, z - 0.06), FELT, rise=0.22)
        b.cylinder(radius * 0.96, 0.06, (0, 0.01, z - 0.04), CREST, segments=8)


def helmet(b, z, size):
    """The conical *spangenhelm*: gilded brim and knob, mail at the back and the sides of the neck."""
    radius, height, _ = size
    b.cylinder(radius, height * 1.3, (0, 0, z + 0.06), STEEL, segments=8, top=0.03)
    b.cylinder(radius + 0.012, 0.045, (0, 0, z + 0.08 - height * 0.65), GOLD, segments=8)  # the brim's band
    b.ball(0.045, (0, 0, z + 0.06 + height * 0.65), GOLD)  # the crown's knob
    b.box((0.38, 0.05, 0.26), (0, radius + 0.01, z - 0.2), IRON)  # mail over the nape
    for x in (-radius - 0.01, radius + 0.01):
        b.box((0.05, 0.26, 0.24), (x, 0.05, z - 0.19), IRON)  # and over the cheeks


def bare(b, z):
    """Dark hair, bound with a purple fillet."""
    b.dome(0.205, (0, 0.02, z - 0.08), HAIR, rise=0.17)
    b.cylinder(0.212, 0.04, (0, 0.02, z - 0.03), FILLET, segments=8)


def shield(b, loc, size):
    """The almond *skoutarion* on the left arm, facing out (+X): as tall as the common plate, a
    little narrower, a gilded cross over the owner's colour."""
    x, y, z = loc
    w, top, bottom = size[1] * 0.42, size[2] * 0.48, -size[2] * 0.62
    outline = [(0, bottom), (w, -0.08), (w, top - 0.14), (w * 0.55, top), (-w * 0.55, top), (-w, top - 0.14), (-w, -0.08)]
    rim = [(px * 1.1, pz * 1.07) for px, pz in outline]
    b.prism(rim, 0.04, (x - 0.03, y, z), GOLD, turn=90)
    b.prism(outline, 0.06, (x + 0.01, y, z), PLAYER, turn=90)
    b.box((0.02, 0.06, top - bottom * 0.55), (x + 0.05, y, z + (top + bottom * 0.55) / 2), GOLD)  # the cross
    b.box((0.02, w * 1.5, 0.06), (x + 0.05, y, z + top * 0.45), GOLD)
    b.ball(0.07, (x + 0.07, y, z + top * 0.45), GOLD)  # the boss, where the arms cross


def plume(b, loc):
    """A dark-red crest arched along the helmet, front to back, on a gilded ridge."""
    x, y, z = loc
    b.box((0.07, 0.46, 0.04), (x, y, z - 0.11), GOLD)
    arch = [(-0.23, 0), (0.23, 0), (0.17, 0.15), (0, 0.21), (-0.17, 0.15)]
    b.prism(arch, 0.09, (x, y, z - 0.1), CREST, turn=90)


def robe(b, z):
    """A tunic's skirt to above the knee, hemmed in gold, and a porphyry belt."""
    b.box((0.5, 0.3, 0.48), (0, 0, z + 0.77), PLAYER)
    b.box((0.52, 0.32, 0.05), (0, 0, z + 0.55), GOLD)
    b.box((0.5, 0.3, 0.09), (0, 0, z + 1.04), BELT)


def banner(b, x, top):
    """The *labarum*: a square banner hung from a crossbar before the pole, a gilded cross and hem,
    a gilded ball over all."""
    bar = top - 0.1
    b.box((0.8, 0.05, 0.05), (x, -0.04, bar), "dark_timber")
    b.box((0.7, 0.04, 0.7), (x, -0.07, bar - 0.37), PLAYER)
    b.box((0.72, 0.06, 0.07), (x, -0.07, bar - 0.72), GOLD)  # the hem
    b.box((0.07, 0.06, 0.5), (x, -0.08, bar - 0.36), GOLD)  # the cross
    b.box((0.4, 0.06, 0.07), (x, -0.08, bar - 0.28), GOLD)
    b.ball(0.08, (x, 0, top + 0.06), GOLD)


def uniform(b, z, mounted):
    """On foot a purple kepi, banded in gold, a gilded cross at its front, its peak; mounted a
    round steel helmet with a gilded brim under the arched porphyry crest."""
    if mounted:
        b.dome(0.215, (0, 0, z - 0.05), STEEL, rise=0.25)
        b.cylinder(0.222, 0.05, (0, 0, z - 0.04), GOLD, segments=8)  # the brim
        plume(b, (0, 0, z + 0.3))
        return
    b.cylinder(0.185, 0.3, (0, 0.02, z + 0.08), FILLET, segments=8, top=0.17)
    b.cylinder(0.19, 0.05, (0, 0.02, z - 0.04), GOLD, segments=8)  # its band
    b.box((0.035, 0.03, 0.13), (0, -0.17, z + 0.11), GOLD)  # the cross
    b.box((0.1, 0.03, 0.035), (0, -0.17, z + 0.13), GOLD)
    b.box((0.28, 0.14, 0.03), (0, -0.2, z - 0.06), HAIR, rot=(-15, 0, 0))  # its peak


def cleric(b):
    """The Orthodox priest: the black *kalimavkion*, a cylinder widening to its flat top, and a
    long dark beard; the gilded *epitrachelion* down his front with two porphyry crosses; a gilded
    cross on his staff."""
    with b.bone("head"):
        b.cylinder(0.165, 0.3, (0, 0, 2.3), IRON, segments=8, top=0.19)
        b.cylinder(0.2, 0.03, (0, 0, 2.46), IRON, segments=8)  # its rim at the top
        b.box((0.24, 0.12, 0.34), (0, -0.13, 1.9), HAIR)  # the beard
    with b.bone("spine"):
        b.box((0.2, 0.05, 0.9), (0, -0.15, 1.35), GOLD)
        for z in (1.15, 1.5):
            b.box((0.1, 0.06, 0.03), (0, -0.17, z), CREST)
            b.box((0.03, 0.06, 0.1), (0, -0.17, z), CREST)
    with b.bone("upper_arm.R"):
        b.box((0.04, 0.04, 0.34), (-0.38, 0, 2.72), GOLD)
        b.box((0.22, 0.04, 0.04), (-0.38, 0, 2.78), GOLD)


BYZANTINE = Dress(cap=cap, helmet=helmet, bare=bare, shield=shield, plume=plume, robe=robe, banner=banner, uniform=uniform, cleric=cleric,
                  belt=BELT, nation="byzantine")


if __name__ == "__main__":
    dressed.run(BYZANTINE)
