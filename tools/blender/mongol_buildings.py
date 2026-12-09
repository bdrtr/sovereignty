"""The Mongol buildings of every age, assembled from the kit (kit_mongol.py).

A Mongol town is a camp: round felt gers, horsehair standards, carts and corrals, and what tells
one building from another is what stands about its ger — weapon racks and a war standard at the
barracks, straw targets at the range, horses in a corral at the stable, canopies over bales at the
market, logs, ore or sacks at the camps. The tribal age is a small camp of white felt; the kingdom
age grows richer: larger gers under blue roofs laid with appliqué, timber decks, gilt crowns, more
standards. What must stand for good is built as Karakorum and the Yuan built it: rammed earth
walls, timber halls with red pillars under grey glazed tile, a white stupa (design document,
sections 3 and 10; docs/art/moodboards.md). The Industrial Age is a Mongolia that lived on as its
own, after Urga about 1900: yards fenced in planks, gers with iron stovepipes, whitewashed brick
halls under the grey tile, the telegraph; its own kinds (factory, telegraph tower, star fort) one
model each. A building's footprint centre is its origin and its
door faces -Y (the camera); `<kind>` is its tribal model, `<kind>_kingdom` its kingdom one,
`<kind>_industrial` its Industrial one. The
owner's colour is in the trim band of each building's own ger and on its banners and canopies.

    blender --background --factory-startup --python tools/blender/mongol_buildings.py -- [name ...]
    blender --background --factory-startup --python tools/blender/mongol_buildings.py -- --sheet out.png name ...

Builds through build_models.py's pipeline (footprint, budget, acceptance checks) into
assets/models/mongol/ and assets/source/mongol/; with no names, all of them. Exits 1 if any fails.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import blockout  # noqa: E402
import build_models  # noqa: E402
import damage  # noqa: E402
import industrial as ind  # noqa: E402
import kit_mongol as kit  # noqa: E402
from blockout import PLAYER, Builder  # noqa: E402


# --- the parts a camp is made of -----------------------------------------------------------------

def ger(b, r=1.75, h=1.45, rise=1.0, roof=kit.FELT, band=PLAYER, motif=kit.WHITE, n=8, applique=None,
        segments=12, crown=True):
    """A ger as a building sets it among others: the kit's ger (kit.ger) with fewer sides and one
    rope band, its unseen ends left open, so that a camp of several keeps within its budget. Its
    trim band is in the owner's colour unless `band` says otherwise; `applique` lays felt diamonds
    of that swatch on its roof."""
    b.cylinder(r, h, (0, 0, h / 2), kit.FELT, segments=segments, caps=False)
    b.cylinder(r + 0.03, 0.16, (0, 0, 0.08), kit.BLUE, segments=segments, caps=False)
    b.cylinder(r + 0.025, 0.05, (0, 0, h * 0.45), kit.ROPE, segments=segments, caps=False)
    kit.trim_band(b, r, h - 0.2, 0.36, band, motif, n, segments)
    kit.ger_door(b, r, min(1.3, h - 0.1))
    b.cylinder(r + 0.15, rise, (0, 0, h + rise / 2), roof, segments=segments, top=0.4, caps=False)
    b.cylinder(r + 0.17, 0.09, (0, 0, h + 0.03), kit.BLUE if roof != kit.BLUE else kit.RED, segments=segments, caps=False)
    if crown:
        kit.crown(b, h + rise, 0.4)
    else:
        b.cylinder(0.42, 0.1, (0, 0, h + rise + 0.05), kit.DOOR, segments=8)
    if applique:
        kit.roof_motifs(b, r + 0.15, rise, h, 0.4, applique, n=max(6, int(4 * r)), size=0.17 * r + 0.15)


def tug(b, x, y, height=5.2, size=1.0, hair=kit.HAIR, z=0.0):
    """A horsehair standard on a little stone foot."""
    with b.at((x, y, z)):
        b.cylinder(0.35 * size + 0.1, 0.25, (0, 0, 0.125), kit.STONE, segments=5)
        kit.tug(b, 0, 0, height, hair, size)


def banner(b, x, y, z=0.0, turn=0.0):
    """The owner's three-tailed banner on its pole."""
    with b.at((x, y, z), turn):
        kit.banner_pole(b)


def hearth(b, x, y):
    """A camp hearth: a ring of stones, embers, a cauldron on a tripod."""
    with b.at((x, y, 0)):
        b.cylinder(0.65, 0.22, (0, 0, 0.11), kit.STONE, segments=8, caps=False)
        b.cylinder(0.5, 0.12, (0, 0, 0.06), kit.DOOR, segments=8, top=0.2)
        for k in range(3):
            with b.at(turn=120 * k):
                b.box((0.05, 0.05, 1.6), (0, -0.25, 0.75), kit.DARK, rot=(-18, 0, 0))
        b.cylinder(0.28, 0.32, (0, 0, 0.62), kit.IRON, segments=8, top=0.34)


def logs(b, x, y, rows=(4, 3, 2), length=2.4, r=0.22, along_y=True):
    """A stack of logs, `rows` from the bottom up."""
    for level, count in enumerate(rows):
        for k in range(count):
            off = (k - (count - 1) / 2) * 2 * r
            z = r + level * r * 1.7
            if along_y:
                b.cylinder(r, length, (x + off, y, z), kit.WOOD, rot=(90, 0, 0), segments=6)
            else:
                b.cylinder(r, length, (x, y + off, z), kit.WOOD, rot=(0, 90, 0), segments=6)


def lean_to(b, w=4.0, d=2.6, high=2.4, low=1.6, swatch=kit.HIDE):
    """A hide shelter: posts along its back and front, one sloping sheet over them, open at the
    front (-Y)."""
    n = max(2, round(w / 2.0) + 1)
    for i in range(n):
        x = -w / 2 + 0.1 + (w - 0.2) * i / (n - 1)
        b.cylinder(0.08, high, (x, d / 2 - 0.1, high / 2), kit.STAKE, segments=5)
        b.cylinder(0.08, low, (x, -d / 2 + 0.1, low / 2), kit.STAKE, segments=5)
    slope = math.degrees(math.atan2(high - low, d))
    b.box((w + 0.3, math.hypot(d, high - low) + 0.3, 0.07), (0, 0, (high + low) / 2 + 0.04), swatch, rot=(slope, 0, 0))


def sacks(b, spots, swatch=kit.WHITE):
    """Grain sacks: squat bags tied at the neck."""
    for (x, y) in spots:
        b.cylinder(0.32, 0.55, (x, y, 0.275), swatch, segments=6, top=0.22)
        b.cylinder(0.1, 0.14, (x, y, 0.6), kit.ROPE, segments=4)


def stones(b, spots, swatch=kit.STONE):
    """Rocks half sunk in the ground: `(x, y, radius)` each."""
    for (x, y, s) in spots:
        b.ball(s, (x, y, s * 0.7), swatch)


def open_cart(b, load=None):
    """A two-wheeled cart without its cover, shafts to the front (-Y); `load(b)` fills its bed."""
    for x in (-0.9, 0.9):
        kit.wheel(b, x, 0.2, 0.65)
    b.box((1.5, 2.2, 0.16), (0, 0.2, 0.78), kit.WOOD)
    for x in (-0.72, 0.72):
        b.box((0.08, 2.2, 0.36), (x, 0.2, 1.0), kit.DARK)
    for x in (-0.45, 0.45):
        b.box((0.08, 2.0, 0.08), (x, -1.65, 0.58), kit.DARK, rot=(-12, 0, 0))
    if load:
        with b.at((0, 0.2, 0.86)):
            load(b)


def wagon_wheels(b, xs, ys, radius=0.9):
    for x in xs:
        for y in ys:
            kit.wheel(b, x, y, radius, 0.18)


def corral(b, x0, x1, y0, y1, gate_at=None):
    """A corral of rough rails round `x0..x1` x `y0..y1`, its bays stretched to the sides; the gate
    in the front side's bay nearest `gate_at` (x)."""
    def side(ax, bx, ay, by, front=False):
        length = math.hypot(bx - ax, by - ay)
        n = max(1, round(length / kit.BAY))
        turn = math.degrees(math.atan2(by - ay, bx - ax))
        gate = None
        if front and gate_at is not None:
            gate = min(range(n), key=lambda i: abs(ax + (bx - ax) * (i + 0.5) / n - gate_at))
        for i in range(n):
            t = (i + 0.5) / n
            with b.at((ax + (bx - ax) * t, ay + (by - ay) * t, 0), turn, (length / n / kit.BAY, 1, 1)):
                (kit.corral_gate if i == gate else kit.corral_fence)(b)

    side(x1, x0, y0, y0, front=True)  # right to left: its gate swings in
    side(x1, x1, y0, y1)
    side(x1, x0, y1, y1)
    side(x0, x0, y1, y0)


def horse(b, x, y, turn=0.0, coat="horse_bay"):
    """A horse under a saddle cloth in the owner's colour."""
    with b.at((x, y, 0), turn):
        kit.horse(b, coat)
        b.box((0.56, 0.7, 0.3), (0, -0.1, 1.68), PLAYER)


def stakes(b, x0, y0, x1, y1, height=2.6, step=0.32):
    """A light run of palisade from (x0, y0) to (x1, y1): sharpened four-sided stakes and a rail."""
    length = math.hypot(x1 - x0, y1 - y0)
    n = max(2, round(length / step))
    for k in range(n):
        t = (k + 0.5) / n
        x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
        h = height * (0.92 + 0.08 * ((k * 7) % 3) / 2)
        b.cylinder(0.17, h, (x, y, h / 2), kit.STAKE, segments=4)
        b.cylinder(0.17, 0.4, (x, y, h + 0.2), kit.STAKE, segments=4, top=0.0)
    b.box((length, 0.1, 0.14), ((x0 + x1) / 2, (y0 + y1) / 2, height * 0.7), kit.DARK,
          rot=(0, 0, math.degrees(math.atan2(y1 - y0, x1 - x0))))


def open_shed(b, w, d, height=2.4, roof_rise=1.0):
    """An open shed of red posts under a tile pavilion roof, as the Yuan's ports and workshops
    stored their goods."""
    for x in (-w / 2, w / 2):
        for y in (-d / 2, d / 2):
            b.cylinder(0.13, height, (x, y, height / 2), kit.RED, segments=6)
    b.box((w + 0.2, 0.18, 0.26), (0, -d / 2, height - 0.1), kit.BLUE)
    b.box((w + 0.2, 0.18, 0.26), (0, d / 2, height - 0.1), kit.BLUE)
    with b.at((0, 0, height)):
        kit.pavilion_roof(b, w, d, rise=roof_rise, eave=0.45, flare=0.25)


# --- the tribal age's kinds, tribal and kingdom ---------------------------------------------------

def town_center(b):
    # The chief's ger at the back of the camp's ground, blue-roofed under red appliqué; a family
    # ger and a cart before it, the black war standard, a hearth; 10 x 10 m.
    with b.at((0.5, 1.7, 0)):
        ger(b, 2.9, 1.85, 1.5, roof=kit.BLUE, motif=kit.GOLD, applique=kit.RED, segments=16, n=12)
    with b.at((-3.1, -2.5, 0), 25):
        ger(b, 1.6, 1.4, 0.95, roof=kit.RED, band=kit.RED, n=6)
    with b.at((3.6, -2.4, 0), -20):
        kit.cart(b)
    tug(b, -3.6, 2.7, 5.6)
    hearth(b, 0.3, -2.7)
    banner(b, 3.9, 1.6)


def town_center_kingdom(b):
    # The chief's ger grown into a khan's: larger, on a red-edged timber deck, a gilt crown on its
    # roof, the black and the white standards flanking its steps; a blue family ger and the owner's
    # banner by it.
    with b.at((0.9, 1.3, 0), 0, (1.1, 1.1, 1.0)):
        kit.platform(b)
    with b.at((0.9, 1.5, 0.68)):
        ger(b, 3.05, 2.0, 1.7, roof=kit.BLUE, motif=kit.GOLD, applique=kit.RED, segments=16, n=12, crown=False)
        b.cylinder(3.08, 0.2, (0, 0, 0.5), kit.RED, segments=16, caps=False)
        kit.golden_crown(b, 2.0 + 1.7, 0.7)
    tug(b, -1.2, -2.9, 5.6)
    tug(b, 3.0, -2.9, 5.6, hair=kit.WHITE)
    with b.at((-3.4, -2.7, 0), 20):
        ger(b, 1.55, 1.4, 1.0, roof=kit.BLUE, band=kit.RED, applique=kit.WHITE, n=6)
    banner(b, -3.9, 2.8)
    with b.at((-3.3, 0.4, 0), 90):
        kit.hitching_line(b)


def house(b):
    # A family ger of white felt, the owner's colour in its trim band, 4 x 4 m.
    ger(b, 1.75, 1.45, 1.0)


def house_kingdom(b):
    # The family ger grown richer: on a low red-edged deck, its roof blue under white appliqué,
    # gilt diamonds in its band.
    b.box((3.9, 3.9, 0.25), (0, 0, 0.125), kit.WOOD)
    b.box((3.96, 3.96, 0.08), (0, 0, 0.04), kit.RED)
    with b.at((0, 0.1, 0.25)):
        ger(b, 1.8, 1.55, 1.15, roof=kit.BLUE, motif=kit.GOLD, applique=kit.WHITE)


def barracks(b):
    # A warriors' ger under a red roof, the black war standard, and before them a drill ground:
    # racks of bows and spears, a practice post, a stake barrier against horsemen; 8 x 8 m.
    with b.at((-1.5, 1.6, 0)):
        ger(b, 2.1, 1.6, 1.2, roof=kit.RED, motif=kit.WHITE)
    tug(b, 2.6, 2.6, 6.0)
    with b.at((2.1, 0.3, 0), 0, (1.2, 1.2, 1.2)):
        kit.weapon_rack(b)
    with b.at((2.1, -1.5, 0), 0, (1.2, 1.2, 1.2)):
        kit.weapon_rack(b)
    with b.at((-1.2, -3.2, 0)):
        kit.stake_barrier(b)
    for x in (-2.4, -0.4):  # practice posts wrapped in hide
        b.cylinder(0.1, 1.9, (x, -1.4, 0.95), kit.DARK, segments=5)
        b.cylinder(0.26, 0.8, (x, -1.4, 1.35), kit.HIDE, segments=6)


def barracks_kingdom(b):
    # The drill ground behind a palisade gate flying the owner's colours, stakes running back from
    # it; two warriors' gers, a red and a blue, the racks and the war standard inside.
    with b.at((0, -3.0, 0)):
        kit.palisade_gate(b)
    for side in (-1, 1):
        stakes(b, side * 3.6, -2.6, side * 3.6, 1.0)
    with b.at((-1.6, 1.8, 0)):
        ger(b, 2.1, 1.7, 1.3, roof=kit.RED, motif=kit.WHITE, applique=kit.WHITE)
    with b.at((2.4, 2.6, 0)):
        ger(b, 1.45, 1.4, 0.95, roof=kit.BLUE, band=kit.RED, n=6)
    with b.at((1.4, -0.4, 0)):
        kit.weapon_rack(b)
    tug(b, -1.3, -0.6, 4.8, size=0.85)


def lumber_camp(b):
    # A woodcutters' ger, logs stacked beside it, a cart loaded with more, a chopping block with
    # its axe; 6 x 6 m.
    with b.at((-1.35, 1.3, 0)):
        ger(b, 1.45, 1.3, 0.9, n=6)
    logs(b, 1.6, 1.2, rows=(4, 3, 2), length=2.6)
    with b.at((1.5, -1.9, 0), -90):
        open_cart(b, lambda b: logs(b, 0, 0, rows=(3, 2), length=2.0, r=0.2))
    b.cylinder(0.38, 0.5, (-2.0, -2.0, 0.25), kit.WOOD, segments=7)
    b.box((0.06, 0.06, 0.8), (-1.9, -2.0, 0.8), kit.DARK, rot=(0, 25, 0))
    b.box((0.25, 0.05, 0.18), (-1.75, -2.0, 1.12), kit.IRON, rot=(0, 25, 0))


def lumber_camp_kingdom(b):
    # The woodcutters now build gers: a lattice going up on its frame, folded lattices and felt
    # rolls ready, logs under a hide lean-to, a saw-horse, the owner's banner.
    with b.at((-1.2, 1.1, 0), 0, (0.85, 0.85, 0.95)):
        kit.ger_frame(b)
    with b.at((1.7, 1.2, 0), 90):
        lean_to(b, 3.0, 2.2, 2.3, 1.6)
    logs(b, 1.7, 1.2, rows=(3, 2), length=2.4, along_y=True)
    with b.at((-1.4, -1.9, 0)):
        kit.lattice_bundle(b)
    with b.at((-1.4, -1.9, 0.5)):
        kit.felt_roll(b, 1.4)
    for x in (0.9, 1.9):  # the saw-horse, a log across it
        b.box((0.08, 0.6, 0.9), (x, -1.8, 0.45), kit.DARK, rot=(25, 0, 0))
        b.box((0.08, 0.6, 0.9), (x, -1.8, 0.45), kit.DARK, rot=(-25, 0, 0))
    b.cylinder(0.2, 2.2, (1.4, -1.8, 0.9), kit.WOOD, rot=(0, 90, 0), segments=6)
    banner(b, 2.6, -0.4, turn=180)


def mill(b):
    # The camp's store: a felt ger for the grain and the curds, a hand quern before it, sacks, a
    # rack of meat drying; 6 x 6 m.
    with b.at((-1.2, 1.3, 0)):
        ger(b, 1.55, 1.35, 0.95, n=6)
    with b.at((1.7, 1.9, 0), 0, (0.75, 1, 1)):
        kit.drying_rack(b)
    b.cylinder(0.7, 0.3, (-1.2, -1.9, 0.15), kit.STONE, segments=10)  # the quern
    b.cylinder(0.6, 0.2, (-1.2, -1.9, 0.4), kit.STONE, segments=10)
    b.box((0.06, 0.06, 0.5), (-0.85, -1.9, 0.7), kit.DARK)
    sacks(b, ((1.0, -1.6), (1.7, -1.9), (1.3, -2.4), (2.1, -1.2)))


def mill_kingdom(b):
    # The store grown: a blue ger for the grain, two racks of meat, sacks under a canopy in the
    # owner's colour, a cart of sacks come in from the fields.
    with b.at((-1.2, 1.3, 0)):
        ger(b, 1.6, 1.45, 1.05, roof=kit.BLUE, band=kit.RED, applique=kit.WHITE, n=6)
    with b.at((1.75, 0.7, 0), 0, (0.72, 1, 1)):
        kit.drying_rack(b)
    with b.at((1.75, 2.1, 0), 0, (0.72, 1, 1)):
        kit.drying_rack(b)
    with b.at((1.4, -1.6, 0), 0, (0.8, 0.9, 0.95)):
        kit.canopy(b)
    sacks(b, ((0.8, -1.4), (1.5, -1.8), (2.1, -1.3), (1.2, -2.2)))
    b.cylinder(0.7, 0.3, (-1.6, -2.0, 0.15), kit.STONE, segments=10)
    b.cylinder(0.6, 0.2, (-1.6, -2.0, 0.4), kit.STONE, segments=10)
    b.box((0.06, 0.06, 0.5), (-1.25, -2.0, 0.7), kit.DARK)


def mining_camp(b):
    # A miners' ger, a heap of broken rock, an open cart of ore, picks by the heap; 6 x 6 m.
    with b.at((-1.3, 1.3, 0)):
        ger(b, 1.45, 1.3, 0.9, n=6)
    b.cylinder(1.3, 1.1, (1.5, 1.5, 0.55), kit.STONE, segments=7, top=0.35)  # the heap
    stones(b, ((0.6, 0.6, 0.3), (2.3, 0.6, 0.26), (1.0, 2.5, 0.28)))
    with b.at((1.3, -1.9, 0), -90):
        open_cart(b, lambda b: (b.cylinder(0.6, 0.35, (0, 0, 0.17), kit.STONE, segments=6, top=0.3),
                                stones(b, ((-0.2, 0.3, 0.18), (0.25, -0.2, 0.16)), "gold_trim")))
    for x in (-1.0, -0.6):  # picks leant against a block
        b.box((0.06, 0.06, 1.1), (x, -2.0, 0.55), kit.DARK, rot=(15, 0, 0))
        b.box((0.5, 0.06, 0.07), (x, -1.85, 1.08), kit.IRON, rot=(15, 0, 0))
    b.box((1.0, 0.5, 0.4), (-0.8, -2.3, 0.2), kit.STONE)
    banner(b, -2.8, 2.9)


def mining_camp_kingdom(b):
    # The diggings deepened: a timber headframe with its windlass over the shaft, two carts of ore,
    # a heap of rock, the miners' blue ger.
    b.box((2.0, 2.0, 0.15), (1.1, 1.1, 0.075), kit.DARK)  # the shaft's mouth
    for (x, y) in ((0.2, 0.2), (2.0, 0.2), (0.2, 2.0), (2.0, 2.0)):
        b.box((0.18, 0.18, 3.6), (x, y, 1.8), kit.STAKE, rot=(8 if y > 1 else -8, 0, 0))
    b.box((2.2, 0.2, 0.2), (1.1, 0.45, 3.4), kit.DARK)
    b.box((2.2, 0.2, 0.2), (1.1, 1.75, 3.4), kit.DARK)
    b.cylinder(0.3, 1.9, (1.1, 1.1, 3.55), kit.WOOD, rot=(0, 90, 0), segments=8)  # the windlass
    b.box((0.04, 0.04, 2.2), (1.1, 0.82, 2.4), kit.ROPE)
    b.box((0.5, 0.5, 0.4), (1.1, 0.82, 1.2), kit.WOOD)  # the bucket
    with b.at((-1.4, 1.4, 0)):
        ger(b, 1.45, 1.35, 1.0, roof=kit.BLUE, band=kit.RED, applique=kit.WHITE, n=6)
    with b.at((1.0, -1.9, 0), -90):
        open_cart(b, lambda b: (b.cylinder(0.6, 0.35, (0, 0, 0.17), kit.STONE, segments=6, top=0.3),
                                stones(b, ((-0.2, 0.3, 0.18), (0.25, -0.2, 0.16)), "gold_trim")))
    b.cylinder(0.9, 0.8, (-2.0, -2.0, 0.4), kit.STONE, segments=7, top=0.25)
    banner(b, -2.8, 2.9)



# --- the six tribal-age kinds in the Industrial Age -------------------------------------------------
# A Mongolia that lived on as its own (design document, section 3: the designer's "living Mongol"),
# after Urga at the turn of the 20th century: the camp settles into yards fenced with planks, the
# *khashaa*, each with its ger, warmed now by an iron stove whose pipe stands up from the crown;
# whitewashed brick halls under grey tile with upturned corners where the state sits and the
# soldiers sleep; the telegraph come over the steppe; steam at the camps, iron stacks.

def plank_fence(b, x0, y0, x1, y1, h=1.8):
    """A *khashaa* fence from (x0, y0) to (x1, y1), along X or along Y: close-set planks under a
    capping board, a post at each end."""
    along_x = abs(x1 - x0) >= abs(y1 - y0)
    length = abs(x1 - x0) if along_x else abs(y1 - y0)
    mid = ((x0 + x1) / 2, (y0 + y1) / 2)
    b.box((length, 0.08, h) if along_x else (0.08, length, h), (mid[0], mid[1], h / 2), kit.STAKE)
    b.box((length + 0.1, 0.16, 0.1) if along_x else (0.16, length + 0.1, 0.1), (mid[0], mid[1], h + 0.05), kit.DARK)
    for x, y in ((x0, y0), (x1, y1)):
        b.box((0.18, 0.18, h + 0.2), (x, y, (h + 0.2) / 2), kit.DARK)


def stovepipe(b, x, y, z, height=1.8):
    """An iron stove's pipe standing up out of a ger's crown, under its cap."""
    b.cylinder(0.09, height, (x, y, z + height / 2), kit.IRON, segments=5)
    b.cylinder(0.2, 0.12, (x, y, z + height + 0.08), kit.IRON, segments=5, top=0.05)


def brick_hall(b, w, d, storeys=1, storey=2.6, windows=3, rise=None, door=True):
    """A whitewashed brick hall on a stone plinth at the origin: a red course between its storeys,
    a painted frieze under the eaves, windows in blue frames along its front, the door in the middle
    of the ground floor, a grey tile pavilion roof."""
    p = 0.35
    h = storeys * storey
    b.box((w + 0.4, d + 0.4, p), (0, 0, p / 2), kit.STONE)
    b.box((w, d, h), (0, 0, p + h / 2), kit.WHITE)
    for k in range(1, storeys):
        b.box((w + 0.06, d + 0.06, 0.18), (0, 0, p + k * storey), kit.RED)
    b.box((w + 0.1, d + 0.1, 0.25), (0, 0, p + h - 0.125), kit.BLUE)
    y = -d / 2 - 0.03
    for k in range(storeys):
        z = p + k * storey + storey * 0.55
        for i in range(windows):
            x = -w / 2 + w * (i + 0.5) / windows
            if door and k == 0 and i == windows // 2:
                b.box((1.1, 0.08, 1.9), (x, y, p + 0.95), kit.DOOR)
                b.box((0.8, 0.1, 1.7), (x, y - 0.01, p + 0.85), kit.RED)
                continue
            b.box((0.8, 0.06, 1.0), (x, y, z), kit.BLUE)
            b.box((0.6, 0.08, 0.8), (x, y - 0.01, z), kit.DARK)
    with b.at((0, 0, p + h)):
        kit.pavilion_roof(b, w, d, rise if rise is not None else min(w, d) * 0.4, eave=0.45)


def telegraph_pole(b, x, y, height=5.2):
    """A telegraph pole: its crossarm and two insulators."""
    b.cylinder(0.1, height, (x, y, height / 2), kit.WOOD, segments=5)
    b.box((1.2, 0.1, 0.1), (x, y, height - 0.3), kit.DARK)
    for dx in (-0.5, 0.5):
        b.box((0.1, 0.1, 0.18), (x + dx, y, height - 0.16), kit.WHITE)


def town_center_industrial(b):
    # The government house of a settled Mongolia: a two-storey whitewashed hall under grey tile with
    # upturned corners, red pillars along its front; the khan's ger kept in the yard, its stove's
    # pipe through the crown; the yard fenced in planks, the black and the white standards at its
    # gate, a telegraph pole come in over the steppe; 10 x 10 m.
    with b.at((0.4, 2.7, 0)):
        brick_hall(b, 7.4, 3.6, storeys=2, windows=5)
        for k in range(6):
            b.cylinder(0.14, 2.6, (-3.6 + 7.2 * k / 5, -2.25, 0.35 + 1.3), kit.RED, segments=6)
        b.box((7.6, 0.9, 0.16), (0, -2.1, 3.0), kit.BLUE)  # the veranda's roof beam
        b.box((7.8, 1.1, 0.1), (0, -2.2, 3.12), kit.TILE)
    with b.at((-2.8, -1.4, 0)):
        ger(b, 1.8, 1.6, 1.2, roof=kit.BLUE, motif=kit.GOLD, applique=kit.RED, segments=12, n=8)
        stovepipe(b, 0.18, 0.12, 2.8)
    plank_fence(b, -4.9, -4.8, -1.3, -4.8)
    plank_fence(b, 1.3, -4.8, 4.9, -4.8)
    plank_fence(b, 4.9, -4.8, 4.9, 0.4)
    tug(b, -1.3, -4.4, 5.6)
    tug(b, 1.3, -4.4, 5.6, hair=kit.WHITE)
    telegraph_pole(b, 3.6, -2.6)
    banner(b, 2.2, -1.2)


def house_industrial(b):
    # A *khashaa*: a family's yard fenced in planks, its ger at the back warmed by an iron stove,
    # the pipe through the crown, the gate painted in the owner's colour; 4 x 4 m.
    with b.at((-0.3, 0.35, 0)):
        ger(b, 1.4, 1.4, 1.0, roof=kit.FELT, segments=12, n=6)
        stovepipe(b, 0.18, 0.12, 2.4, 1.6)
    plank_fence(b, -1.9, 1.85, 1.9, 1.85)
    plank_fence(b, -1.9, -1.9, -1.9, 1.85)
    plank_fence(b, 1.9, -0.6, 1.9, 1.85)
    plank_fence(b, -1.9, -1.9, 0.2, -1.9)
    b.box((1.5, 0.1, 1.7), (1.05, -1.9, 0.95), PLAYER)  # the gate
    b.box((1.9, 0.3, 0.14), (1.05, -1.9, 2.05), kit.DARK)  # its lintel
    b.box((0.18, 0.18, 2.1), (1.9, -1.9, 1.05), kit.DARK)
    logs(b, 1.35, -0.1, rows=(2, 1), length=1.0, r=0.16, along_y=False)


def barracks_industrial(b):
    # Barracks for a standing army: a long whitewashed brick barrack under grey tile, a soldiers'
    # ger beside the drill ground, a field gun, the black war standard and the owner's banner, the
    # ground fenced in planks with its gate; 8 x 8 m.
    with b.at((0, 2.3, 0)):
        brick_hall(b, 7.2, 3.0, windows=5)
    with b.at((2.2, -1.3, 0)):
        ger(b, 1.3, 1.35, 0.95, roof=kit.RED, motif=kit.WHITE, segments=12, n=6)
        stovepipe(b, 0.18, 0.12, 2.3, 1.4)
    ind.field_gun(b, (-1.2, -1.2), carriage=kit.DARK)
    tug(b, -2.9, -0.6, 5.6)
    plank_fence(b, -3.9, -3.8, -1.0, -3.8)
    plank_fence(b, 1.0, -3.8, 3.9, -3.8)
    banner(b, -0.8, -3.5)


def lumber_camp_industrial(b):
    # The steam sawmill: an open shed of red posts under grey tile over the saw and its engine, an
    # iron stack, logs come in by cart, planks stacked, the sawyers' ger; 6 x 6 m.
    with b.at((-0.8, 0.8, 0)):
        open_shed(b, 3.6, 2.6, height=2.5, roof_rise=0.9)
        b.box((2.0, 0.8, 0.8), (-0.5, -0.3, 0.4), kit.DARK)  # the saw bench
        ind.wheel(b, (-0.5, -0.3, 1.1), 0.45, kit.STEEL, spokes=2, segments=8, thickness=0.06)
        b.cylinder(0.42, 1.6, (1.2, 0.4, 0.62), kit.IRON, rot=(90, 0, 0), segments=8)  # the boiler
    ind.smokestack(b, (0.7, 2.5, 0), 7.0, radius=0.28, swatch=kit.IRON, crown=kit.DARK)
    logs(b, 2.2, -1.2, rows=(3, 2), length=2.2)
    for z in (0.1, 0.3, 0.5):
        b.box((2.0, 0.9, 0.16), (-1.4, -2.3, z), kit.WOOD)  # sawn planks
    with b.at((2.1, 1.9, 0)):
        ger(b, 0.85, 1.2, 0.8, segments=10, n=5)
    banner(b, 0.3, -2.6)


def mill_industrial(b):
    # The steam flour mill: a two-storey whitewashed hall under grey tile, its engine shed and iron
    # stack at the side, sacks before the door and more under a canopy; 6 x 6 m.
    with b.at((-0.7, 1.2, 0)):
        brick_hall(b, 3.8, 3.0, storeys=2, windows=2, door=False)
        b.box((1.0, 0.08, 1.9), (0.95, -1.53, 1.3), kit.DOOR)  # the loading door
    with b.at((2.05, 1.2, 0)):
        b.box((1.5, 2.2, 2.0), (0, 0, 1.0), kit.WHITE)
        with b.at((0, 0, 2.0)):
            kit.pavilion_roof(b, 1.5, 2.2, 0.6, eave=0.25, flare=0.15)
    ind.smokestack(b, (2.1, 2.6, 0), 7.5, radius=0.28, swatch=kit.IRON, crown=kit.DARK)
    sacks(b, ((0.6, -0.8), (1.2, -1.1), (0.9, -1.6), (1.6, -0.7)))
    with b.at((-1.5, -1.7, 0), 0, (0.8, 0.9, 0.95)):
        kit.canopy(b)
    sacks(b, ((-2.0, -1.6), (-1.3, -1.9), (-1.6, -1.3)))
    banner(b, 0.2, -2.5)


def mining_camp_industrial(b):
    # The pit: an iron headframe over the shaft with its wheel to the camera, the winding engine in
    # a whitewashed house and its iron stack behind, a track out of the shaft with an ore cart, the
    # spoil heap, the miners' banner; 6 x 6 m.
    b.box((1.8, 1.6, 0.3), (-1.0, -0.2, 0.15), kit.STONE)  # the shaft's collar
    b.box((1.2, 1.0, 0.06), (-1.0, -0.2, 0.31), kit.DARK)
    ind.headframe(b, (-1.0, -0.2), height=5.6, run=2.8)
    with b.at((1.7, 1.8, 0)):
        brick_hall(b, 2.0, 1.8, windows=1, door=False)
    ind.smokestack(b, (-2.3, 2.2, 0), 7.0, radius=0.28, swatch=kit.IRON, crown=kit.DARK)
    ind.rails(b, -1.0, -2.8, -0.9)
    ind.ore_cart(b, (-1.0, -2.0), load=kit.STONE)
    b.cylinder(1.0, 0.9, (1.6, -1.7, 0.45), kit.STONE, segments=7, top=0.25)  # the spoil heap
    banner(b, 0.3, -2.6)

# --- the kingdom-age kinds: one model each --------------------------------------------------------

def archery_range(b):
    # A shooting ground: three round straw targets before a bank of straw at the back, the archers'
    # canopy in the owner's colour at the shooting line with a rack of bows, a standard; 8 x 8 m.
    b.box((7.4, 1.0, 1.5), (0, 3.3, 0.75), kit.THATCH)
    b.box((7.5, 1.1, 0.1), (0, 3.3, 1.55), kit.ROPE)
    for x in (-2.5, 0.0, 2.5):
        with b.at((x, 2.3, 0), 0, (1.2, 1.2, 1.2)):
            kit.archery_target(b)
    for x in (-1.25, 1.25):  # lane posts
        for y in (-0.5, 1.4):
            b.cylinder(0.06, 0.8, (x, y, 0.4), kit.STAKE, segments=4)
            b.cylinder(0.08, 0.12, (x, y, 0.84), kit.RED, segments=4)
    with b.at((-1.9, -2.6, 0)):
        kit.canopy(b)
    with b.at((-1.9, -2.6, 0)):
        kit.felt_mat(b)
    with b.at((1.8, -3.0, 0)):
        kit.weapon_rack(b)
    tug(b, 3.5, -1.4, 4.8, size=0.85)


def stable(b):
    # A corral of rails with three horses under the owner's saddle cloths, the grooms' ger behind,
    # hay, a trough, a rack of saddles; 8 x 8 m.
    corral(b, -1.0, 3.9, -3.9, 0.9, gate_at=-0.2)
    horse(b, 0.6, -1.4, 160)
    horse(b, 2.4, -1.0, -150, "horse_grey")
    horse(b, 1.8, -2.9, 100)
    with b.at((-1.8, 2.3, 0)):
        ger(b, 1.7, 1.45, 1.0, roof=kit.RED, band=PLAYER, n=8)
    with b.at((2.0, 2.6, 0), 0, (0.9, 0.9, 0.9)):
        kit.hay_pile(b)
    with b.at((-2.8, -1.2, 0), 90):
        kit.water_trough(b)
    with b.at((-2.8, -3.2, 0)):
        kit.saddle_rack(b)
    with b.at((0.6, 1.9, 0), 0, (0.6, 1, 1)):
        kit.hitching_line(b)


def blacksmith(b):
    # The smith's forge in the open: a brick hearth under a hood drawing up into a tall chimney,
    # the bellows, an anvil on its block, a quench trough, a rack of the blades and shields it
    # makes; the smith's ger behind; 6 x 6 m.
    with b.at((-1.5, 1.5, 0)):
        ger(b, 1.4, 1.3, 0.9, roof=kit.RED, n=6)
    b.box((1.8, 1.3, 0.9), (1.4, 1.5, 0.45), "brick")  # the hearth
    b.box((1.3, 0.8, 0.06), (1.4, 1.4, 0.92), kit.DOOR)  # its coals
    for x in (0.65, 2.15):
        b.box((0.14, 0.14, 1.7), (x, 0.95, 0.85), kit.DARK)
    b.cylinder(1.05, 1.1, (1.4, 1.5, 2.25), "brick", segments=4, top=0.42, rot=(0, 0, 45))  # the hood
    b.box((0.6, 0.6, 2.2), (1.4, 1.5, 3.85), "brick")  # the chimney
    b.box((0.76, 0.76, 0.16), (1.4, 1.5, 5.0), kit.IRON)
    b.box((0.6, 0.8, 0.4), (0.2, 1.7, 0.6), kit.HIDE, rot=(0, -15, 0))  # the bellows
    b.box((0.45, 0.45, 0.6), (1.0, -1.0, 0.3), kit.DARK)  # the anvil's block
    b.box((0.8, 0.32, 0.26), (1.0, -1.0, 0.73), kit.IRON)
    b.cylinder(0.16, 0.3, (1.5, -1.0, 0.76), kit.IRON, rot=(0, 90, 0), segments=5, top=0.02)
    with b.at((2.4, -1.4, 0), 90, (0.6, 0.8, 1)):
        kit.water_trough(b)
    with b.at((-1.4, -2.0, 0)):  # the rack of blades and shields
        for x in (-0.9, 0.9):
            b.box((0.1, 0.1, 1.7), (x, 0, 0.85), kit.STAKE)
        b.box((2.0, 0.1, 0.1), (0, 0, 1.6), kit.STAKE)
        for k in range(4):
            b.box((0.09, 0.03, 1.0), (-0.6 + 0.3 * k, -0.06, 1.05), kit.STEEL)
            b.box((0.24, 0.05, 0.05), (-0.6 + 0.3 * k, -0.06, 1.5), kit.DARK)
        b.cylinder(0.32, 0.06, (0.45, -0.12, 0.75), kit.IRON, rot=(90, 0, 0), segments=8)
        b.cylinder(0.32, 0.06, (0.75, -0.14, 0.95), PLAYER, rot=(90, 0, 0), segments=8)


def market(b):
    # Traders' canopies in the owner's colour over bales and chests, a merchant's red ger behind,
    # a covered cart come in with goods; 8 x 8 m.
    for x in (-1.75, 1.75):
        with b.at((x, -2.0, 0)):
            kit.canopy(b)
            kit.trade_goods(b)
    with b.at((-1.8, 2.2, 0)):
        ger(b, 1.75, 1.5, 1.05, roof=kit.RED, band=PLAYER, applique=kit.WHITE, n=8)
    with b.at((2.4, 2.0, 0), -25):
        kit.cart(b)
    with b.at((0.4, 0.5, 0), 30, (0.9, 0.9, 0.9)):
        kit.trade_goods(b)


# --- the Empire and Sovereignty ages' (design document, sections 4 and 6) ---------------------------

def castle(b):
    # A walled court as Karakorum's: rammed earth walls with merlons, square bastions at the corners
    # under little tile pavilions, a gate tower with its hall on top in the front wall; inside, the
    # khan's blue ger under its gilt crown and the war standard; 14 x 14 m.
    c = 5.45
    for x in (-c, c):
        for y in (-c, c):
            with b.at((x, y, 0)):
                kit.corner_tower(b, 2.8, 4.2)
    inner = c - 1.4
    with b.at((0, c, 0), 180):
        kit.earth_wall(b, 2 * inner + 0.4)
    for x, turn in ((-c, -90), (c, 90)):
        with b.at((x, 0, 0), turn):
            kit.earth_wall(b, 2 * inner + 0.4)
    for s in (-1, 1):
        with b.at((s * (inner + 3.0) / 2, -c, 0)):
            kit.earth_wall(b, inner - 3.0 + 0.4)
    with b.at((0, -c, 0)):
        kit.gate_tower(b, 6.0)
    with b.at((0, 1.4, 0)):
        ger(b, 2.7, 2.0, 1.6, roof=kit.BLUE, motif=kit.GOLD, applique=kit.RED, segments=14, n=10, crown=False)
        kit.golden_crown(b, 3.6, 0.6)
    tug(b, -2.9, -2.6, 5.0, size=0.9)


def foundry(b):
    # The gun foundry of the craftsmen the khans brought from the Song cities: a casting hall under
    # grey tile, two brick furnace stacks behind it, a bronze gun on its carriage before the door,
    # charcoal heaped; 8 x 8 m.
    with b.at((0, 1.3, 0)):
        kit.timber_hall(b, 6.2, 3.4, 2.5)
    for x in (-2.6, 2.6):
        b.cylinder(0.75, 5.8, (x, 3.2, 2.9), "brick", segments=8, top=0.5)  # furnace stacks
        b.cylinder(0.6, 0.3, (x, 3.2, 5.95), kit.IRON, segments=8, top=0.45)
    with b.at((1.4, -2.4, 0)):  # the gun, its muzzle toward the camera
        for x in (-0.5, 0.5):
            b.cylinder(0.45, 0.12, (x, 0.2, 0.45), kit.WOOD, rot=(0, 90, 0), segments=8)
        b.box((0.6, 1.6, 0.3), (0, 0.6, 0.45), PLAYER, rot=(-12, 0, 0))
        b.cylinder(0.22, 2.0, (0, -0.2, 0.8), kit.GOLD, rot=(90, 0, 0), segments=8, top=0.16)  # bronze
        b.cylinder(0.24, 0.12, (0, -1.15, 0.8), kit.GOLD, rot=(90, 0, 0), segments=8)
        b.cylinder(0.27, 0.3, (0, 0.75, 0.8), kit.GOLD, rot=(90, 0, 0), segments=8)
    b.cylinder(0.9, 0.6, (-1.0, -2.6, 0.3), kit.IRON, segments=7, top=0.25)  # charcoal
    stones(b, ((0.1, -3.2, 0.18), (0.45, -3.4, 0.18), (0.25, -2.9, 0.18)), kit.STONE)
    tug(b, -3.1, -2.4, 5.2, size=0.9)
    banner(b, 3.5, -0.9, turn=180)


def temple(b):
    # A white stupa of the Tibetan Buddhism the Yuan khans took up, on its stepped plinth; a
    # red-pillared gate under tile with the owner's plaque before it; prayer flags strung from the
    # spire to banner poles; a bronze censer in the court; 8 x 8 m.
    with b.at((0, 1.2, 0)):
        kit.stupa(b)
    with b.at((0, -3.1, 0)):  # the gate
        for x in (-1.5, 1.5):
            b.cylinder(0.16, 2.8, (x, 0, 1.4), kit.RED, segments=6)
            b.cylinder(0.3, 0.3, (x, 0, 0.15), kit.STONE, segments=6)
        b.box((3.6, 0.3, 0.35), (0, 0, 2.55), kit.BLUE)
        b.box((3.4, 0.32, 0.08), (0, 0, 2.3), kit.GOLD)
        b.box((1.0, 0.06, 0.5), (0, -0.18, 2.0), PLAYER)
        with b.at((0, 0, 2.75)):
            kit.pavilion_roof(b, 3.4, 0.4, rise=0.55, eave=0.35, flare=0.22)
    for x in (-3.5, 3.5):
        banner(b, x, -1.6, 0.0, 180 if x > 0 else 0)
        kit.prayer_flags(b, (0, 1.2, 6.3), (x, -1.6, 5.0), n=7)
    for x in (-3.3, 3.3):
        kit.prayer_flags(b, (0, 1.2, 6.0), (x, 3.6, 2.4), n=6)
        b.cylinder(0.05, 2.6, (x, 3.6, 1.3), kit.STAKE, segments=4)
    b.cylinder(0.35, 0.5, (0, -1.4, 0.25), kit.STONE, segments=6)  # the censer
    b.cylinder(0.4, 0.45, (0, -1.4, 0.72), kit.GOLD, segments=8, top=0.3)
    b.cylinder(0.2, 0.3, (0, -1.4, 1.08), kit.GOLD, segments=6, top=0.05)


def wonder(b):
    # The khan's great tent (section 6), its two tiers of felt under the gilt crown, on a broad
    # timber deck with steps; the black and white standards before its portal, the owner's banners
    # at the deck's back corners; 16 x 16 m.
    b.box((15.4, 15.4, 0.2), (0, 0, 0.1), kit.STONE)
    with b.at((0, 0.5, 0.2), 0, (2.1, 2.1, 1.0)):
        kit.platform(b)
    with b.at((0, 0.9, 0.82)):
        kit.ger_great(b)
    tug(b, -3.3, -5.1, 5.6, size=0.95, z=0.82)
    tug(b, 3.3, -5.1, 5.6, size=0.95, hair=kit.WHITE, z=0.82)
    for x in (-6.4, 6.4):
        banner(b, x, 6.4, 0.82, 0 if x < 0 else 180)


def ordu(b):
    # The khan's court on the move (the *ordu*): his great ger carried whole on a broad wagon, blue
    # under red appliqué, a gilt crown on its roof, its shafts to the front; the black and white
    # standards and two lesser ones about it; 10 x 10 m.
    deck = 1.55
    with b.at((0, 0.8, 0)):
        wagon_wheels(b, (-2.15, 2.15), (-1.7, 1.9), 0.95)
        b.box((4.1, 5.4, 0.3), (0, 0.1, deck - 0.15), kit.WOOD)
        b.box((4.2, 5.5, 0.12), (0, 0.1, deck + 0.04), kit.DARK)
        b.box((4.24, 5.54, 0.1), (0, 0.1, deck - 0.3), kit.RED)
        with b.at((0, 0.1, deck + 0.1)):
            ger(b, 2.4, 1.75, 1.4, roof=kit.BLUE, motif=kit.GOLD, applique=kit.RED, segments=16, n=12, crown=False)
            kit.golden_crown(b, 1.75 + 1.4, 0.55)
        for x in (-0.7, 0.7):
            b.box((0.14, 3.6, 0.14), (x, -4.0, 1.0), kit.DARK, rot=(-12, 0, 0))
        b.box((2.4, 0.16, 0.16), (0, -5.6, 0.62), kit.DARK)  # the yoke
    tug(b, -3.9, -2.8, 5.8)
    tug(b, 3.9, -2.8, 5.8, hair=kit.WHITE)
    tug(b, -3.9, 2.6, 4.4, size=0.75)
    tug(b, 3.9, 2.6, 4.4, size=0.75)
    with b.at((0, -3.0, 0)):
        kit.felt_mat(b)


# --- the sea buildings (section 7): on the shore, their land half to -X, their water half to +X ---

def harbour(b):
    # A stone quay with a trader's ger on it and an open shed under grey tile over bales; a timber
    # landing on piles over the water, a jetty and a boat moored between; 8 x 8 m.
    b.box((4.0, 8.0, 0.35), (-2.0, 0, 0.175), kit.STONE)
    b.box((0.3, 8.0, 0.5), (-0.1, 0, 0.25), kit.WOOD)
    with b.at((-2.0, 2.0, 0.35)):
        ger(b, 1.6, 1.4, 1.0, roof=kit.BLUE, band=PLAYER, applique=kit.WHITE, n=6)
    with b.at((-2.0, -2.2, 0.35)):
        open_shed(b, 2.8, 2.2, 2.2, 0.9)
        b.box((0.9, 0.8, 0.8), (-0.5, 0.2, 0.4), kit.HIDE)
        b.box((0.8, 0.7, 0.6), (0.5, -0.1, 0.3), kit.FELT)
        b.box((0.7, 0.6, 0.5), (0.3, 0.5, 0.85), kit.RED)
    blockout.piles(b, 0.0, 4.0, -1.0, 4.0, swatch=kit.DARK)
    blockout.piles(b, 0.0, 4.0, -4.0, -3.2, deck=0.7, swatch=kit.DARK)
    blockout.boat(b, 3.0, (2.3, -2.1), swatch=kit.WOOD)
    b.box((0.9, 0.9, 0.8), (1.0, 3.0, 1.4), kit.HIDE)  # bales on the landing
    b.box((0.8, 0.7, 0.6), (1.9, 3.2, 1.3), kit.FELT)
    for (x, y) in ((3.7, 3.7), (3.7, -0.8), (3.7, -3.7)):
        b.cylinder(0.12, 1.5, (x, y, 0.75), kit.DARK, segments=5)  # mooring posts
    banner(b, 3.0, 1.3, 0.9, 180)


def dockyard(b):
    # A shipyard of the Yuan's fleets: a long open slipway shed of red posts under grey tile, a
    # junk on the stocks running out of it over the water, a shear-legs crane over her; the
    # shipwrights' ger and logs on the landing behind; 10 x 10 m.
    y0 = -2.4
    for x in (-4.7, -3.0, -1.3):
        for y in (y0 - 1.9, y0 + 1.9):
            b.cylinder(0.16, 3.6, (x, y, 1.8), kit.RED, segments=6)
    for y in (y0 - 1.9, y0 + 1.9):
        b.box((3.8, 0.22, 0.3), (-3.0, y, 3.45), kit.BLUE)
    with b.at((-3.0, y0, 3.6)):
        kit.pavilion_roof(b, 3.6, 3.4, rise=1.4, eave=0.45, flare=0.3)
    b.box((6.0, 3.0, 0.2), (-1.8, y0, 0.1), kit.STONE)  # the slip
    blockout.building_hull(b, 8.0, (0.8, y0, 0.4), planks=kit.DARK, ribs=kit.WOOD)
    for side in (-1, 1):  # the crane's shear legs, leaning out over her
        b.box((0.2, 0.2, 6.6), (2.0, y0 + side * 1.2, 3.1), kit.DARK, rot=(side * 10, 18, 0))
    b.box((0.2, 2.6, 0.2), (3.0, y0, 6.2), kit.DARK)
    b.box((0.04, 0.04, 2.8), (3.1, y0, 4.8), kit.ROPE)
    b.box((0.5, 0.5, 0.5), (3.1, y0, 3.3), kit.WOOD)
    blockout.piles(b, 0.5, 4.6, 1.2, 5.0, deck=0.9, swatch=kit.DARK)
    logs(b, 2.6, 3.1, rows=(4, 3), length=3.2, r=0.22, along_y=False)
    with b.at((-2.8, 2.9, 0)):
        ger(b, 1.6, 1.4, 1.0, roof=kit.RED, n=6)
    banner(b, -4.6, 0.4)


def coastal_tower(b):
    # A beacon tower of rammed earth on a rock plinth at the water's edge, battered, a pavilion on
    # its top under grey tile, loopholes, the owner's banner hung toward the land; 4 x 4 m.
    b.box((4.0, 4.0, 0.6), (0, 0, 0.3), kit.STONE)
    with b.at((0, 0, 0.6)):
        kit.corner_tower(b, 3.3, 5.4)
    b.cylinder(3.3 / math.sqrt(2) * 0.95, 0.3, (0, 0, 3.2), kit.TILE, segments=4, rot=(0, 0, 45))  # a string course
    top = 3.3 * 0.88
    for k in range(3):  # merlons round the deck
        t = -top / 2 + top * (k + 0.5) / 3
        for (x, y, sx, sy) in ((t, -top / 2, 0.45, 0.2), (t, top / 2, 0.45, 0.2), (-top / 2, t, 0.2, 0.45), (top / 2, t, 0.2, 0.45)):
            b.box((sx, sy, 0.5), (x, y, 6.25), kit.EARTH)
    tug(b, -1.55, -1.55, 3.4, size=0.6, z=0.6)
    for z in (2.8, 4.6):
        b.box((0.16, 0.06, 0.7), (-0.6, -1.5, z), kit.DARK)  # loopholes toward the land
        b.box((0.06, 0.16, 0.7), (1.5, 0.3, z), kit.DARK)  # and toward the sea
    b.box((1.2, 0.05, 1.5), (0.4, -1.47, 4.4), PLAYER, rot=(-5, 0, 0))
    for (x, y) in ((1.7, 1.7), (1.8, -1.6), (-1.6, 1.8)):
        b.ball(0.4, (x, y, 0.4), kit.STONE)


# --- the Industrial Age's own kinds: one model each ------------------------------------------------

def factory(b):
    # The wool and felt works of a settled Mongolia: a whitewashed shed under a sawtooth of grey
    # tile, its glass to the camera, a painted door; before it the office, a whitewashed hall in
    # the blue frieze under its pavilion roof, the owner's board over its door; the iron stack at
    # the back corner, bales of wool in the yard, a plank fence along the front with the owner's
    # banner at its gap; 8 x 8 m.
    with b.at((0, 2.2, 0)):
        b.box((7.4, 3.4, 0.35), (0, 0, 0.175), kit.STONE)
        b.box((7.0, 3.0, 2.8), (0, 0, 1.4), kit.WHITE)
        b.box((7.1, 3.1, 0.25), (0, 0, 2.68), kit.BLUE)
        ind.sawtooth(b, 7.0, 3.0, 2.8, 2, 1.0, kit.TILE)
        b.box((1.6, 0.1, 2.0), (2.0, -1.52, 1.35), kit.DOOR)  # the shed's door
    with b.at((-1.5, -0.7, 0)):
        brick_hall(b, 4.2, 2.2, windows=3)
        b.box((1.3, 0.06, 0.3), (0, -1.17, 2.45), PLAYER)  # the owner's board
    ind.smokestack(b, (2.8, 3.0, 0), 9.0, radius=0.4, swatch=kit.IRON, crown=kit.DARK)
    sacks(b, ((1.4, -1.4), (2.1, -1.7), (1.7, -2.3), (2.6, -2.2)))
    plank_fence(b, -3.9, -3.8, -0.9, -3.8)
    plank_fence(b, 0.9, -3.8, 3.9, -3.8)
    banner(b, 0.0, -3.2)


def telegraph_tower(b):
    # A telegraph tower of the steppe: four red posts leaning in, braced in dark timber, a deck at the
    # top with a little blue-roofed ger on it, its trim band in the owner's colour, the mast with its
    # insulators up through the ger's crown; 2 x 2 m.
    for x in (-0.8, 0.8):
        for y in (-0.8, 0.8):
            b.box((0.16, 0.16, 6.2), (x * 0.82, y * 0.82, 3.1), kit.RED, rot=(y * 3.5, -x * 3.5, 0))
    for z in (1.6, 3.4, 5.0):
        for side in (-1, 1):
            b.box((1.6, 0.08, 0.1), (0, side * 0.72, z), kit.DARK)
            b.box((0.08, 1.6, 0.1), (side * 0.72, 0, z), kit.DARK)
    b.box((1.9, 1.9, 0.14), (0, 0, 6.1), kit.WOOD)  # the deck
    with b.at((0, 0, 6.17)):
        ger(b, 0.8, 0.9, 0.55, roof=kit.BLUE, motif=kit.WHITE, n=4, segments=10, crown=False)
    ind.telegraph_mast(b, (0, 0, 7.6), 1.8)


def star_fort(b):
    # A frontier fort: rammed earth walls grassed on top under a plank palisade, a diamond bastion
    # at each corner with its gun; the painted gate under a lookout on red posts with its pavilion
    # roof, the black and the white standards before it; inside, the garrison's gers, their stoves'
    # pipes through the crowns, a whitewashed powder store, the owner's banner; 14 x 14 m.
    half = 4.4
    ind.bastions(b, half, 2.2, kit.EARTH, "leaf_dark", band=kit.STONE)
    for side in (-1, 1):
        with b.at((0, 0, 2.2)):
            plank_fence(b, -3.1, side * half, 3.1, side * half, h=1.0)
            plank_fence(b, side * half, -3.1, side * half, 3.1, h=1.0)
    b.box((1.7, 0.12, 2.1), (0, -half - 0.66, 1.05), kit.DOOR)  # the gate
    for x in (-1.1, 1.1):
        for y in (-half - 0.7, -half + 0.7):
            b.cylinder(0.13, 5.0, (x, y, 2.5), kit.RED, segments=6)
    b.box((2.6, 1.8, 0.18), (0, -half, 3.6), kit.DARK)  # the lookout's floor
    with b.at((0, -half, 5.0)):
        kit.pavilion_roof(b, 2.2, 1.4, rise=0.7, eave=0.3, flare=0.2)
    tug(b, -1.9, -half - 1.3, 5.0, size=0.8)
    tug(b, 1.9, -half - 1.3, 5.0, size=0.8, hair=kit.WHITE)
    for (x, y, r, roof) in ((-1.6, 1.3, 1.4, kit.BLUE), (1.7, 1.7, 1.2, kit.FELT)):
        with b.at((x, y, 0)):
            ger(b, r, 1.3, 0.9, roof=roof, segments=12, n=6)
            stovepipe(b, 0.16, 0.1, 2.2, 1.3)
    with b.at((2.4, -1.2, 0)):  # aside, clear of the lookout's roof from the camera
        brick_hall(b, 2.0, 1.6, windows=1)
    banner(b, -1.2, -1.6)


BUILDINGS = {
    f.__name__: f
    for f in (
        town_center, town_center_kingdom, house, house_kingdom, barracks, barracks_kingdom,
        lumber_camp, lumber_camp_kingdom, mill, mill_kingdom, mining_camp, mining_camp_kingdom,
        town_center_industrial, house_industrial, barracks_industrial, lumber_camp_industrial,
        mill_industrial, mining_camp_industrial,
        archery_range, stable, blacksmith, market, castle, foundry, temple, wonder, ordu,
        harbour, dockyard, coastal_tower, factory, telegraph_tower, star_fort,
    )
}


#: Every building has its damaged states (damage.py).
DAMAGED = tuple(BUILDINGS)
#: Above what height a building's faces are its upper ones, those damage takes away: a ger's roof
#: and the top of its wall; on what stands for good, its roofs and the tops of its walls.
UPPER = {"castle": 2.2, "coastal_tower": 3.4, "foundry": 2.6, "temple": 2.4, "dockyard": 2.4, "factory": 2.6, "telegraph_tower": 5.0, "star_fort": 2.2}
#: What a fallen camp leaves: torn felt and broken stakes; a fallen wall, earth and stone.
RUBBLE = {"castle": (kit.EARTH, kit.STONE), "coastal_tower": (kit.EARTH, kit.STONE), "foundry": ("brick", kit.STONE),
          "factory": (kit.WHITE, kit.STONE), "star_fort": (kit.EARTH, kit.STONE)}


def make(name: str):
    b = Builder(kit.NATION)
    base, level = damage.damaged(name)
    BUILDINGS[base](b)
    if level:
        kind = build_models.base_kind(base)
        damage.ruin(b, level, UPPER.get(kind, 1.2), rubble=RUBBLE.get(kind, (kit.FELT, kit.STAKE)), char=kit.DARK, soot=kit.IRON)
    obj = b.to_object(name)
    # Whatever leans into the ground (a barrier's stakes, a pick's handle, a half-buried stone) is
    # cut off at it: the model stands on z = 0.
    for v in obj.data.vertices:
        v.co.z = max(v.co.z, 0.0)
    # Centred on its footprint by its bounds: a standard or a cart off to one side is not to pull
    # the building off its cells.
    damage.recentre(obj)
    return obj


def sheet(out, names):
    """Renders the named buildings side by side through the game camera to `out`."""
    import sheet as sheets
    import sov

    scene = sov.reset_scene()
    sheets.render_sheet(scene, [make(n) for n in names], out, per_row=4)


def main():
    import sov

    args = sov.args()
    if args[:1] == ["--sheet"]:
        sheet(Path(args[1]), args[2:])
        return
    names = args or [*BUILDINGS, *(f"{n}_damaged{level}" for n in DAMAGED for level in damage.DAMAGE)]
    prints = build_models.footprints()
    failed = [n for n in names if not build_models.build_one(n, prints, make=make, folder="mongol", kind="building")]
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
