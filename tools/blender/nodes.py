"""The resource nodes' final models (roadmap phase 2): three kinds of tree, the gold mine, the berry
bush, the deer; and a region's flag point and a sea region's buoy tower (phase 5), which are every nation's
too. They are every nation's, so they sample the shared atlas and go in the shared
folder (assets/models/blockout/); a kind with several models (`tree_1` … `tree_3`) is drawn as one
of them chosen by the node's id, the same one every time.

    blender --background --factory-startup --python tools/blender/nodes.py -- [name ...]

Builds through build_models.py's pipeline and checks; with no names, all of them.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import build_models  # noqa: E402
from blockout import Builder  # noqa: E402


def oak(b):
    # A broad oak: a stout trunk, a crown of three overlapping masses, lighter on top.
    b.cylinder(0.36, 2.6, (0, 0, 1.3), "dark_timber", segments=7, top=0.26)
    for (x, y, z, r, s) in ((0.0, 0.0, 3.7, 1.9, "leaf_dark"), (-0.9, 0.3, 3.3, 1.3, "leaf_dark"), (0.8, -0.4, 3.4, 1.3, "leaf"), (0.1, -0.2, 4.6, 1.3, "leaf")):
        b.ball(r, (x, y, z), s)


def pine(b):
    # A tall pine: a bare trunk, three stacked cones narrowing upward.
    b.cylinder(0.26, 3.0, (0, 0, 1.5), "dark_timber", segments=6, top=0.18)
    for (z, r, h, s) in ((2.6, 1.7, 2.2, "leaf_dark"), (3.9, 1.3, 2.0, "leaf_dark"), (5.1, 0.9, 1.9, "leaf")):
        b.cylinder(r, h, (0, 0, z + h / 2), s, segments=8, top=0.0)


def plane(b):
    # A plane tree (çınar): a pale trunk forking low, a wide flat crown.
    b.cylinder(0.34, 2.0, (0, 0, 1.0), "felt", segments=7, top=0.3)
    for a in (-25, 25):
        b.cylinder(0.18, 1.6, (math.sin(math.radians(a)) * 0.5, 0, 2.6), "felt", segments=6, rot=(0, a, 0))
    b.cylinder(2.1, 1.3, (0, 0, 3.9), "leaf", segments=9, top=1.6)
    b.cylinder(1.6, 0.9, (0, 0, 4.9), "leaf_dark", segments=9, top=0.6)


def gold_mine(b):
    # A rock outcrop with a timbered adit cut into it, gold showing in its veins and heaped at the
    # mouth. Its boulders rest on the ground, their contacts centred on the origin.
    for (x, y, r) in ((0.0, 0.55, 1.3), (-0.95, -0.05, 0.9), (0.95, 0.05, 0.85), (0.0, -0.55, 0.75)):
        b.ball(r, (x, y, r), "grey_ashlar")
    # The adit: two posts and a lintel on the side toward the camera, darkness within.
    for x in (-0.45, 0.45):  # the posts stand on the rock's foot, not the ground
        b.box((0.16, 0.16, 1.15), (x, -1.1, 0.65), "dark_timber")
    b.box((1.1, 0.18, 0.16), (0, -1.1, 1.25), "dark_timber")
    b.box((0.75, 0.1, 1.05), (0, -1.05, 0.55), "iron")
    for (x, y, z, r) in ((-0.9, -0.85, 1.2, 0.33), (0.95, -0.6, 1.1, 0.3), (-0.2, -0.3, 2.1, 0.34), (0.5, 0.15, 2.3, 0.28), (-1.45, -0.3, 0.9, 0.28), (0.0, 0.8, 2.5, 0.3)):
        b.ball(r, (x, y, z), "gold_trim")
    for x in (-0.3, 0.25):  # ore at the mouth, on the rock's foot
        b.ball(0.18, (x, -1.0, 0.25), "gold_trim")


def berry_bush(b):
    # A round bush, two masses, red berries dotted over the side the camera sees.
    for (x, y, r, s) in ((0.0, -0.1, 0.85, "leaf"), (0.6, 0.25, 0.62, "leaf_dark"), (-0.6, 0.25, 0.6, "leaf_dark")):
        b.ball(r, (x, y, r), s)
    for (x, y, z) in ((0.3, -0.75, 0.9), (-0.4, -0.6, 0.7), (0.75, -0.3, 0.6), (0.0, -0.8, 0.45), (-0.75, -0.1, 0.9), (0.15, -0.55, 1.4), (-0.25, -0.3, 1.55)):
        b.ball(0.13, (x, y, z), "berry")


def deer(b):
    # A red deer, 1.3x scale: a tapering body, legs thin at the hoof, neck up, antlers branched.
    # It lives (src/sim/animal.rs): each part follows its bone of rigs.DEER, so it grazes, walks,
    # runs and goes down (animations.DEER).
    with b.bone("spine"):
        b.cylinder(0.3, 1.3, (0, 0, 1.25), "deer_coat", segments=7, rot=(90, 0, 0), top=0.24)
    for side, x in (("R", -0.13), ("L", 0.13)):
        for leg, y in (("front", -0.48), ("hind", 0.5)):
            with b.bone(f"{leg}_upper.{side}"):
                b.cylinder(0.06, 1.0, (x, y, 0.5), "deer_coat", segments=5, top=0.035)
    with b.bone("neck"):
        # From the shoulders up and forward to the head (it leaned back before, short of the head).
        b.cylinder(0.12, 0.7, (0, -0.72, 1.65), "deer_coat", segments=6, rot=(35, 0, 0), top=0.09)
    with b.bone("head"):
        b.box((0.18, 0.42, 0.2), (0, -0.98, 1.98), "deer_coat")
        b.box((0.12, 0.08, 0.06), (0, -1.2, 1.94), "dark_timber")  # muzzle
        for side in (-1, 1):
            b.cylinder(0.025, 0.55, (side * 0.12, -0.85, 2.3), "dark_timber", segments=4, rot=(-10, side * 25, 0))
            b.cylinder(0.02, 0.3, (side * 0.24, -0.8, 2.5), "dark_timber", segments=4, rot=(20, side * 50, 0))
    with b.bone("tail"):
        b.cylinder(0.06, 0.2, (0, 0.68, 1.4), "felt", segments=5, rot=(-60, 0, 0))


def flag_point(b):
    # A region's flag point: a stepped octagonal stone plinth, a tall timber pole banded in iron, a
    # crossbar with a long banner in the holder's colour, a gold finial. It stands in the middle of a
    # ring 16 m across and has to read from the camera's height as "the thing to stand by".
    b.cylinder(1.7, 0.35, (0, 0, 0.175), "grey_ashlar", segments=8)
    b.cylinder(1.25, 0.35, (0, 0, 0.525), "grey_ashlar", segments=8)
    b.cylinder(0.55, 0.5, (0, 0, 0.95), "dark_timber", segments=8, top=0.45)
    b.cylinder(0.14, 6.6, (0, 0, 1.2 + 3.3), "dark_timber", segments=6, top=0.1)
    for z in (1.6, 3.6, 5.6):
        b.cylinder(0.17, 0.14, (0, 0, z), "iron", segments=6)
    b.box((2.2, 0.12, 0.12), (0.55, 0, 7.2), "dark_timber")
    # The banner hangs from the crossbar, a swallow-tailed cut at its foot.
    b.box((1.7, 0.06, 2.6), (0.75, 0, 5.85), "player")
    for x in (0.2, 1.3):
        b.box((0.6, 0.06, 0.5), (x, 0, 4.3), "player")
    b.ball(0.24, (0, 0, 7.95), "gold_trim")


def buoy_tower(b):
    # A sea region's flag point: a moored octagonal timber float banded in iron, a braced four-post
    # tower on it, a platform with a fire basket (the strait's watch fire), and a pennant and the
    # float's band in the holder's colour. It rides the swell like a ship, its float's foot at the waterline.
    b.cylinder(1.6, 0.7, (0, 0, 0.35), "dark_timber", segments=8, top=1.45)
    b.cylinder(1.52, 0.16, (0, 0, 0.6), "player", segments=8)
    for (x, y) in ((-0.65, -0.65), (0.65, -0.65), (-0.65, 0.65), (0.65, 0.65)):
        b.box((0.16, 0.16, 4.0), (x, y, 2.7), "dark_timber")
    for z in (1.7, 3.2):
        for (sx, sy, x, y) in ((1.45, 0.1, 0, -0.65), (1.45, 0.1, 0, 0.65), (0.1, 1.45, -0.65, 0), (0.1, 1.45, 0.65, 0)):
            b.box((sx, sy, 0.12), (x, y, z), "dark_timber")
    b.box((2.0, 2.0, 0.18), (0, 0, 4.75), "dark_timber")
    b.cylinder(0.5, 0.45, (0, 0, 5.07), "iron", segments=8, top=0.62)
    b.cylinder(0.4, 0.85, (0, 0, 5.7), "gold_trim", segments=6, top=0.0)
    b.cylinder(0.07, 2.6, (0.85, 0.85, 6.1), "dark_timber", segments=5)
    b.box((1.3, 0.06, 0.85), (1.5, 0.85, 6.95), "player")


NODES = {
    "tree_1": oak,
    "tree_2": pine,
    "tree_3": plane,
    "gold_mine": gold_mine,
    "berry_bush": berry_bush,
    "deer": deer,
    "flag_point": flag_point,
    "buoy_tower": buoy_tower,
}


def make(name: str):
    return make_prop(name, NODES[name])


def make_prop(name: str, build):
    """The object `build(builder)` makes, named `name`, its pivot set as a prop's."""
    b = Builder()
    build(b)
    obj = b.to_object(name)
    # Its pivot is the middle of what touches the ground (the acceptance checks' rule for a prop).
    import export_glb

    feet = [v.co for v in obj.data.vertices if v.co.z <= min(v.co.z for v in obj.data.vertices) + export_glb.CONTACT_HEIGHT]
    xs, ys = [c.x for c in feet], [c.y for c in feet]
    dx, dy = (max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2
    for v in obj.data.vertices:
        v.co.x -= dx
        v.co.y -= dy
    return obj


def main():
    import sov

    names = sov.args() or list(NODES)
    failed = [n for n in names if not build_models.build_one(n, {}, make=make, folder="blockout", kind="prop")]
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
