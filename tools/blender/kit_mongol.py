"""The Mongol architecture kit: about fifty pieces the nation's camps are assembled from.

Round felt gers on lattice walls, roped and trimmed in blue and red, with painted orange doors and
crown rings; horsehair *tug* standards; corrals, carts and the ger carried whole on a wagon; a
palisade of sharpened stakes in the imperial age; the khan's great tent with a gilded crown as the
wonder (docs/art/moodboards.md, "Mongols": the silhouette is **the round tent and the tall tug**).
Their homes never turn to stone: gers grow larger and richer. What must stand for good — a fortress,
a foundry, a temple, a port — is built as Karakorum and the Yuan built it: rammed earth walls,
timber halls with red pillars under grey glazed tile, a white stupa. Every piece samples the
Mongol atlas (`atlas_mongol.png`), stands on z = 0 with its front to -Y, and is built at its own
origin, so a building places pieces with `Builder.at`:

    from blockout import Builder
    import kit_mongol as kit
    b = Builder("mongol")
    with b.at((3, 0, 0)):
        kit.ger_small(b)

    blender --background --factory-startup --python tools/blender/kit_mongol.py -- [out.png]

builds every piece, checks each against the prop budget, saves assets/source/kits/mongol.blend
(one object per piece) and renders the contact sheet (default docs/art/mongol-kit.png).
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402

import sov  # noqa: E402
from blockout import PLAYER, Builder  # noqa: E402

NATION = "mongol"
#: Fences and palisades come in 2 m bays.
BAY = 2.0
#: A house-sized ger: 3.8 m across on the 4 m footprint, its wall high enough for the door.
GER_R = 1.9
GER_WALL = 1.45
GER_RISE = 1.0
#: Segments round a ger: enough to read round from the game's camera.
ROUND = 16

# Swatches.
FELT = "mongol_felt"
RED = "mongol_red"
BLUE = "mongol_blue"
SKY = "mongol_sky_blue"
DOOR = "ger_door"
HIDE = "rawhide"
STAKE = "stake_wood"
HAIR = "horsehair"
ROPE = "rope"
WHITE = "whitewash"
GOLD = "gold_trim"
DARK = "dark_timber"
WOOD = "raw_wood"
IRON = "iron"
STONE = "grey_ashlar"
THATCH = "thatch"
STEEL = "steel"
GREEN = "leaf"


def around(t: float, r: float):
    """The point `r` out from the centre at angle `t` (radians), 0 being the front (-Y)."""
    return r * math.sin(t), -r * math.cos(t)


# --- gers -----------------------------------------------------------------------------------------

def ger_wall(b, r=GER_R, h=GER_WALL, swatch=FELT, segments=ROUND):
    """The felt-covered lattice wall: a drum with a dark skirt at the ground and two rope bands."""
    b.cylinder(r, h, (0, 0, h / 2), swatch, segments=segments)
    b.cylinder(r + 0.03, 0.16, (0, 0, 0.08), BLUE, segments=segments, caps=False)
    for z in (h * 0.38, h * 0.72):
        b.cylinder(r + 0.025, 0.05, (0, 0, z), ROPE, segments=segments, caps=False)


def trim_band(b, r=GER_R, z=GER_WALL - 0.14, height=0.26, band=BLUE, motif=WHITE, n=12, segments=ROUND):
    """The patterned band round the top of a ger's wall: a felt strip with a diamond motif."""
    b.cylinder(r + 0.035, height, (0, 0, z), band, segments=segments, caps=False)
    for k in range(n):
        t = 2 * math.pi * (k + 0.5) / n
        x, y = around(t, r + 0.05)
        b.box((height * 0.5, 0.04, height * 0.5), (x, y, z), motif, rot=(0, 45, math.degrees(t)))


def ger_door(b, r=GER_R, h=1.3, width=0.9):
    """The painted door in its frame, at the front of a wall of radius `r`."""
    y = -r - 0.02
    b.box((width + 0.2, 0.26, h + 0.12), (0, y, (h + 0.12) / 2), DOOR)
    b.box((width, 0.06, h), (0, y - 0.13, h / 2), RED)
    b.box((width * 0.7, 0.05, 0.1), (0, y - 0.16, h * 0.7), GOLD)
    b.box((width * 0.7, 0.05, 0.1), (0, y - 0.16, h * 0.3), GOLD)
    b.box((width + 0.5, 0.3, 0.1), (0, y - 0.02, h + 0.17), BLUE)  # the lintel's felt flap


def crown(b, z, radius=0.4, chimney=True):
    """The crown ring at the roof's top, painted orange, and the stovepipe through it."""
    b.cylinder(radius, 0.14, (0, 0, z + 0.07), DOOR, segments=8)
    b.cylinder(radius * 0.7, 0.06, (0, 0, z + 0.15), DARK, segments=8)
    if chimney:
        b.cylinder(0.08, 0.8, (radius * 0.45, radius * 0.3, z + 0.4), IRON, segments=5)


def roof_motifs(b, r, rise, z0, top, swatch=WHITE, n=12, size=0.5, at=0.22):
    """The felt appliqué on a roof: `n` diamonds lying on the cone, a share `at` of the way up from
    the eave."""
    run = r - top
    length = math.hypot(run, rise)
    for k in range(n):
        t = 2 * math.pi * (k + 0.5) / n
        across = (math.cos(t), math.sin(t), 0.0)  # along the eave
        up = (-math.sin(t) * run / length, math.cos(t) * run / length, rise / length)  # up the slope
        out = (math.sin(t) * rise / length, -math.cos(t) * rise / length, run / length)
        x, y = around(t, r - at * run)
        c = [x + 0.03 * out[0], y + 0.03 * out[1], z0 + at * rise + 0.03 * out[2]]
        w, h = size * 0.5, size * 0.7
        pts = [tuple(c[i] + d * v[i] for i in range(3)) for d, v in ((-h, up), (w, across), (h, up), (-w, across))]
        b.mesh(pts, [(0, 1, 2, 3)], swatch)


def ger_roof(b, r=GER_R, rise=GER_RISE, z0=GER_WALL, swatch=FELT, eave=0.15, top=0.4, segments=ROUND, edge=BLUE):
    """The roof: a shallow felt cone from the wall's top to the crown ring, its eave edged."""
    b.cylinder(r + eave, rise, (0, 0, z0 + rise / 2), swatch, segments=segments, top=top)
    b.cylinder(r + eave + 0.02, 0.09, (0, 0, z0 + 0.03), edge, segments=segments, caps=False)
    crown(b, z0 + rise, top)


def ger(b, r=GER_R, h=GER_WALL, rise=GER_RISE, roof=FELT, band=BLUE, motif=WHITE, motifs=None):
    """A whole ger: wall, trim, door and roof; `motifs` lays appliqué of that swatch on the roof."""
    ger_wall(b, r, h)
    trim_band(b, r, h - 0.14, 0.26, band, motif)
    ger_door(b, r, min(1.3, h - 0.1))
    ger_roof(b, r, rise, h, roof)
    if motifs:
        roof_motifs(b, r + 0.15, rise, h, 0.4, motifs, n=int(6 * r), size=0.17 * r + 0.1)


def ger_small(b):
    """A family ger, 3.8 m across: white felt, blue trim. The house."""
    ger(b)


def ger_red(b):
    """A family ger under a red felt roof."""
    ger(b, roof=RED, band=RED, motif=WHITE)


def ger_blue(b):
    """A richer ger, 4.8 m across, its blue roof laid with white appliqué."""
    ger(b, 2.4, 1.6, 1.25, roof=BLUE, band=RED, motif=GOLD, motifs=WHITE)


def ger_large(b):
    """A chief's ger, 6.4 m across, roof in blue with red appliqué: the town center's heart."""
    ger(b, 3.2, 1.85, 1.6, roof=BLUE, band=RED, motif=GOLD, motifs=RED)
    trim_band(b, 3.2, 0.5, 0.2, RED, GOLD, 16)


def ger_frame(b, r=GER_R, h=GER_WALL, rise=GER_RISE):
    """A ger going up: the lattice wall, the roof poles and the crown ring, no felt yet."""
    n = 14
    for k in range(n):
        t = 2 * math.pi * k / n
        x, y = around(t, r)
        for lean in (-38, 38):
            b.box((0.05, 0.05, h * 1.2), (x, y, h / 2), DOOR, rot=(0, lean, math.degrees(t)))
    b.box((1.1, 0.2, 1.4), (0, -r - 0.02, 0.7), DOOR)
    b.box((0.8, 0.22, 1.25), (0, -r - 0.02, 0.62), DARK)
    top = 0.4
    run = r - top
    length = math.hypot(run, rise)
    pitch = math.degrees(math.atan2(rise, run))
    for k in range(n):
        t = 2 * math.pi * (k + 0.5) / n
        x, y = around(t, (r + top) / 2)
        b.box((0.06, length, 0.06), (x, y, h + rise / 2), DOOR, rot=(pitch, 0, math.degrees(t)))
    crown(b, h + rise, top, chimney=False)
    for x in (-0.8, 0.8):  # the two posts that hold the crown up
        b.cylinder(0.06, h + rise, (x * 0.25, 0, (h + rise) / 2), DOOR, segments=5)


def golden_crown(b, z=0.0, size=1.0):
    """The gilded crown on the khan's great tent: a ring of points round an orb."""
    b.cylinder(0.75 * size, 0.4 * size, (0, 0, z + 0.2 * size), GOLD, segments=10)
    for k in range(8):
        t = 2 * math.pi * k / 8
        x, y = around(t, 0.68 * size)
        b.cylinder(0.12 * size, 0.55 * size, (x, y, z + 0.67 * size), GOLD, segments=4, top=0.0)
    b.dome(0.5 * size, (0, 0, z + 0.4 * size), GOLD, segments=8, rings=2)
    b.ball(0.16 * size, (0, 0, z + 1.05 * size), GOLD)
    b.cylinder(0.03 * size, 0.6 * size, (0, 0, z + 1.4 * size), GOLD, segments=4)


def ger_great(b):
    """The khan's great tent, 10 m across: two tiers of felt under a gilded crown, a portal with
    pillars, and the owner's banners over it. The wonder."""
    r, h, rise = 5.0, 2.4, 1.8
    seg = 24
    ger_wall(b, r, h, segments=seg)
    trim_band(b, r, h - 0.2, 0.4, RED, GOLD, 20, seg)
    trim_band(b, r, 0.55, 0.22, BLUE, GOLD, 20, seg)
    upper_r = 2.4
    b.cylinder(r + 0.2, rise, (0, 0, h + rise / 2), WHITE, segments=seg, top=upper_r + 0.2)
    b.cylinder(r + 0.22, 0.12, (0, 0, h + 0.04), RED, segments=seg, caps=False)
    roof_motifs(b, r + 0.2, rise, h, upper_r + 0.2, BLUE, 24, 0.8, at=0.3)
    z = h + rise
    b.cylinder(upper_r, 1.3, (0, 0, z + 0.65), FELT, segments=seg)
    trim_band(b, upper_r, z + 1.1, 0.3, RED, GOLD, 12, seg)
    b.cylinder(upper_r + 0.2, 1.4, (0, 0, z + 1.3 + 0.7), BLUE, segments=seg, top=0.6)
    roof_motifs(b, upper_r + 0.2, 1.4, z + 1.3, 0.6, WHITE, 12, 0.6)
    golden_crown(b, z + 2.7, 1.1)
    # The portal: a gilded frame between two red pillars under a felt canopy.
    y = -r - 0.1
    b.box((2.2, 0.4, 2.3), (0, y, 1.15), GOLD)
    b.box((1.6, 0.42, 1.9), (0, y - 0.02, 0.95), RED)
    for x in (-1.5, 1.5):
        b.cylinder(0.16, 2.9, (x, y - 0.9, 1.45), RED, segments=8)
        b.cylinder(0.24, 0.25, (x, y - 0.9, 2.95), GOLD, segments=8)
    b.box((3.6, 1.4, 0.12), (0, y - 0.65, 3.1), BLUE, rot=(-10, 0, 0))
    for x in (-2.8, 2.8):
        b.box((0.8, 0.05, 1.6), (x, -math.sqrt(r * r - x * x) - 0.1, h - 0.6), PLAYER, rot=(0, 0, math.degrees(math.asin(x / r))))


# --- gers on the move -----------------------------------------------------------------------------

def wheel(b, x=0.0, y=0.0, radius=0.7, width=0.14):
    """A spoked cart wheel standing in the X plane: rim, hub and four spokes."""
    b.cylinder(radius, width, (x, y, radius), WOOD, rot=(0, 90, 0), segments=10)
    b.cylinder(radius * 0.25, width + 0.08, (x, y, radius), DARK, rot=(0, 90, 0), segments=6)
    for a in (0, 45, 90, 135):
        b.box((width + 0.02, radius * 1.85, 0.05), (x, y, radius), DARK, rot=(a, 0, 0))


def cart(b):
    """A two-wheeled cart under an arched hide cover, its shafts to the front."""
    for x in (-0.9, 0.9):
        wheel(b, x, 0.2)
    b.box((1.5, 2.3, 0.18), (0, 0.2, 0.8), WOOD)
    for x in (-0.72, 0.72):
        b.box((0.08, 2.3, 0.3), (x, 0.2, 1.0), DARK)
    b.cylinder(0.68, 1.9, (0, 0.35, 0.95), HIDE, rot=(90, 0, 0), segments=8)
    for x in (-0.45, 0.45):
        b.box((0.08, 2.0, 0.08), (x, -1.7, 0.6), DARK, rot=(-12, 0, 0))


def ger_cart(b):
    """A ger carried whole on a broad wagon, 6 m long, for a camp that moves with its khan."""
    for x in (-1.45, 1.45):
        for y in (-1.1, 1.3):
            wheel(b, x, y, 0.8, 0.16)
    b.box((2.7, 3.8, 0.28), (0, 0.1, 1.15), WOOD)
    b.box((2.8, 3.9, 0.1), (0, 0.1, 1.33), DARK)
    with b.at((0, 0.1, 1.38)):
        ger_wall(b, 1.65, 1.3)
        trim_band(b, 1.65, 1.16, 0.24)
        ger_door(b, 1.65, 1.15, 0.8)
        ger_roof(b, 1.65, 0.95, 1.3, FELT)
    for x in (-0.5, 0.5):
        b.box((0.1, 2.6, 0.1), (x, -2.9, 0.85), DARK, rot=(-10, 0, 0))
    b.box((1.3, 0.12, 0.12), (0, -3.9, 0.62), DARK)  # the yoke


def felt_roll(b, length=1.6):
    """A rolled felt wall cover, tied with rope, lying along X."""
    b.cylinder(0.3, length, (0, 0, 0.3), FELT, rot=(0, 90, 0), segments=8)
    for x in (-length / 3, length / 3):
        b.cylinder(0.31, 0.06, (x, 0, 0.3), ROPE, rot=(0, 90, 0), segments=8)


def lattice_bundle(b):
    """A folded lattice wall section, its crossed slats showing, lying on two blocks."""
    for x in (-0.6, 0.6):
        b.box((0.2, 0.9, 0.15), (x, 0, 0.075), DARK)
    b.box((1.9, 0.8, 0.35), (0, 0, 0.33), DOOR)
    for k in range(6):
        b.box((0.05, 0.84, 0.37), (-0.8 + 0.32 * k, 0, 0.33), DARK, rot=(0, 30, 0))


def packed_ger(b):
    """A ger taken down and loaded on a cart: felt rolls, the lattice, the crown ring on top."""
    cart_bed = 0.9
    for x in (-1.0, 1.0):
        wheel(b, x, 0.2, 0.75)
    b.box((1.7, 2.6, 0.18), (0, 0.2, cart_bed), WOOD)
    for x in (-0.5, 0.5):
        b.box((0.08, 2.0, 0.08), (x, -1.8, 0.65), DARK, rot=(-12, 0, 0))
    with b.at((0, 0.7, cart_bed + 0.09)):
        lattice_bundle(b)
    with b.at((0, -0.25, cart_bed + 0.09)):
        felt_roll(b, 1.5)
    with b.at((0, 0.3, cart_bed + 0.6)):
        felt_roll(b, 1.4)
    b.cylinder(0.42, 0.14, (0, 0.6, cart_bed + 1.25), DOOR, segments=8)
    b.box((0.6, 0.45, 0.4), (0, -0.85, cart_bed + 0.29), RED)  # the painted chest


# --- standards ------------------------------------------------------------------------------------

def tug(b, x=0.0, y=0.0, height=5.2, hair=HAIR, size=1.0):
    """A *tug*: a pole crowned by a trident over a great bundle of horsehair."""
    b.cylinder(0.06 * size, height, (x, y, height / 2), DARK, segments=5)
    top = height
    b.cylinder(0.04 * size, 0.6 * size, (x, y, top + 0.3 * size), STEEL, segments=4, top=0.0)
    for side in (-1, 1):
        b.box((0.04 * size, 0.04 * size, 0.45 * size), (x + side * 0.14 * size, y, top + 0.15 * size), STEEL, rot=(0, side * 25, 0))
    b.cylinder(0.3 * size, 0.08 * size, (x, y, top - 0.06 * size), IRON, segments=8)
    # A small tug in a group is seen small: fewer faces, fewer loose strands.
    small = size < 1.0
    seg = 6 if small else 9
    # The hair falls from the disc as a spindle: swelling, then drawn in to a tail.
    b.cylinder(0.42 * size, 0.5 * size, (x, y, top - 0.35 * size), hair, segments=seg, top=0.3 * size)
    b.cylinder(0.16 * size, 1.3 * size, (x, y, top - 1.25 * size), hair, segments=seg, top=0.42 * size)
    strands = 3 if small else 5
    for k in range(strands):
        t = 2 * math.pi * k / strands
        dx, dy = around(t, 0.15 * size)
        b.box((0.07 * size, 0.07 * size, 0.7 * size), (x + dx, y + dy, top - 2.1 * size), hair, rot=(0, 0, math.degrees(t)))


def tug_black(b):
    """The black war standard, 5.8 m to its tip."""
    tug(b)
    b.cylinder(0.5, 0.3, (0, 0, 0.15), STONE, segments=6)


def tug_white(b):
    """The white standard of peace."""
    tug(b, hair=WHITE)
    b.cylinder(0.5, 0.3, (0, 0, 0.15), STONE, segments=6)


def tug_ring(b):
    """The nine standards: a great tug amid eight smaller on a round timber stand, 3 m across."""
    b.cylinder(1.5, 0.3, (0, 0, 0.15), WOOD, segments=10)
    b.cylinder(1.55, 0.08, (0, 0, 0.3), RED, segments=10)
    with b.at((0, 0, 0.3)):
        tug(b, 0, 0, 6.6, size=1.3)
        for k in range(8):
            x, y = around(2 * math.pi * k / 8, 1.2)
            tug(b, x, y, 3.8, size=0.7)


def banner_pole(b):
    """A tall pole with a crossbar and a hanging three-tailed banner in the owner's colour."""
    b.cylinder(0.06, 5.6, (0, 0, 2.8), DARK, segments=5)
    b.box((1.2, 0.06, 0.06), (0.55, 0, 5.3), DARK)
    tails = [(0.05, 0), (0.05, -1.9), (0.2, -1.6), (0.38, -2.2), (0.56, -1.7), (0.74, -2.2), (0.92, -1.6), (1.07, -1.9), (1.07, 0)]
    b.prism(tails, 0.04, (0, 0, 5.25), PLAYER)
    b.cylinder(0.04, 0.4, (0, 0, 5.8), STEEL, segments=4, top=0.0)


def ovoo(b):
    """An *ovoo*: a cairn of stones with a pole hung with blue scarves, where travellers stop."""
    b.cylinder(1.3, 0.6, (0, 0, 0.3), STONE, segments=7, top=0.9)
    b.cylinder(0.9, 0.6, (0, 0, 0.9), STONE, segments=7, top=0.35, rot=(0, 0, 20))
    for k, (dx, dy) in enumerate(((0.9, -0.6), (-1.0, -0.3), (0.3, 1.0), (-0.5, 0.8))):
        b.ball(0.28 + 0.04 * k, (dx, dy, 0.2), STONE)
    b.cylinder(0.05, 3.2, (0, 0, 2.2), WOOD, segments=5)
    for k in range(5):
        t = 2 * math.pi * k / 5
        dx, dy = around(t, 0.4)
        b.box((0.12, 0.03, 1.0), (dx, dy, 2.9 - 0.08 * k), SKY if k % 2 else BLUE, rot=(25, 0, math.degrees(t)))


# --- fences and defences --------------------------------------------------------------------------

def corral_fence(b):
    """A 2 m bay of corral: two rough posts and three rails, the middle one sagging."""
    for x in (-BAY / 2 + 0.06, BAY / 2 - 0.06):
        b.cylinder(0.08, 1.4, (x, 0, 0.7), STAKE, segments=5)
    for z, sag in ((0.45, 0), (0.8, 4), (1.15, 0)):
        b.box((BAY, 0.07, 0.08), (0, 0.06, z), STAKE, rot=(0, sag, 0))


def corral_gate(b):
    """A corral's gate bay: two tall posts and a hurdle of rails standing half open."""
    for x in (-BAY / 2 + 0.08, BAY / 2 - 0.08):
        b.cylinder(0.1, 1.7, (x, 0, 0.85), STAKE, segments=5)
    with b.at((-BAY / 2 + 0.15, 0, 0), turn=-35):
        for z in (0.4, 0.8, 1.2):
            b.box((1.7, 0.06, 0.08), (0.85, 0, z), STAKE)
        b.box((0.06, 0.07, 1.0), (1.6, 0, 0.8), STAKE)
        b.box((0.06, 0.07, 1.1), (0.85, 0, 0.8), STAKE, rot=(0, 38, 0))


def hitching_line(b):
    """A tethering line: two posts and a rope between them, 4 m."""
    for x in (-1.9, 1.9):
        b.cylinder(0.08, 1.6, (x, 0, 0.8), STAKE, segments=5)
        b.cylinder(0.12, 0.16, (x, 0, 1.55), DOOR, segments=5)
    b.box((3.8, 0.04, 0.04), (0, 0, 1.35), ROPE)
    for x in (-1.2, 0.0, 1.2):
        b.box((0.03, 0.03, 0.5), (x, 0, 1.1), ROPE, rot=(0, 10, 0))


def palisade(b):
    """A 2 m bay of palisade: sharpened stakes of uneven height, bound by two rails behind."""
    heights = (3.0, 3.3, 2.9, 3.2, 3.1, 2.8)
    step = BAY / len(heights)
    for k, h in enumerate(heights):
        x = -BAY / 2 + step * (k + 0.5)
        b.cylinder(0.16, h, (x, 0, h / 2), STAKE, segments=6)
        b.cylinder(0.16, 0.45, (x, 0, h + 0.22), STAKE, segments=6, top=0.0)
    for z in (0.9, 2.2):
        b.box((BAY, 0.1, 0.14), (0, 0.2, z), DARK)


def palisade_post(b):
    """The heavy post at a palisade's corner, lashed and capped with a horsehair tassel."""
    b.cylinder(0.32, 3.8, (0, 0, 1.9), STAKE, segments=7)
    b.cylinder(0.32, 0.5, (0, 0, 4.05), STAKE, segments=7, top=0.0)
    for z in (1.0, 2.6):
        b.cylinder(0.34, 0.1, (0, 0, z), ROPE, segments=7)
    b.cylinder(0.1, 0.7, (0, 0, 3.6), HAIR, segments=5, top=0.22)


def palisade_gate(b):
    """A palisade gate, 6 m: two stake towers, a lintel beam carrying a war standard, the leaves
    swung open."""
    for side in (-1, 1):
        with b.at((side * 2.3, 0, 0)):
            for dx in (-0.35, 0.35):
                for dy in (-0.35, 0.35):
                    b.cylinder(0.2, 4.4, (dx, dy, 2.2), STAKE, segments=6)
                    b.cylinder(0.2, 0.5, (dx, dy, 4.65), STAKE, segments=6, top=0.0)
            b.box((1.3, 1.3, 0.15), (0, 0, 3.6), DARK)
            b.box((1.0, 0.06, 1.0), (0, -0.62, 2.4), PLAYER)
    b.box((5.6, 0.3, 0.35), (0, 0, 4.0), DARK)
    b.box((5.4, 0.36, 0.12), (0, 0, 3.75), RED)
    with b.at((0, 0, 4.18)):
        tug(b, 0, 0, 2.6, size=0.8)
    for side in (-1, 1):
        with b.at((side * 1.6, 0, 0), turn=side * 70):
            for k in range(4):
                b.cylinder(0.11, 2.9, (-side * (0.15 + 0.27 * k), 0, 1.45), STAKE, segments=5)
            b.box((1.1, 0.1, 0.12), (-side * 0.55, 0.12, 1.8), DARK)


def watch_platform(b):
    """A watch platform: four poles, a deck at 4 m behind a stake parapet, a felt sunshade."""
    for x in (-1.1, 1.1):
        for y in (-1.1, 1.1):
            b.cylinder(0.12, 5.6, (x, y, 2.8), STAKE, segments=5)
    for z, rot in ((1.4, 30), (1.4, -30)):
        b.box((0.06, 0.06, 2.8), (0, -1.12, z + 0.6), DARK, rot=(0, rot, 0))
    b.box((2.7, 2.7, 0.16), (0, 0, 4.0), WOOD)
    for k in range(7):
        x = -1.2 + 0.4 * k
        for y in (-1.3, 1.3):
            b.box((0.12, 0.12, 0.9), (x, y, 4.5), STAKE)
            b.box((0.12, 0.12, 0.9), (y, x, 4.5), STAKE)
    b.cylinder(1.55, 0.7, (0, 0, 5.95), FELT, segments=8, top=0.15)
    b.cylinder(1.57, 0.08, (0, 0, 5.62), BLUE, segments=8, caps=False)
    b.box((0.05, 2.7, 0.05), (-1.0, 0, 2.2), DARK, rot=(0, 0, 0))  # a rung of the ladder
    b.box((0.08, 0.08, 4.2), (0, -1.6, 2.0), DARK, rot=(-12, 0, 0))
    b.box((0.08, 0.08, 4.2), (0.5, -1.6, 2.0), DARK, rot=(-12, 0, 0))
    for k in range(6):
        b.box((0.5, 0.06, 0.06), (0.25, -1.79 + 0.087 * k, 0.4 + 0.66 * k), DARK)


def stake_barrier(b):
    """A *chevaux de frise*: crossed sharpened stakes on a log, against horsemen, 3 m."""
    b.cylinder(0.16, 3.0, (0, 0, 0.5), STAKE, rot=(0, 90, 0), segments=6)
    for k in range(5):
        x = -1.2 + 0.6 * k
        for lean in (-40, 40):
            b.cylinder(0.06, 1.9, (x, 0, 0.6), STAKE, rot=(lean, 0, 0), segments=4, top=0.0)


# --- camp props -----------------------------------------------------------------------------------

def firepit(b):
    """A hearth: a ring of stones, burning logs and a cauldron on a tripod."""
    for k in range(8):
        x, y = around(2 * math.pi * k / 8, 0.7)
        b.ball(0.16, (x, y, 0.1), STONE)
    for a in (0, 60, 120):
        b.cylinder(0.07, 0.9, (0, 0, 0.12), DARK, rot=(0, 75, a), segments=5)
    b.cylinder(0.3, 0.15, (0, 0, 0.12), DOOR, segments=6, top=0.05)  # the embers
    foot, apex = 0.6, 1.6
    for k in range(3):
        with b.at(turn=120 * k):
            b.box((0.05, 0.05, math.hypot(foot, apex)), (0, -foot / 2, apex / 2), DARK, rot=(-math.degrees(math.atan2(foot, apex)), 0, 0))
    b.box((0.03, 0.03, 0.6), (0, 0, 1.3), IRON)  # the chain
    b.cylinder(0.3, 0.35, (0, 0, 0.95), IRON, segments=8, top=0.36)


def drying_rack(b):
    """A drying rack: two A-frames, a pole between, strips of meat and a hide hung to dry, 2.4 m."""
    for x in (-1.2, 1.2):
        for lean in (-15, 15):
            b.box((0.06, 0.06, 1.9), (x, 0, 0.9), STAKE, rot=(lean, 0, 0))
    b.box((2.6, 0.06, 0.06), (0, 0, 1.8), STAKE)
    for k in range(5):
        b.box((0.12, 0.04, 0.6), (-0.9 + 0.3 * k, 0, 1.45), RED)
    b.box((0.9, 0.04, 1.0), (0.75, 0, 1.25), HIDE)


def archery_target(b):
    """A round straw target on a timber stand, its face to the front."""
    for x in (-0.5, 0.5):
        b.box((0.08, 0.08, 1.6), (x, 0.25, 0.75), STAKE, rot=(-15, 0, 0))
    b.cylinder(0.65, 0.3, (0, 0, 1.0), THATCH, rot=(90, 0, 0), segments=10)
    b.cylinder(0.42, 0.04, (0, -0.16, 1.0), RED, rot=(90, 0, 0), segments=10)
    b.cylinder(0.2, 0.04, (0, -0.18, 1.0), WHITE, rot=(90, 0, 0), segments=8)
    for dx, dz in ((0.1, 0.05), (-0.25, 0.2), (0.3, -0.25)):
        b.box((0.02, 0.6, 0.02), (dx, -0.4, 1.0 + dz), DARK, rot=(5, 0, 0))


def weapon_rack(b):
    """A rack of bows in their cases, spears and a shield in the owner's colour, 2 m."""
    for x in (-0.9, 0.9):
        b.box((0.1, 0.1, 1.6), (x, 0, 0.8), STAKE)
    for z in (0.5, 1.4):
        b.box((2.0, 0.08, 0.08), (0, 0, z), STAKE)
    for k in range(3):
        b.box((0.05, 0.05, 2.2), (-0.6 + 0.25 * k, -0.08, 1.1), WOOD, rot=(0, 6, 0))
        b.cylinder(0.04, 0.3, (-0.6 + 0.25 * k + 0.12, -0.08, 2.25), STEEL, segments=4, top=0.0)
    for k in range(2):
        b.box((0.22, 0.1, 0.9), (0.25 + 0.3 * k, -0.1, 0.95), HIDE, rot=(0, -8, 0))
    b.cylinder(0.35, 0.06, (0.0, -0.12, 0.95), PLAYER, rot=(90, 0, 0), segments=8)


def saddle_rack(b):
    """A rail with two saddles and their felt pads, 2 m."""
    for x in (-0.9, 0.9):
        b.box((0.1, 0.5, 0.9), (x, 0, 0.45), STAKE)
    b.box((2.0, 0.14, 0.12), (0, 0, 0.9), STAKE)
    for x in (-0.45, 0.45):
        b.box((0.7, 0.6, 0.06), (x, 0, 0.92), RED, rot=(0, 0, 0))
        b.box((0.5, 0.45, 0.22), (x, 0, 1.06), HIDE)
        b.box((0.12, 0.3, 0.25), (x, -0.2, 1.2), HIDE)


def hay_pile(b):
    """A heap of cut steppe grass for the horses, under a weighted rope net."""
    b.dome(1.2, (0, 0, 0), THATCH, segments=8, rings=2, rise=1.3)
    for a in (0, 60, 120):
        b.box((2.4, 0.04, 0.04), (0, 0, 0.75), ROPE, rot=(0, 0, a))


def water_trough(b):
    """A hollowed-log trough on two blocks, 2 m."""
    for x in (-0.7, 0.7):
        b.box((0.25, 0.6, 0.25), (x, 0, 0.125), DARK)
    b.box((2.0, 0.6, 0.35), (0, 0, 0.42), WOOD)
    b.box((1.8, 0.42, 0.05), (0, 0, 0.58), SKY)  # the water


def canopy(b):
    """A sunshade of felt in the owner's colour on four poles, over a trader's goods, 3 m."""
    for x in (-1.4, 1.4):
        for y in (-1.0, 1.0):
            b.cylinder(0.05, 2.3, (x, y, 1.15), STAKE, segments=4)
    b.box((3.2, 2.4, 0.08), (0, 0, 2.3), PLAYER, rot=(-5, 0, 0))
    for x in (-1.6, 1.6):
        b.box((0.04, 0.04, 0.8), (x, -1.3, 1.9), ROPE, rot=(-25, 0, 0))


def trade_goods(b):
    """Bales, painted chests and a carpet roll stacked for trade, 2 m."""
    for x, y, s in ((-0.55, 0, HIDE), (0.15, 0.1, FELT), (-0.2, 0.05, ROPE)):
        b.box((0.65, 0.55, 0.45), (x, y, 0.225 if s != ROPE else 0.675), s)
    b.box((0.7, 0.45, 0.45), (0.75, -0.05, 0.225), RED)
    b.box((0.72, 0.47, 0.06), (0.75, -0.05, 0.48), GOLD)
    b.cylinder(0.18, 1.6, (0.1, -0.55, 0.18), RED, rot=(0, 90, 0), segments=6)
    b.cylinder(0.19, 0.05, (0.85, -0.55, 0.18), BLUE, rot=(0, 90, 0), segments=6)


def platform(b):
    """A raised timber deck, 6 x 6 m and 0.6 m high, with steps at the front: under a ger of
    standing."""
    b.box((6.0, 6.0, 0.6), (0, 0, 0.3), WOOD)
    b.box((6.1, 6.1, 0.12), (0, 0, 0.62), DARK)
    b.box((6.12, 6.12, 0.14), (0, 0, 0.07), RED)
    for k in range(3):
        b.box((1.8, 0.9 - 0.3 * k, 0.2), (0, -3.0 - 0.45 + 0.15 * k, 0.1 + 0.2 * k), DARK)


def felt_mat(b):
    """A felt carpet laid before a door, red with a blue border, 2 x 1.4 m."""
    b.box((2.0, 1.4, 0.04), (0, 0, 0.02), BLUE)
    b.box((1.7, 1.1, 0.05), (0, 0, 0.025), RED)
    b.box((0.4, 0.4, 0.055), (0, 0, 0.03), GOLD, rot=(0, 0, 45))


def steppe_tree(b):
    """A lone elm of the steppe, wind-bent, with a broad flat crown."""
    b.cylinder(0.2, 2.6, (0.2, 0, 1.3), DARK, segments=6, top=0.12, rot=(0, 8, 0))
    b.cylinder(1.8, 0.9, (0.45, 0, 3.0), GREEN, segments=8, top=1.2)
    b.cylinder(1.3, 0.6, (0.2, 0.2, 3.6), "leaf_dark", segments=7, top=0.6)


def horse(b, coat="horse_bay"):
    """A steppe horse standing in a corral, head to the front (-Y): stocky, short-legged, a dark
    mane and tail. One mesh, no skeleton: a prop, not a unit."""
    b.box((0.5, 1.7, 0.66), (0, 0.05, 1.42), coat)
    for x in (-0.16, 0.16):
        for y in (-0.6, 0.68):
            b.box((0.13, 0.13, 1.12), (x, y, 0.56), coat)
    b.box((0.28, 0.34, 0.8), (0, -0.92, 1.86), coat, rot=(35, 0, 0))
    b.box((0.24, 0.56, 0.26), (0, -1.28, 2.12), coat, rot=(-15, 0, 0))
    b.box((0.08, 0.5, 0.16), (0, -0.88, 2.12), HAIR, rot=(35, 0, 0))  # the mane
    b.box((0.1, 0.12, 0.7), (0, 0.95, 1.3), HAIR, rot=(25, 0, 0))


def prayer_flags(b, start=(-2.0, 0.0, 2.4), end=(2.0, 0.0, 1.6), n=7):
    """A string of prayer flags from `start` to `end`: blue, white, red, green and yellow cloths on
    a rope, as the Buddhist Mongols hung them from their temples and ovoos."""
    dx, dy, dz = (end[i] - start[i] for i in range(3))
    run = math.hypot(dx, dy)
    yaw, pitch = math.degrees(math.atan2(dy, dx)), math.degrees(math.atan2(dz, run))
    length = math.hypot(run, dz)
    mid = tuple((start[i] + end[i]) / 2 for i in range(3))
    b.box((length, 0.03, 0.03), mid, ROPE, rot=(0, -pitch, yaw))
    colours = (BLUE, WHITE, RED, GREEN, GOLD)
    for k in range(n):
        t = (k + 0.5) / n
        at = (start[0] + dx * t, start[1] + dy * t, start[2] + dz * t - 0.18)
        b.box((0.26, 0.02, 0.32), at, colours[k % len(colours)], rot=(0, 0, yaw))


# --- what the khans built: Karakorum's walls and the Yuan's halls ---------------------------------
# Where a building must stand for good — a fortress, a foundry, a temple, a port — the Mongols built
# as the craftsmen they brought from the conquered cities built: rammed earth walls, timber halls
# on stone plinths with red pillars and painted beams, under grey glazed tile.

TILE = "lead_dome"
#: Rammed earth, as Karakorum's walls and the Yuan's: the loess of the steppe.
EARTH = "felt"


def pavilion_roof(b, width=4.0, depth=3.0, rise=1.4, eave=0.5, flare=0.3, swatch=TILE):
    """A hipped roof of glazed tile in the Chinese manner: its eaves sag to the middle of each side
    and sweep up at the corners; a ridge along the longer side (a point over a square) with gilt
    ends. Over a `width` x `depth` block, set on the walls' top."""
    w, d = width / 2 + eave, depth / 2 + eave
    rx, ry = max(0.0, (width - depth) / 2), max(0.0, (depth - width) / 2)
    verts = [(-w, -d, flare), (0, -d, 0), (w, -d, flare), (w, 0, 0), (w, d, flare), (0, d, 0), (-w, d, flare), (-w, 0, 0)]
    c0, m0, c1, m1, c2, m2, c3, m3 = range(8)
    verts += [(-rx, -ry, rise), (rx, ry, rise)]
    r0, r1 = 8, 9
    if rx > 0:
        faces = [(c0, m0, c1, r1, r0), (c1, m1, c2, r1), (c2, m2, c3, r0, r1), (c3, m3, c0, r0)]
    elif ry > 0:
        faces = [(c0, m0, c1, r0), (c1, m1, c2, r1, r0), (c2, m2, c3, r1), (c3, m3, c0, r0, r1)]
    else:
        verts = verts[:9]
        faces = [(c0, m0, c1, r0), (c1, m1, c2, r0), (c2, m2, c3, r0), (c3, m3, c0, r0)]
    faces.append((m3, c3, m2, c2, m1, c1, m0, c0))  # the soffit, seen from below
    b.mesh(verts, faces, swatch)
    if rx > 0 or ry > 0:
        along = rx > 0
        length = 2 * (rx or ry) + 0.3
        b.box((length, 0.18, 0.2) if along else (0.18, length, 0.2), (0, 0, rise + 0.05), IRON)
        for s in (-1, 1):
            at = (s * length / 2, 0, rise + 0.2) if along else (0, s * length / 2, rise + 0.2)
            b.box((0.16, 0.16, 0.4), at, GOLD, rot=(0, -s * 20, 0) if along else (s * 20, 0, 0))
    else:
        b.cylinder(0.14, 0.5, (0, 0, rise + 0.2), GOLD, segments=5, top=0.03)


def timber_hall(b, width=6.0, depth=4.0, height=2.6, rise=None, door=True):
    """A Yuan timber hall: whitewashed walls on a stone plinth, red pillars along the front under
    a beam painted blue and gilt, lattice windows, an orange door, a tiled pavilion roof."""
    p = 0.4
    b.box((width + 0.6, depth + 0.6, p), (0, 0, p / 2), STONE)
    b.box((width, depth, height), (0, 0, p + height / 2), WHITE)
    n = max(2, round(width / 2.0)) + 1
    y = -depth / 2 - 0.12
    for i in range(n):
        x = -width / 2 + width * i / (n - 1)
        b.cylinder(0.15, height, (x, y, p + height / 2), RED, segments=6)
        if 0 < i < n - 1 and abs(x) > 0.6:
            b.box((0.8, 0.06, 0.9), (x - math.copysign(width / (n - 1) / 2, x), -depth / 2 - 0.03, p + height * 0.55), DARK)
    b.box((width + 0.2, 0.2, 0.32), (0, y, p + height - 0.16), BLUE)
    b.box((width + 0.22, 0.22, 0.07), (0, y, p + height - 0.36), GOLD)
    if door:
        b.box((1.2, 0.1, 1.9), (0, -depth / 2 - 0.04, p + 0.95), DOOR)
        b.box((0.9, 0.12, 1.7), (0, -depth / 2 - 0.05, p + 0.85), RED)
    with b.at((0, 0, p + height)):
        pavilion_roof(b, width, depth, rise if rise is not None else min(width, depth) * 0.42, eave=0.55)


def earth_wall(b, length=BAY, height=3.0):
    """A stretch of rammed earth wall, `length` along X: a stone footing, merlons on its front, a
    tile coping."""
    b.box((length, 0.9, height), (0, 0, height / 2), EARTH)
    b.box((length + 0.02, 0.96, 0.35), (0, 0, 0.175), STONE)
    b.box((length + 0.04, 1.0, 0.12), (0, 0, height + 0.06), TILE)
    n = max(1, round(length / 1.0))
    for k in range(n):
        b.box((0.5, 0.24, 0.45), (-length / 2 + length * (k + 0.5) / n, -0.38, height + 0.34), EARTH)


def corner_tower(b, size=2.8, height=4.2):
    """A square bastion of rammed earth, battered, with a little pavilion on its top under a tile
    roof and the owner's pennant."""
    r = size / math.sqrt(2)
    b.cylinder(r, height, (0, 0, height / 2), EARTH, segments=4, top=r * 0.88, rot=(0, 0, 45))
    b.cylinder(r * 1.01, 0.35, (0, 0, 0.175), STONE, segments=4, rot=(0, 0, 45))
    top = size * 0.88
    b.box((top + 0.1, top + 0.1, 0.14), (0, 0, height + 0.07), TILE)
    for x in (-top / 2 + 0.2, top / 2 - 0.2):
        for y in (-top / 2 + 0.2, top / 2 - 0.2):
            b.cylinder(0.1, 1.4, (x, y, height + 0.84), RED, segments=4)
    with b.at((0, 0, height + 1.5)):
        pavilion_roof(b, top - 0.2, top - 0.2, rise=0.9, eave=0.35, flare=0.25)
    b.cylinder(0.04, 1.6, (top / 2 - 0.2, -top / 2 + 0.2, height + 2.6), DARK, segments=4)
    b.box((0.7, 0.04, 0.45), (top / 2 + 0.15, -top / 2 + 0.2, height + 3.15), PLAYER)


def gate_tower(b, width=6.0):
    """A walled town's gate: a rammed earth gatehouse with its passage, a hall on its top under a
    double tile roof, the owner's plaque over the gate."""
    h = 3.6
    b.box((width, 3.0, h), (0, 0, h / 2), EARTH)
    b.box((width + 0.04, 3.06, 0.4), (0, 0, 0.2), STONE)
    b.box((2.0, 3.1, 2.5), (0, 0, 1.25), DARK)  # the passage
    b.box((2.3, 3.08, 0.25), (0, 0, 2.62), RED)
    b.box((1.3, 0.06, 0.6), (0, -1.55, 3.15), PLAYER)  # the plaque
    b.box((width + 0.1, 3.1, 0.14), (0, 0, h + 0.07), TILE)
    with b.at((0, 0, h - 0.4)):
        timber_hall(b, width - 1.6, 1.9, 1.5, rise=0.5, door=False)
    with b.at((0, 0, h + 1.5 + 0.6)):
        pavilion_roof(b, width - 2.6, 1.3, rise=0.9, eave=0.4, flare=0.25)


def stupa(b):
    """A white stupa of the Tibetan Buddhism the Yuan khans took up, as Kublai's at Dadu: a
    stepped white plinth, the bell of its body over a lotus base, a gilt spire of rings under a
    parasol, 7.5 m."""
    b.box((3.8, 3.8, 0.14), (0, 0, 0.07), STONE)
    b.box((3.6, 3.6, 0.7), (0, 0, 0.42), WHITE)
    b.box((2.9, 2.9, 0.5), (0, 0, 1.02), WHITE)
    b.box((2.94, 2.94, 0.1), (0, 0, 1.3), RED)
    b.cylinder(1.25, 0.5, (0, 0, 1.6), WHITE, segments=12, top=0.95)  # the lotus base
    b.cylinder(1.0, 0.25, (0, 0, 1.97), GOLD, segments=12, top=1.15, caps=False)
    b.cylinder(1.15, 1.0, (0, 0, 2.6), WHITE, segments=12, top=1.55)  # the bell, widening upward
    b.dome(1.55, (0, 0, 3.1), WHITE, segments=12, rings=2, rise=0.7, lantern=0.55)
    b.box((0.7, 0.1, 0.8), (0, -1.38, 2.75), RED, rot=(-14, 0, 0))  # the niche
    b.box((0.5, 0.12, 0.6), (0, -1.42, 2.72), GOLD, rot=(-14, 0, 0))
    b.box((1.1, 1.1, 0.45), (0, 0, 4.0), WHITE)  # the harmika
    b.box((1.2, 1.2, 0.1), (0, 0, 4.27), GOLD)
    b.cylinder(0.5, 2.3, (0, 0, 5.47), GOLD, segments=8, top=0.16)  # the spire of rings
    for z in (4.9, 5.5, 6.1):
        b.cylinder(0.5 - 0.33 * (z - 4.32) / 2.3 + 0.04, 0.08, (0, 0, z), DOOR, segments=8, caps=False)
    b.cylinder(0.75, 0.3, (0, 0, 6.75), GOLD, segments=8, top=0.2)  # the parasol
    b.ball(0.18, (0, 0, 7.05), GOLD)
    b.cylinder(0.03, 0.5, (0, 0, 7.4), GOLD, segments=4, top=0.0)


#: Every piece by name, in sheet order.
PIECES = {
    f.__name__: f
    for f in (
        ger_small, ger_red, ger_blue, ger_large, ger_frame, ger_great,
        ger_wall, trim_band, ger_door, ger_roof, golden_crown,
        ger_cart, packed_ger, cart, wheel, felt_roll, lattice_bundle,
        tug_black, tug_white, tug_ring, banner_pole, ovoo,
        corral_fence, corral_gate, hitching_line, palisade, palisade_post, palisade_gate, watch_platform, stake_barrier,
        firepit, drying_rack, archery_target, weapon_rack, saddle_rack, hay_pile, water_trough,
        canopy, trade_goods, platform, felt_mat, steppe_tree, horse, prayer_flags,
        pavilion_roof, timber_hall, earth_wall, corner_tower, gate_tower, stupa,
    )
}


#: Pieces that are a whole building on their own, held to the building budget, not the prop one.
WHOLE_BUILDINGS = {"ger_great"}


def build(name: str):
    """One piece as its own object, sampling the Mongol atlas."""
    b = Builder(NATION)
    PIECES[name](b)
    return b.to_object(f"mongol_{name}")


def main():
    import sheet

    args = sov.args()
    out = Path(args[0]) if args else sov.REPO / "docs/art/mongol-kit.png"
    scene = sov.reset_scene()
    objs, failed = [], []
    for name in PIECES:
        obj = build(name)
        tris = sov.triangles(obj)
        kind = "building" if name in WHOLE_BUILDINGS else "prop"
        budget = sov.BUDGET[kind]["tris"]
        ok = tris <= budget
        print(f"  [{'ok' if ok else 'FAIL'}] {name}: {tris} triangles ({kind} budget {budget})")
        if not ok:
            failed.append(name)
        objs.append(obj)
    kit = bpy.data.collections.new("kit")
    scene.collection.children.link(kit)
    for o in objs:
        scene.collection.objects.unlink(o)
        kit.objects.link(o)
    sheet.render_sheet(scene, objs, out, per_row=7)
    sov.save(sov.REPO / "assets/source/kits/mongol.blend")
    print(f"kit: {len(objs)} pieces" + (f"; over budget: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
