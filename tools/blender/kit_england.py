"""The English architecture kit: about forty pieces the nation's buildings are assembled from.

A timber keep on an earth motte behind a palisade; thatched half-timbered cottages, dark oak frames
over ochre daub, and jettied town houses; then pale grey ashlar: curtain walls behind square
crenels, round drum towers under slate cones, a gatehouse between two drums; the Gothic cathedral's
pointed lancets, buttresses, rose window, pinnacles and tall slate spire; flint field walls,
hedges, oaks, hay and a market cross (docs/art/moodboards.md, "England": the silhouette is **the
drum tower and the spire**). Every piece samples the English atlas (`atlas_england.png`), stands on
z = 0 with its front to -Y, and is built at its own origin on the 2 m module, so a building places
pieces with `Builder.at` and they meet edge to edge:

    from blockout import Builder
    import kit_england as kit
    b = Builder("england")
    with b.at((2, 0, 0)):
        kit.timber_window(b)

    blender --background --factory-startup --python tools/blender/kit_england.py -- [out.png]

builds every piece, checks each against the prop budget, saves assets/source/kits/england.blend (one
object per piece) and renders the contact sheet (default docs/art/england-kit.png).
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402

import sov  # noqa: E402
from blockout import PLAYER, Builder  # noqa: E402

NATION = "england"
#: The building module: walls come in 2 m bays.
BAY = 2.0
#: Ground-floor wall height and thickness.
STOREY = 2.6
WALL = 0.35
#: The castle's thicker stone walls.
STONE_WALL = 0.6
#: How far in front of a wall's face its timbers and openings stand.
FACE = WALL / 2 + 0.03

# Swatches.
ASHLAR = "english_ashlar"
SLATE = "slate"
OAK = "oak_frame"
DAUB = "daub"
FLINT = "flint"
TURF = "turf"
THATCH = "english_thatch"
GLASS = "stained_glass"
DARK = "dark_timber"
WOOD = "raw_wood"
IRON = "iron"
LEAF = "leaf"
LEAF_DARK = "leaf_dark"
GREY = "grey_ashlar"
GOLD = "gold_trim"
HAY = "thatch"


def pointed_arch(width, spring, segments=4):
    """The outline of a pointed (Gothic) opening, counter-clockwise from the front: jambs up to
    `spring`, two arcs of radius `width` meeting at the apex."""
    h = width / 2
    # Each side's arc is centred on the opposite jamb: an equilateral arch.
    right = [(-h + width * math.cos(math.radians(60 * k / segments)), spring + width * math.sin(math.radians(60 * k / segments))) for k in range(1, segments)]
    apex = (0.0, spring + width * math.sin(math.radians(60)))
    left = [(-x, z) for x, z in reversed(right)]
    return [(-h, 0.0), (h, 0.0), (h, spring)] + right + [apex] + left + [(-h, spring)]


def _opening(b, width, spring, z, frame=ASHLAR, y=-FACE, depth=0.05):
    """A pointed opening on a wall's face: dark, in a frame of `frame`."""
    b.prism(pointed_arch(width + 0.24, spring), depth, (0, y - 0.01, max(0.0, z - 0.06)), frame)  # not into the ground
    b.prism(pointed_arch(width, spring), depth, (0, y - 0.03, z), DARK)


def _merlons(b, width, y, z, swatch=ASHLAR, size=0.5, depth=0.5):
    """Square merlons along a wall's top, `width` long, crenels between."""
    n = max(1, round(width / (2 * size)))
    step = width / n
    for k in range(n):
        b.box((size, depth, 0.7), (-width / 2 + step * (k + 0.5), y, z + 0.35), swatch)


def _ring_merlons(b, radius, z, count=8, swatch=ASHLAR):
    """Merlons round a drum tower's top."""
    for k in range(count):
        t = 2 * math.pi * k / count
        b.box((0.55, 0.45, 0.7), ((radius - 0.2) * math.sin(t), -(radius - 0.2) * math.cos(t), z + 0.35), swatch, rot=(0, 0, math.degrees(t)))


# --- walls ----------------------------------------------------------------------------------------

def _frame(b, width=BAY, height=STOREY, braces=True):
    """A half-timbered bay: daub panels in an oak frame of sill, posts, rail and plate, with
    raking braces."""
    b.box((width, WALL, height), (0, 0, height / 2), DAUB)
    y = -FACE
    b.box((width, 0.08, 0.2), (0, y, 0.1), OAK)  # sill
    b.box((width, 0.08, 0.16), (0, y, height - 0.08), OAK)  # plate
    b.box((width, 0.08, 0.12), (0, y, height * 0.52), OAK)  # rail
    for x in (-width / 2 + 0.08, width / 2 - 0.08):
        b.box((0.16, 0.08, height), (x, y, height / 2), OAK)
    if braces:
        for side in (-1, 1):
            b.box((0.1, 0.08, height * 0.62), (side * width * 0.3, y, height * 0.27), OAK, rot=(0, side * 32, 0))


def timber_wall(b):
    """A half-timbered bay: dark oak over ochre daub, braced."""
    _frame(b)


def timber_window(b):
    """A half-timbered bay with a small leaded window between the posts."""
    _frame(b, braces=False)
    b.box((0.75, 0.06, 0.6), (0, -FACE - 0.03, 1.75), DARK)
    for x in (-0.2, 0.2):
        b.box((0.05, 0.08, 0.6), (x, -FACE - 0.05, 1.75), OAK)
    b.box((0.9, 0.12, 0.08), (0, -FACE - 0.05, 1.42), OAK)


def timber_door(b):
    """A half-timbered bay with a plank door under a timber lintel."""
    _frame(b, braces=False)
    b.box((0.9, 0.06, 1.95), (0, -FACE - 0.03, 0.98), WOOD)
    b.box((1.1, 0.1, 0.16), (0, -FACE - 0.05, 2.0), OAK)
    for z in (0.5, 1.4):
        b.box((0.8, 0.08, 0.06), (0, -FACE - 0.06, z), IRON)


def jetty(b):
    """A jettied upper storey: a half-timbered bay standing 0.5 m out over joists, its floor at the
    origin — set it on a lower storey's top."""
    with b.at((0, -0.5, 0)):
        _frame(b, height=2.4)
    for x in (-0.75, -0.25, 0.25, 0.75):
        b.box((0.12, 0.7, 0.14), (x, -0.4, -0.05), OAK)


def flint_wall(b):
    """A bay of grey flint with ashlar quoins and a coping: a church's or a field's wall."""
    b.box((BAY, WALL, STOREY), (0, 0, STOREY / 2), FLINT)
    for x in (-BAY / 2 + 0.15, BAY / 2 - 0.15):
        for k in range(4):
            b.box((0.3 if k % 2 else 0.42, WALL + 0.04, 0.3), (x, 0, 0.2 + 0.66 * k), ASHLAR)
    b.box((BAY + 0.04, WALL + 0.1, 0.14), (0, 0, STOREY + 0.07), ASHLAR)


def ashlar_wall(b):
    """A bay of pale ashlar on a chamfered plinth: the castle's and the cathedral's walling."""
    b.box((BAY, STONE_WALL, STOREY + 0.4), (0, 0, (STOREY + 0.4) / 2), ASHLAR)
    b.box((BAY + 0.02, STONE_WALL + 0.16, 0.4), (0, 0, 0.2), GREY)
    b.box((BAY + 0.02, STONE_WALL + 0.06, 0.1), (0, 0, 1.6), GREY)


def lancet(b):
    """An ashlar bay with a tall pointed lancet of blue glass under a hood."""
    ashlar_wall(b)
    y = -STONE_WALL / 2 - 0.03
    b.prism(pointed_arch(0.84, 1.3), 0.05, (0, y - 0.01, 0.74), GREY)
    b.prism(pointed_arch(0.6, 1.3), 0.05, (0, y - 0.03, 0.86), GLASS)
    b.box((0.04, 0.08, 1.3), (0, y - 0.05, 1.5), DARK)


def pointed_door(b):
    """An ashlar bay with a pointed door in a moulded frame."""
    ashlar_wall(b)
    _opening(b, 1.1, 1.45, 0.0, frame=GREY, y=-STONE_WALL / 2 - 0.02)


def wall_corner(b):
    """An ashlar pier with long-and-short quoins that closes two walls meeting at right angles."""
    b.box((STONE_WALL + 0.1, STONE_WALL + 0.1, STOREY + 0.4), (0, 0, (STOREY + 0.4) / 2), ASHLAR)
    for k in range(4):
        w = 0.8 if k % 2 else 0.5
        b.box((w, w, 0.3), (0, 0, 0.3 + 0.72 * k), GREY)


def buttress(b, height=4.4):
    """A stepped Gothic buttress standing out from a wall's face (-Y): three stages, each shallower
    than the one below, under sloped grey weatherings; `height` to its top."""
    for k, out in enumerate((1.0, 0.7, 0.4)):
        z0, z1 = height * (0.0, 0.36, 0.72)[k], height * (0.36, 0.72, 1.0)[k]
        b.box((0.6, out, z1 - z0), (0, -out / 2, (z0 + z1) / 2), ASHLAR)
        b.box((0.64, out + 0.04, 0.12), (0, -out / 2, z1), GREY, rot=(-20, 0, 0))


# --- roofs ----------------------------------------------------------------------------------------

def gable_roof(b, width=4.0, depth=4.0, pitch=0.9, eave=0.35, swatch=THATCH, gable=DAUB):
    """A steep gable roof over a `width` x `depth` block, ridge along X, overhanging `eave`, its
    gable ends in `gable`. `pitch` is the rise over half the depth. Set it on the walls' top."""
    rise = depth / 2 * pitch
    w, d = width / 2 + eave, depth / 2 + eave
    drop = rise * eave / (depth / 2)
    verts = [(-w, -d, -drop), (w, -d, -drop), (w, d, -drop), (-w, d, -drop), (-w, 0, rise), (w, 0, rise)]
    b.mesh(verts, [(0, 1, 5, 4), (2, 3, 4, 5), (3, 2, 1, 0)], swatch)
    tri = [(-depth / 2, 0), (depth / 2, 0), (0, rise)]
    for x in (-width / 2 + WALL / 2, width / 2 - WALL / 2):
        b.prism(tri, WALL, (x, 0, -0.01), gable, turn=90)
    return rise


def thatch_roof_square(b):
    """A thick, steep thatch over a 4 x 4 m cottage, a ridge roll along its top."""
    rise = gable_roof(b, 4.0, 4.0)
    b.cylinder(0.22, 4.9, (0, 0, rise), THATCH, rot=(0, 90, 0), segments=6)


def thatch_roof_long(b):
    """A thatch over a 6 x 4 m longhouse or barn."""
    rise = gable_roof(b, 6.0, 4.0)
    b.cylinder(0.22, 6.9, (0, 0, rise), THATCH, rot=(0, 90, 0), segments=6)


def slate_roof_long(b):
    """A slate roof with ashlar gable ends over a 6 x 4 m block: the later, stone buildings'."""
    rise = gable_roof(b, 6.0, 4.0, pitch=1.0, eave=0.25, swatch=SLATE, gable=ASHLAR)
    b.box((6.6, 0.16, 0.1), (0, 0, rise + 0.02), GREY)


def slate_roof_square(b):
    """A slate roof over a 4 x 4 m block, ashlar gable ends."""
    rise = gable_roof(b, 4.0, 4.0, pitch=1.0, eave=0.25, swatch=SLATE, gable=ASHLAR)
    b.box((4.6, 0.16, 0.1), (0, 0, rise + 0.02), GREY)


def chimney(b):
    """A tall stone chimney stack with two pots, rising from a roof's ridge."""
    b.box((0.7, 0.6, 2.6), (0, 0, 1.3), FLINT)
    b.box((0.8, 0.7, 0.15), (0, 0, 2.6), ASHLAR)
    for x in (-0.17, 0.17):
        b.cylinder(0.11, 0.45, (x, 0, 2.9), DARK, segments=6)


def dormer(b):
    """A small gabled dormer window, set into a roof's slope."""
    b.box((0.9, 0.9, 0.8), (0, 0, 0.4), DAUB)
    b.box((0.5, 0.05, 0.45), (0, -0.47, 0.45), DARK)
    gable_roof(b, 0.9, 1.0, pitch=1.0, eave=0.1, swatch=THATCH)


def lean_to(b):
    """A single-pitch thatch against a wall on two posts, over a workshop or a stall row: 2 m deep,
    its low edge 2 m up."""
    run, rise, low = 2.2, 0.9, 2.0
    b.box((BAY, math.hypot(run, rise), 0.25), (0, -run / 2, low + rise / 2), THATCH, rot=(-math.degrees(math.atan2(rise, run)), 0, 0))
    for x in (-BAY / 2 + 0.1, BAY / 2 - 0.1):
        b.box((0.14, 0.14, low), (x, -run + 0.2, low / 2), OAK)


# --- the cathedral --------------------------------------------------------------------------------

def rose_window(b):
    """A rose window: a ring of ashlar round blue glass and its tracery, set high in a gable."""
    b.cylinder(1.2, 0.12, (0, -0.06, 0), GREY, rot=(90, 0, 0), segments=16)
    b.cylinder(1.0, 0.12, (0, -0.1, 0), GLASS, rot=(90, 0, 0), segments=16)
    for k in range(4):
        b.box((2.0, 0.06, 0.07), (0, -0.17, 0), GREY, rot=(0, 45 * k, 0))
    b.cylinder(0.22, 0.1, (0, -0.2, 0), GREY, rot=(90, 0, 0), segments=8)


def pinnacle(b):
    """A pinnacle: a square shaft under a crocketed spirelet, crowning a buttress or a tower's
    corner."""
    b.box((0.5, 0.5, 1.2), (0, 0, 0.6), ASHLAR)
    b.cylinder(0.38, 1.6, (0, 0, 2.0), ASHLAR, segments=4, top=0.02, rot=(0, 0, 45))
    b.ball(0.1, (0, 0, 2.85), GOLD)


def spire(b):
    """The tall slate spire that crowns the cathedral's tower, on an eight-sided base with
    lucarnes, a gilded cross-ball at its tip: 12 m, for a 6 x 6 m tower."""
    b.cylinder(3.0, 0.5, (0, 0, 0.25), GREY, segments=8, rot=(0, 0, 22.5))
    b.cylinder(2.7, 11.0, (0, 0, 6.0), SLATE, segments=8, top=0.08, rot=(0, 0, 22.5))
    for k in range(4):
        with b.at((0, 0, 2.2), 90 * k):
            b.box((0.7, 0.5, 1.0), (0, -2.2, 0.5), ASHLAR)
            b.prism([(-0.35, 0), (0.35, 0), (0, 0.6)], 0.5, (0, -2.2, 1.0), SLATE)
    b.ball(0.18, (0, 0, 11.6), GOLD)
    b.box((0.06, 0.06, 0.8), (0, 0, 12.0), GOLD)


def church_tower(b):
    """The cathedral's square tower, 6 x 6 m and 14 m to its parapet: clasping buttresses, tall
    belfry lancets, a crenellated parapet with corner pinnacles. The spire sets on its top."""
    b.box((6.0, 6.0, 14.0), (0, 0, 7.0), ASHLAR)
    for z in (4.6, 9.4):
        b.box((6.06, 6.06, 0.18), (0, 0, z), GREY)
    for side in range(4):
        with b.at((0, 0, 0), 90 * side):
            b.prism(pointed_arch(0.9, 2.2), 0.05, (-1.1, -3.03, 10.3), DARK)
            b.prism(pointed_arch(0.9, 2.2), 0.05, (1.1, -3.03, 10.3), DARK)
            b.prism(pointed_arch(0.7, 1.6), 0.05, (0, -3.03, 5.6), GLASS)
            _merlons(b, 5.4, -2.75, 14.0, size=0.45)
    for x in (-2.75, 2.75):
        for y in (-2.75, 2.75):
            with b.at((x, y, 14.0), 0, (0.8, 0.8, 0.8)):
                pinnacle(b)


def nave_bay(b):
    """A bay of the cathedral's nave: a tall lancet wall, a buttress, its slate roof's eave; 4 m
    long, 9 m to the eave."""
    b.box((4.0, STONE_WALL, 9.0), (0, 0, 4.5), ASHLAR)
    b.box((4.02, STONE_WALL + 0.16, 0.4), (0, 0, 0.2), GREY)
    b.box((4.02, STONE_WALL + 0.3, 0.3), (0, -0.05, 9.05), GREY)  # the corbel table
    b.prism(pointed_arch(1.3, 3.6), 0.05, (-0.6, -STONE_WALL / 2 - 0.03, 3.4), GREY)
    b.prism(pointed_arch(1.0, 3.6), 0.05, (-0.6, -STONE_WALL / 2 - 0.05, 3.55), GLASS)
    with b.at((1.7, -STONE_WALL / 2, 0)):
        buttress(b, 7.0)
    with b.at((1.7, -STONE_WALL / 2 - 0.2, 7.0), 0, (0.8, 0.8, 0.8)):
        pinnacle(b)


def west_front(b):
    """The cathedral's west front: a gable of ashlar over a deep pointed portal of receding orders
    and doors of oak, the rose window above: 8 m wide."""
    w, h, peak = 8.0, 9.0, 13.0
    b.prism([(-w / 2, 0), (w / 2, 0), (w / 2, h), (0, peak), (-w / 2, h)], 1.2, (0, 0, 0), ASHLAR)
    for k, (width, swatch) in enumerate(((2.8, GREY), (2.4, ASHLAR), (2.0, GREY))):
        b.prism(pointed_arch(width, 2.6 - 0.15 * k), 0.08, (0, -0.62 - 0.06 * k, 0), swatch)
    b.prism(pointed_arch(1.7, 2.3), 0.08, (0, -0.82, 0), OAK)
    with b.at((0, -0.62, 8.2), 0, (1.2, 1.0, 1.2)):
        rose_window(b)
    for x in (-w / 2 + 0.4, w / 2 - 0.4):
        with b.at((x, -0.6, 0)):
            buttress(b, 8.8)


# --- defences -------------------------------------------------------------------------------------

def motte(b):
    """The motte: an earth mound 3 m high and 10 m across at its foot, its flat top 6 m across,
    turfed, a track up its front."""
    b.cylinder(5.0, 3.0, (0, 0, 1.5), TURF, segments=12, top=3.0)
    b.box((1.2, 3.0, 0.1), (0, -3.9, 1.5), WOOD, rot=(-35, 0, 0))


def palisade(b):
    """A bay of palisade: sharpened stakes and a rail behind, 3 m, 2 m long."""
    for k in range(7):
        x = -BAY / 2 + 0.14 + k * 0.287
        b.cylinder(0.13, 2.6, (x, 0, 1.3), WOOD, segments=5)
        b.cylinder(0.13, 0.4, (x, 0, 2.8), WOOD, segments=5, top=0.01)
    b.box((BAY, 0.12, 0.16), (0, 0.18, 1.9), DARK)


def timber_keep(b):
    """The motte's timber keep: a square tower of planks on a stone footing, a hoarding round its
    top and a shingled pyramid roof, the owner's banner over it; 4 x 4 m, set on the motte."""
    b.box((4.0, 4.0, 0.5), (0, 0, 0.25), FLINT)
    b.box((3.6, 3.6, 5.0), (0, 0, 2.75), WOOD)
    for x in (-1.75, 1.75):
        for y in (-1.75, 1.75):
            b.box((0.24, 0.24, 6.0), (x, y, 3.0), OAK)
    b.box((4.4, 4.4, 1.1), (0, 0, 5.8), OAK)  # the hoarding
    for side in range(4):
        with b.at((0, 0, 0), 90 * side):
            b.box((0.5, 0.05, 0.4), (0, -2.23, 5.8), DARK)
            b.box((0.4, 0.05, 0.6), (0.9, -1.83, 3.0), DARK)
    verts = [(-2.4, -2.4, 6.35), (2.4, -2.4, 6.35), (2.4, 2.4, 6.35), (-2.4, 2.4, 6.35), (0, 0, 8.4)]
    b.mesh(verts, [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (3, 2, 1, 0)], WOOD)
    b.box((0.08, 0.08, 1.4), (0, 0, 9.0), DARK)
    b.prism([(0, 0), (1.0, -0.2), (0, -0.5)], 0.04, (0.04, 0, 9.6), PLAYER)


def curtain_wall(b):
    """A bay of the curtain wall: ashlar 6 m high, a wall walk behind square crenels, 2 m."""
    b.box((BAY, 2.0, 6.0), (0, 0, 3.0), ASHLAR)
    b.box((BAY + 0.02, 2.2, 0.6), (0, 0, 0.3), GREY)
    _merlons(b, BAY, -0.75, 6.0)
    b.box((0.12, 0.05, 0.7), (-0.5, -1.03, 4.2), DARK)  # an arrow slit


def drum_tower(b):
    """A round drum tower, 5 m across and 9 m high, a battered foot, arrow slits, a crenellated
    top. Its slate cone sets on it."""
    b.cylinder(2.8, 1.6, (0, 0, 0.8), GREY, segments=12, top=2.5)
    b.cylinder(2.5, 8.4, (0, 0, 5.0), ASHLAR, segments=12)
    b.cylinder(2.6, 0.2, (0, 0, 8.8), GREY, segments=12, caps=False)
    _ring_merlons(b, 2.5, 9.0, 10)
    for k, z in ((0, 3.4), (1, 6.2), (3, 4.8)):
        t = math.radians(90 * k - 40)
        b.box((0.12, 0.05, 0.9), (2.53 * math.sin(t), -2.53 * math.cos(t), z), DARK, rot=(0, 0, math.degrees(t)))


def drum_roof(b):
    """A slate cone for a drum tower, set inside its parapet, a pennant in the owner's colour."""
    b.cylinder(2.3, 3.4, (0, 0, 1.7), SLATE, segments=12, top=0.05)
    b.box((0.05, 0.05, 1.2), (0, 0, 3.9), IRON)
    b.prism([(0, 0), (0.9, -0.15), (0, -0.35)], 0.03, (0.03, 0, 4.4), PLAYER)


def square_keep(b):
    """The stone keep's corner: an ashlar tower 4 x 4 m and 11 m high with pilaster buttresses,
    round-headed windows high up and a crenellated top; a keep is four of these round a hall."""
    b.box((4.0, 4.0, 11.0), (0, 0, 5.5), ASHLAR)
    b.box((4.1, 4.1, 0.6), (0, 0, 0.3), GREY)
    for side in range(4):
        with b.at((0, 0, 0), 90 * side):
            for x in (-1.75, 1.75):
                b.box((0.5, 0.2, 11.0), (x, -2.05, 5.5), ASHLAR)
            b.prism(pointed_arch(0.5, 0.9), 0.05, (0, -2.03, 7.8), DARK)
            _merlons(b, 4.0, -1.8, 11.0)


def gatehouse(b):
    """The gatehouse: a pointed gate passage between two drum towers, the portcullis half down,
    the owner's arms over it; 10 m wide."""
    passage = list(reversed(pointed_arch(2.8, 2.6)[2:]))  # the left jamb's top, over, the right's
    b.prism([(-2, 0), (-1.4, 0)] + passage + [(1.4, 0), (2, 0), (2, 7.5), (-2, 7.5)], 3.0, (0, 0, 0), ASHLAR)
    b.prism(pointed_arch(2.8, 2.6), 0.08, (0, -1.5, 0), DARK)
    for z in (1.4, 2.0, 2.6, 3.2):
        b.box((2.6, 0.06, 0.08), (0, -1.6, z), IRON)
    for x in (-0.9, -0.3, 0.3, 0.9):
        b.box((0.08, 0.06, 2.3), (x, -1.6, 2.4), IRON)
    _merlons(b, 4.0, -1.2, 7.5)
    b.box((1.0, 0.06, 1.3), (0, -1.53, 5.6), PLAYER)
    for x in (-3.4, 3.4):
        with b.at((x, 0.3, 0), 0, (0.72, 0.72, 0.95)):
            drum_tower(b)


def watchtower(b):
    """An early watchtower: a timber stage on four raking legs, a ladder and a little shingle roof."""
    for x in (-1.0, 1.0):
        for y in (-1.0, 1.0):
            b.box((0.2, 0.2, 5.0), (x * 0.95, y * 0.95, 2.5), WOOD)
    b.box((2.4, 2.4, 0.18), (0, 0, 5.0), WOOD)
    for side in range(4):
        with b.at((0, 0, 0), 90 * side):
            b.box((2.4, 0.08, 0.8), (0, -1.16, 5.5), OAK)
    for x in (-0.3, 0.3):
        b.box((0.06, 0.06, 5.0), (x, -1.4, 2.5), DARK, rot=(-8, 0, 0))
    verts = [(-1.5, -1.5, 6.9), (1.5, -1.5, 6.9), (1.5, 1.5, 6.9), (-1.5, 1.5, 6.9), (0, 0, 8.0)]
    b.mesh(verts, [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (3, 2, 1, 0)], WOOD)
    for x in (-1.05, 1.05):
        for y in (-1.05, 1.05):
            b.box((0.12, 0.12, 1.8), (x, y, 6.0), OAK)


# --- civic pieces and props -----------------------------------------------------------------------

def market_cross(b):
    """A market cross: a stepped base under a tall ashlar shaft and a carved head."""
    for k in range(3):
        s = 2.4 - 0.6 * k
        b.box((s, s, 0.3), (0, 0, 0.15 + 0.3 * k), GREY)
    b.box((0.35, 0.35, 3.2), (0, 0, 2.5), ASHLAR)
    b.box((0.9, 0.2, 0.2), (0, 0, 3.7), ASHLAR)
    b.cylinder(0.25, 0.5, (0, 0, 4.25), ASHLAR, segments=4, top=0.02, rot=(0, 0, 45))


def well(b):
    """A village well: a round flint head, a timber frame and its windlass, a little roof."""
    b.cylinder(0.85, 0.8, (0, 0, 0.4), FLINT, segments=10)
    b.cylinder(0.65, 0.05, (0, 0, 0.79), DARK, segments=10)
    for x in (-0.8, 0.8):
        b.box((0.12, 0.12, 2.0), (x, 0, 1.0), OAK)
    b.cylinder(0.1, 1.5, (0, 0, 1.4), WOOD, rot=(0, 90, 0), segments=6)
    verts = [(-1.0, -0.7, 2.0), (1.0, -0.7, 2.0), (1.0, 0.7, 2.0), (-1.0, 0.7, 2.0), (-1.0, 0, 2.5), (1.0, 0, 2.5)]
    b.mesh(verts, [(0, 1, 5, 4), (2, 3, 4, 5), (3, 2, 1, 0)], THATCH)


def banner_pole(b):
    """A heraldic banner: a square cloth in the owner's colour on a crossbar, a gilded finial."""
    b.cylinder(0.06, 5.6, (0, 0, 2.8), DARK, segments=5)
    b.box((1.2, 0.06, 0.06), (0, -0.06, 5.2), DARK)
    b.box((1.1, 0.04, 1.4), (0, -0.1, 4.45), PLAYER)
    b.prism([(-0.55, 0), (0.55, 0), (0.55, -0.3), (0.28, -0.12), (0, -0.3), (-0.28, -0.12), (-0.55, -0.3)], 0.04, (0, -0.1, 3.75), PLAYER)
    b.ball(0.12, (0, 0, 5.7), GOLD)


def oak_tree(b):
    """An English oak: a thick trunk and a broad, low, lumpy crown."""
    b.cylinder(0.4, 2.4, (0, 0, 1.2), DARK, segments=7, top=0.3)
    for (x, z), turn in (((0.6, 2.6), 35), ((-0.6, 2.5), -35)):
        b.cylinder(0.16, 1.4, (x, 0, z), DARK, segments=5, rot=(0, turn, 0))
    for (x, y, z), r in (((0, 0, 3.9), 1.7), ((1.4, 0.3, 3.4), 1.2), ((-1.4, -0.2, 3.4), 1.25), ((0.2, -1.1, 3.3), 1.0)):
        with b.at((x, y, z), 0, (1, 1, 0.75)):
            b.ball(r, (0, 0, 0), LEAF_DARK)


def elm_tree(b):
    """An elm: a tall trunk and a high crown in tiers, the hedgerow's tree."""
    b.cylinder(0.25, 4.0, (0, 0, 2.0), DARK, segments=6, top=0.16)
    for (x, z), r in (((0, 4.4), 1.3), ((0.5, 5.8), 1.0), ((-0.3, 6.9), 0.75)):
        with b.at((x, 0, z), 0, (1, 1, 0.8)):
            b.ball(r, (0, 0, 0), LEAF)


def hedge(b):
    """A 2 m run of hawthorn hedge, round-topped, the strip fields' boundary."""
    b.box((BAY, 0.9, 1.0), (0, 0, 0.5), LEAF_DARK)
    for x in (-0.55, 0.15, 0.7):
        with b.at((x, 0, 1.0), 0, (1, 0.8, 0.5)):
            b.ball(0.45, (0, 0, 0), LEAF_DARK)


def haystack(b):
    """A round haystack, a thatched cap tied down."""
    b.cylinder(1.1, 1.6, (0, 0, 0.8), HAY, segments=10, top=1.0)
    b.cylinder(1.15, 1.2, (0, 0, 2.2), HAY, segments=10, top=0.1)
    b.cylinder(1.12, 0.1, (0, 0, 1.6), DARK, segments=10, caps=False)


def barrels(b):
    """Ale barrels by a trestle bench."""
    for at in ((-0.5, 0, 0), (0.2, 0.1, 0)):
        with b.at(at):
            b.cylinder(0.32, 0.9, (0, 0, 0.45), WOOD, segments=8)
            for z in (0.15, 0.75):
                b.cylinder(0.34, 0.06, (0, 0, z), IRON, segments=8, caps=False)
    with b.at((-0.15, 0.6, 0.0)):
        b.cylinder(0.32, 0.9, (0, 0, 0.32), WOOD, segments=8, rot=(0, 90, 0))
    b.box((1.4, 0.4, 0.08), (0.2, -0.7, 0.5), OAK)
    for x in (-0.4, 0.8):
        b.box((0.08, 0.35, 0.5), (x, -0.7, 0.25), OAK)


def hay_cart(b):
    """A two-wheeled cart heaped with hay, its shafts to -Y."""
    b.box((1.3, 2.2, 0.15), (0, 0, 0.75), WOOD)
    for x in (-0.62, 0.62):
        b.box((0.06, 2.2, 0.35), (x, 0, 0.98), WOOD)
        b.cylinder(0.55, 0.1, (x * 1.15, 0.2, 0.53), DARK, segments=10, rot=(0, 90, 0))
        b.box((0.08, 1.6, 0.08), (x * 0.6, -1.7, 0.6), DARK, rot=(-8, 0, 0))
    with b.at((0, 0.1, 1.1), 0, (1, 1.5, 0.75)):
        b.ball(0.85, (0, 0, 0), HAY)


# --- light pieces for the buildings: the same looks for fewer triangles ------------------------

def ashlar_window(b):
    """An ashlar bay with a square-headed two-light window under a hood mould: a hall's or a
    town house's window, not the church's lancet."""
    ashlar_wall(b)
    y = -STONE_WALL / 2 - 0.03
    b.box((1.0, 0.06, 1.0), (0, y, 1.75), GREY)
    for x in (-0.21, 0.21):
        b.box((0.34, 0.08, 0.8), (x, y - 0.02, 1.75), DARK)
    b.box((1.2, 0.14, 0.1), (0, y - 0.02, 2.32), GREY)


def stockade(b, length=BAY, height=2.2, stake=0.4):
    """A run of palisade `length` along X: its sharpened stakes as one zigzag-topped plank wall, a
    rail behind — a long fence for a fraction of the round stakes' triangles."""
    n = max(1, round(length / stake))
    s = length / n
    outline = [(-length / 2, 0.0), (length / 2, 0.0)]
    for k in range(n, 0, -1):
        x1 = -length / 2 + s * k
        outline += [(x1, height), (x1 - s / 2, height + 0.4)]
    outline.append((-length / 2, height))
    b.prism(outline, 0.24, (0, 0, 0), WOOD)
    b.box((length, 0.1, 0.14), (0, 0.17, height * 0.75), DARK)


def shield(b):
    """A heater shield in the owner's colour with a gilded bar, hung on a wall's face: 0.7 m."""
    b.prism([(0.0, -0.45), (0.3, -0.12), (0.35, 0.3), (-0.35, 0.3), (-0.3, -0.12)], 0.05, (0, 0, 0), PLAYER)
    b.box((0.5, 0.06, 0.1), (0, -0.02, 0.08), GOLD)


def turret(b, radius=1.0, height=4.0):
    """A small drum turret under a slate cone and the owner's pennon: a yard gate's, a wall's corner,
    a coast's — the drum tower's silhouette for a fraction of its triangles."""
    b.cylinder(radius * 1.14, 0.8, (0, 0, 0.4), GREY, segments=10, top=radius, caps=False)
    b.cylinder(radius, height, (0, 0, height / 2), ASHLAR, segments=10)
    b.cylinder(radius * 1.08, 0.2, (0, 0, height - 0.1), GREY, segments=10, caps=False)
    b.box((0.1, 0.05, 0.6), (0, -radius - 0.01, height * 0.55), DARK)
    b.cylinder(radius * 1.15, radius * 1.7, (0, 0, height + radius * 0.85), SLATE, segments=10, top=0.03)
    top = height + radius * 1.7
    b.box((0.04, 0.04, 1.0), (0, 0, top + 0.4), IRON)
    b.prism([(0, 0), (0.8, 0.05), (0.55, 0.2), (0.8, 0.35), (0, 0.4)], 0.03, (0.02, 0, top + 0.5), PLAYER)


def pennon(b, height=5.0):
    """A swallow-tailed pennon in the owner's colour on a tall pole, a gilded knop."""
    b.cylinder(0.05, height, (0, 0, height / 2), DARK, segments=5)
    z = height - 0.8
    b.prism([(0, 0), (1.3, 0.05), (0.9, 0.35), (1.3, 0.65), (0, 0.7)], 0.04, (0.05, 0, z), PLAYER)
    b.cylinder(0.1, 0.25, (0, 0, height + 0.1), GOLD, segments=4, top=0.01)


#: Every piece by name, in sheet order.
PIECES = {
    f.__name__: f
    for f in (
        timber_wall, timber_window, timber_door, jetty, flint_wall, ashlar_wall, lancet, pointed_door,
        wall_corner, buttress, thatch_roof_square, thatch_roof_long, slate_roof_long, slate_roof_square,
        chimney, dormer, lean_to, rose_window, pinnacle, spire, church_tower, nave_bay, west_front,
        motte, palisade, timber_keep, curtain_wall, drum_tower, drum_roof, square_keep, gatehouse,
        watchtower, market_cross, well, banner_pole, oak_tree, elm_tree, hedge, haystack, barrels, hay_cart,
        ashlar_window, stockade, shield, turret, pennon,
    )
}


def build(name: str):
    """One piece as its own object, sampling the English atlas."""
    b = Builder(NATION)
    PIECES[name](b)
    return b.to_object(f"england_{name}")


def main():
    import sheet

    args = sov.args()
    out = Path(args[0]) if args else sov.REPO / "docs/art/england-kit.png"
    scene = sov.reset_scene()
    objs, failed = [], []
    for name in PIECES:
        obj = build(name)
        tris = sov.triangles(obj)
        budget = sov.BUDGET["prop"]["tris"]
        ok = tris <= budget
        print(f"  [{'ok' if ok else 'FAIL'}] {name}: {tris} triangles (prop budget {budget})")
        if not ok:
            failed.append(name)
        objs.append(obj)
    kit = bpy.data.collections.new("kit")
    scene.collection.children.link(kit)
    for o in objs:
        scene.collection.objects.unlink(o)
        kit.objects.link(o)
    sheet.render_sheet(scene, objs, out, per_row=7)
    sov.save(sov.REPO / "assets/source/kits/england.blend")
    print(f"kit: {len(objs)} pieces" + (f"; over budget: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
