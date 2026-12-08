"""The maps' decoration (roadmap phase 5, "3 haritanın süs varlıkları"; phase 7, "Nehir Boyu ve
Takımada görsel setleri"): rock clusters, bushes and ruins, and for the water's edge a reed bed, a
fallen tree, a mill's wheel, sea stacks, a wreck and a lost cargo of jars — every nation's, so they sample the shared atlas and go in the shared folder
(assets/models/blockout/). They are only looked at: the view scatters them over open ground by the
map's seed (src/view/decor.rs), each map its own set, and nothing in the simulation knows of them.

    blender --background --factory-startup --python tools/blender/decor.py -- [name ...]
    blender --background --factory-startup --python tools/blender/decor.py -- --sheet <out.png> [name ...]

Builds through build_models.py's pipeline and checks; with no names, all of them. `--sheet` renders
the set (or the names given) through the game camera instead.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import build_models  # noqa: E402
import nodes  # noqa: E402


def boulder(b, x, y, r, scale, turn, swatch):
    """A faceted boulder of radius `r` squashed by `scale`, resting on the ground at (x, y)."""
    with b.at((x, y, 0), turn, scale):
        b.ball(r, (0, 0, r), swatch)


def blade(b, r, h, tilt, swatch, segments=4, loc=(0.0, 0.0)):
    """A cone `h` tall on a base of radius `r` at `loc`, leaning `tilt` degrees toward +Y (outward
    from a tuft's middle when `loc` is on +Y), its lowest edge on the ground."""
    t = math.radians(tilt)
    b.cylinder(r, h, (loc[0], loc[1] + h / 2 * math.sin(t), h / 2 * math.cos(t) + r * math.sin(t)), swatch, rot=(-tilt, 0, 0), segments=segments, top=0.0)


def rocks_1(b):
    # Three boulders huddled together, the largest flattened by weather, a lighter one beside it.
    boulder(b, 0.0, 0.0, 0.9, (1.25, 1.0, 0.72), 20, "grey_ashlar")
    boulder(b, 1.15, 0.35, 0.55, (1.1, 0.9, 0.8), -30, "cut_stone")
    boulder(b, -0.85, 0.6, 0.45, (1.0, 1.25, 0.7), 50, "grey_ashlar")
    boulder(b, 0.5, -0.9, 0.22, (1.0, 1.0, 0.8), 0, "cut_stone")


def rocks_2(b):
    # A low outcrop breaking the grass: broad weathered slabs overlapping, a stone lying on them,
    # pebbles at their foot.
    boulder(b, 0.0, 0.0, 1.0, (1.6, 1.15, 0.38), 10, "grey_ashlar")
    boulder(b, 0.95, 0.45, 0.75, (1.4, 1.0, 0.42), -35, "grey_ashlar")
    boulder(b, -0.9, 0.5, 0.65, (1.3, 1.1, 0.4), 60, "cut_stone")
    with b.at((0.25, 0.05, 0.55), 15, (1.3, 1.0, 0.65)):
        b.ball(0.38, (0, 0, 0.38), "cut_stone")
    for (x, y, r) in ((1.95, -0.3, 0.2), (-1.75, -0.35, 0.24), (0.6, -1.15, 0.17)):
        boulder(b, x, y, r, (1.0, 1.0, 0.75), 0, "cut_stone")


def rocks_3(b):
    # The steppe's waymark: a leaning standing stone, and a cairn of stacked stones with a stick
    # rising from it, a sky-blue scarf tied on.
    b.cylinder(0.36, 1.9, (-0.7, 0.2, 0.95 * math.cos(math.radians(6)) + 0.36 * math.sin(math.radians(6))), "grey_ashlar", segments=5, top=0.2, rot=(0, 6, 0))
    z = 0.0
    for r in (0.55, 0.42, 0.3, 0.2):
        with b.at((0.55, -0.1, z), 0, (1.0, 1.0, 0.7)):
            b.ball(r, (0, 0, r), "cut_stone")
        z += r * 2 * 0.7 * 0.8
    b.cylinder(0.04, 1.3, (0.55, -0.1, z + 0.45), "raw_wood", segments=4)
    b.box((0.05, 0.32, 0.12), (0.55, -0.26, z + 0.95), "mongol_sky_blue", rot=(18, 0, 0))


def bush_1(b):
    # A green shrub: three low masses, the darker ones behind.
    with b.at(scale=(1.0, 1.0, 0.8)):
        for (x, y, r, s) in ((0.0, -0.1, 0.6, "leaf"), (0.5, 0.2, 0.45, "leaf_dark"), (-0.45, 0.25, 0.42, "leaf_dark")):
            b.ball(r, (x, y, r), s)


def bush_2(b):
    # Dry steppe scrub: a wide tussock of pale blades splaying out from the middle, darker stems
    # among them.
    for i in range(10):
        turn, tilt = i * 36 + (13 if i % 2 else 0), 18 + (i % 3) * 8
        h, s = (1.0, 0.85, 0.95)[i % 3], ("thatch", "felt", "thatch")[i % 3]
        with b.at(turn=turn):
            blade(b, 0.2, h, tilt, s, loc=(0.0, 0.18))
    for turn in (40, 160, 280):
        with b.at(turn=turn):
            blade(b, 0.035, 0.9, 32, "dark_timber", segments=3, loc=(0.0, 0.1))


def bush_3(b):
    # Tall grass by the shore: three tufts of thin blades, green below and dry at the tips.
    for (cx, cy, k) in ((0.0, 0.0, 9), (0.65, 0.35, 7), (-0.5, 0.4, 6)):
        for i in range(k):
            turn, tilt = i * (360 / k), 6 + (i % 3) * 6
            h, s = (1.5, 1.2, 1.35)[i % 3], ("leaf", "leaf_dark", "thatch")[i % 3]
            with b.at((cx, cy, 0), turn):
                blade(b, 0.08, h, tilt, s, segments=3, loc=(0.0, 0.06))


def ruin_1(b):
    # What is left of a colonnade: a worn platform, two column stumps of unequal height, a drum
    # fallen beside them, a capital in the grass.
    b.box((3.2, 1.6, 0.25), (0, 0, 0.125), "cut_stone")
    b.cylinder(0.3, 1.7, (-0.95, 0.1, 0.25 + 0.85), "plaster", segments=8)
    b.box((0.75, 0.75, 0.18), (-0.95, 0.1, 0.25 + 1.7 + 0.09), "cut_stone")
    b.cylinder(0.3, 0.8, (0.85, 0.15, 0.25 + 0.4), "plaster", segments=8, top=0.27)
    b.cylinder(0.3, 1.0, (0.7, -1.25, 0.3), "plaster", segments=8, rot=(0, 90, 20))
    b.box((0.7, 0.7, 0.2), (-1.9, -0.9, 0.1), "cut_stone", rot=(0, 0, 25))


def ruin_2(b):
    # The corner of a fallen wall: two runs of ashlar meeting, their tops broken unevenly, blocks
    # tumbled at the foot.
    for (x, w, h) in ((-1.4, 0.8, 2.0), (-0.65, 0.7, 1.25), (0.0, 0.6, 1.55), (0.55, 0.5, 0.55)):
        b.box((w, 0.55, h), (x, 0.0, h / 2), "grey_ashlar")
    for (y, d, h) in ((0.55, 0.6, 1.45), (1.15, 0.6, 1.75), (1.7, 0.5, 0.7)):
        b.box((0.55, d, h), (-1.525, y, h / 2), "grey_ashlar")
    # A coping stone still lying across the highest part.
    b.box((0.9, 0.65, 0.14), (-1.35, 0.05, 2.07), "cut_stone")
    for (x, y, turn) in ((0.9, -0.7, 20), (0.3, -1.0, -15), (1.3, -0.2, 40)):
        b.box((0.45, 0.35, 0.3), (x, y, 0.15), "grey_ashlar", rot=(0, 0, turn))


def ruin_3(b):
    # A broken arch: two piers, the arch springing from the left one over past its crown, the rest
    # fallen into rubble by the right pier.
    for x in (-1.1, 1.1):
        b.box((0.6, 0.7, 2.0), (x, 0.0, 1.0), "cut_stone")
    outer, inner = 1.4, 0.8
    arc = range(0, 101, 10)
    pts = [(-outer * math.cos(math.radians(a)), 2.0 + outer * math.sin(math.radians(a))) for a in arc]
    pts += [(-inner * math.cos(math.radians(a)), 2.0 + inner * math.sin(math.radians(a))) for a in reversed(arc)]
    b.prism(pts, 0.6, (0, 0, 0), "grey_ashlar")
    for (x, y, r) in ((0.55, -0.55, 0.3), (0.75, 0.5, 0.25), (0.2, 0.1, 0.22), (0.45, -1.15, 0.18)):
        boulder(b, x, y, r, (1.2, 1.0, 0.7), 30, "cut_stone")


def reeds_1(b):
    # A reed bed for a river's bank: three clumps of tall thin stems, green going dry at the tips,
    # the tallest carrying the dark heads of bulrushes.
    for (cx, cy, k, tall) in ((0.0, 0.0, 9, 2.0), (0.7, 0.3, 7, 1.7), (-0.55, 0.45, 6, 1.5)):
        for i in range(k):
            turn, tilt = i * (360 / k) + 11 * (i % 2), 4 + (i % 3) * 5
            h, s = tall * (1.0, 0.82, 0.9)[i % 3], ("leaf", "leaf_dark", "thatch")[i % 3]
            with b.at((cx, cy, 0), turn):
                blade(b, 0.06, h, tilt, s, segments=3, loc=(0.0, 0.08))
    for (x, y, h, lean) in ((0.05, -0.05, 2.15, 3), (0.2, 0.15, 1.9, -5), (0.75, 0.3, 1.8, 6), (-0.5, 0.4, 1.6, -4)):
        b.cylinder(0.02, h, (x + h / 2 * math.sin(math.radians(lean)), y, h / 2), "leaf_dark", segments=3, rot=(0, lean, 0))
        b.cylinder(0.065, 0.34, (x + (h - 0.05) * math.sin(math.radians(lean)), y, h - 0.05), "dark_timber", segments=5, rot=(0, lean, 0))


def log_1(b):
    # A tree the river brought down: the trunk lying where it fell, a broken limb standing off
    # it, the stump it snapped from beside it, moss on its shaded side.
    b.cylinder(0.34, 3.4, (0.0, 0.0, 0.32), "raw_wood", segments=7, top=0.24, rot=(0, 90, 12))
    b.cylinder(0.13, 1.1, (0.9, 0.55, 0.62), "dark_timber", segments=5, top=0.05, rot=(-50, 0, 12))
    b.cylinder(0.11, 0.8, (-0.35, -0.42, 0.5), "dark_timber", segments=5, top=0.04, rot=(55, 0, 30))
    b.cylinder(0.42, 0.55, (-2.3, -0.75, 0.275), "raw_wood", segments=7, top=0.36)
    b.cylinder(0.2, 0.3, (-2.25, -0.7, 0.68), "dark_timber", segments=5, top=0.0, rot=(0, 18, 0))
    with b.at((0.25, 0.12, 0.5), 12, (1.5, 0.55, 0.3)):
        b.ball(0.4, (0, 0, 0), "leaf_dark")
    with b.at((-1.0, 0.05, 0.52), 12, (1.1, 0.5, 0.25)):
        b.ball(0.34, (0, 0, 0), "leaf")


def wheel_1(b):
    # What a flood left of a mill: its wheel still standing beside the stump of the wall that
    # carried its axle, three of its paddles gone, stones of the wall in the grass.
    b.box((2.6, 0.7, 1.7), (0.0, 0.6, 0.85), "grey_ashlar")
    b.box((1.0, 0.7, 0.6), (-0.8, 0.6, 2.0), "grey_ashlar")
    b.box((0.75, 0.75, 0.14), (-0.85, 0.6, 2.37), "cut_stone")
    with b.at((0.2, -0.25, 1.58)):
        # The axle (along Y, into the wall), and the wheel on it in the X–Z plane: eight spokes,
        # the rim's felloes from one spoke's end to the next, a paddle at each spoke's end.
        b.cylinder(0.12, 1.3, (0, 0.3, 0), "dark_timber", segments=6, rot=(90, 0, 0))
        for i in range(8):
            a, m = i * 45, i * 45 + 22.5
            b.box((0.1, 0.14, 1.2), (0.6 * math.sin(math.radians(a)), 0.0, 0.6 * math.cos(math.radians(a))), "raw_wood", rot=(0, a, 0))
            b.box((0.95, 0.16, 0.12), (1.11 * math.sin(math.radians(m)), 0.0, 1.11 * math.cos(math.radians(m))), "dark_timber", rot=(0, m, 0))
            if i not in (1, 2, 7):
                b.box((0.08, 0.55, 0.4), (1.36 * math.sin(math.radians(a)), 0.0, 1.36 * math.cos(math.radians(a))), "raw_wood", rot=(0, a, 0))
    for (x, y, turn) in ((1.7, -0.6, 25), (-1.8, -0.2, -20), (1.3, 1.3, 50)):
        b.box((0.5, 0.38, 0.3), (x, y, 0.15), "grey_ashlar", rot=(0, 0, turn))


def seastack_1(b):
    # Sea-worn rock on an island's shore: a pale stack undercut where the waves reach, a lower
    # one beside it, flat ledges at their feet, the stone bleached above the tide's dark line.
    for (x, y, r, h, turn) in ((0.0, 0.0, 0.7, 2.6, 15), (1.05, 0.35, 0.5, 1.5, -25)):
        with b.at((x, y, 0), turn):
            b.cylinder(r * 0.8, 0.5, (0, 0, 0.25), "grey_ashlar", segments=6, top=r * 0.62)
            b.cylinder(r * 0.62, h * 0.55, (0, 0, 0.5 + h * 0.275), "cut_stone", segments=6, top=r)
            b.cylinder(r, h * 0.3, (0.05, 0, 0.5 + h * 0.7), "whitewash", segments=6, top=r * 0.55)
    boulder(b, -0.95, 0.5, 0.6, (1.5, 1.1, 0.3), 40, "grey_ashlar")
    boulder(b, 0.4, -1.0, 0.5, (1.4, 1.0, 0.28), -10, "cut_stone")
    boulder(b, 1.7, -0.5, 0.26, (1.0, 1.0, 0.7), 0, "grey_ashlar")


def wreck_1(b):
    # A boat the sea threw up: the keel and one side's ribs standing out of the sand, a few
    # strakes still on them, the mast broken across it.
    with b.at(turn=20):
        b.box((4.2, 0.16, 0.2), (0.0, 0.0, 0.27), "dark_timber", rot=(0, -4, 0))
        b.box((0.16, 0.16, 1.1), (2.05, 0.0, 0.65), "dark_timber", rot=(0, 28, 0))
        for i, x in enumerate((-1.6, -0.95, -0.3, 0.35, 1.0, 1.6)):
            h = (0.75, 1.0, 1.15, 1.15, 1.0, 0.7)[i]
            b.box((0.1, 0.1, h), (x, 0.3 + h * 0.19, h * 0.46 + 0.06), "raw_wood", rot=(-22, 0, 0))
            if i in (0, 1, 4):
                b.box((0.1, 0.1, h * 0.6), (x, -0.25 - h * 0.1, h * 0.28 + 0.06), "raw_wood", rot=(24, 0, 0))
        b.box((2.7, 0.06, 0.22), (-0.3, 0.46, 0.42), "raw_wood", rot=(-22, 0, 0))
        b.box((2.0, 0.06, 0.2), (0.25, 0.6, 0.75), "dark_timber", rot=(-22, 0, 0))
        b.cylinder(0.08, 2.6, (-0.4, -0.75, 0.3), "raw_wood", segments=5, rot=(0, 82, 65))
    with b.at((0.0, 0.2, 0.0), 20, (2.0, 0.8, 0.09)):
        b.ball(1.0, (0, 0, 1.0), "felt")


def amphora_1(b):
    # A cargo lost long ago: three jars on the sand, one upright, one on its side, one broken to
    # its foot, and the drum of a column they came ashore beside.
    def jar(loc, rot=(0, 0, 0), whole=True):
        with b.at(loc):
            b.cylinder(0.1, 0.3, (0, 0, 0.15), "roof_tile", segments=6, top=0.3, rot=rot) if rot == (0, 0, 0) else None
            if rot == (0, 0, 0):
                b.cylinder(0.3, 0.5, (0, 0, 0.55), "roof_tile", segments=6, top=0.26)
                if whole:
                    b.cylinder(0.26, 0.22, (0, 0, 0.91), "roof_tile", segments=6, top=0.1)
                    b.cylinder(0.1, 0.28, (0, 0, 1.16), "brick", segments=6, top=0.13)
            else:
                # Lying: the same jar along X, half sunk.
                b.cylinder(0.1, 0.3, (-0.55, 0, 0.3), "roof_tile", segments=6, top=0.3, rot=(0, 90, 0))
                b.cylinder(0.3, 0.5, (-0.15, 0, 0.3), "roof_tile", segments=6, top=0.26, rot=(0, 90, 0))
                b.cylinder(0.26, 0.22, (0.21, 0, 0.3), "roof_tile", segments=6, top=0.1, rot=(0, 90, 0))
                b.cylinder(0.1, 0.28, (0.46, 0, 0.3), "brick", segments=6, top=0.13, rot=(0, 90, 0))

    jar((0.0, 0.0, 0.0))
    with b.at((0.9, -0.5, 0.0), 35):
        jar((0, 0, 0), rot=(0, 90, 0))
    jar((-0.75, -0.35, 0.0), whole=False)
    b.cylinder(0.42, 0.7, (-0.4, 0.95, 0.5), "plaster", segments=8, rot=(0, 78, 25))
    with b.at((0.1, -0.1, 0.0), 0, (1.4, 1.0, 0.08)):
        b.ball(1.0, (0, 0, 1.0), "felt")


DECOR = {f.__name__: f for f in (rocks_1, rocks_2, rocks_3, bush_1, bush_2, bush_3, ruin_1, ruin_2, ruin_3, reeds_1, log_1, wheel_1, seastack_1, wreck_1, amphora_1)}
#: The river's and the islands' set (roadmap phase 7, "Nehir Boyu ve Takımada görsel setleri").
WATERSIDE = ("reeds_1", "log_1", "wheel_1", "seastack_1", "wreck_1", "amphora_1")


def main():
    import sov

    args = sov.args()
    if args[:1] == ["--sheet"]:
        # Side by side through the game camera, to look at: all of them, or the names given.
        import sheet

        scene = sov.reset_scene()
        shown = args[2:] or list(DECOR)
        sheet.render_sheet(scene, [nodes.make_prop(n, DECOR[n]) for n in shown], Path(args[1]), per_row=3)
        return
    names = args or list(DECOR)
    failed = [n for n in names if not build_models.build_one(n, {}, make=lambda name: nodes.make_prop(name, DECOR[name]), folder="blockout", kind="prop")]
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
