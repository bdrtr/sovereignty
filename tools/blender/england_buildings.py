"""The English buildings, assembled from the kit (kit_england.py).

The tribal age is a Saxon and Norman village: half-timbered walls of dark oak over ochre daub under
steep golden thatch, gables to the lane, palisades of sharpened stakes, a post mill, the motte. The
kingdom age stands on stone and goes up a storey: ashlar ground floors, jettied timber upper storeys
under slate or tile, drum turrets under slate cones, heraldic banners. The later ages are grey
ashlar and Gothic: the castle's drum towers and keep, the parish church's spire, the cathedral
(design document, sections 3 and 10; docs/art/moodboards.md, "England": the silhouette is **the drum
tower and the spire**). The Industrial Age is the Georgian and Victorian town: red brick, white
sashes, slate, a clock in a cupola, the Cornish engine house; its own kinds (the cotton mill, the
shutter telegraph, the coast's bastioned fort) one model each. A building's footprint centre is its
origin and its door faces -Y (the camera); `<kind>` is its tribal model, `<kind>_kingdom` its
kingdom one, `<kind>_industrial` its Industrial one.

    blender --background --factory-startup --python tools/blender/england_buildings.py -- [name ...]
    blender --background --factory-startup --python tools/blender/england_buildings.py -- --sheet out.png name ...

Builds through build_models.py's pipeline (footprint, budget, acceptance checks) into
assets/models/england/ and assets/source/england/; with no names, all of them. Exits 1 if any fails.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from mathutils import Vector  # noqa: E402

import blockout  # noqa: E402
import build_models  # noqa: E402
import damage  # noqa: E402
import industrial as ind  # noqa: E402
import kit_england as kit  # noqa: E402
from blockout import PLAYER, Builder  # noqa: E402

#: A timber storey's height and wall thickness; an ashlar storey's (kit.ashlar_wall and its kin).
S = kit.STOREY
W = kit.WALL
AS = kit.STOREY + 0.4
#: A jettied upper storey's height, and how far it stands out over the storey below.
UPPER = 2.4
JETTY = 0.5
TILE = "roof_tile"
FELT = "felt"


# --- helpers --------------------------------------------------------------------------------------

def plain(swatch=kit.DAUB, t=W, ph=S):
    """A bay with nothing on it — a back wall the camera never sees — as one box."""
    def bay(b):
        b.box((kit.BAY, t, ph), (0, 0, ph / 2), swatch)
    return bay


def walls(b, w, d, front=(), z=0.0, h=None, piece=kit.timber_wall, side=None, back=None, t=W, ph=S,
          corner=kit.OAK, side_bays=None):
    """The four walls of a `w` x `d` block from `ph`-tall pieces stretched to height `h`: its front
    bays from `front` (left to right, the rest `piece`), its sides `side` (default `piece`) in
    `side_bays` bays, its back `back` (default plain daub; False leaves it open), posts or quoins
    at the corners. A side is the nearest whole number of 2 m bays, stretched or narrowed to fit."""
    h = h or ph
    sz = h / ph
    nx = max(1, round(w / kit.BAY))
    ny = side_bays or max(1, round(d / 3.0))
    bx, by = w / nx, d / ny
    back = plain(t=t, ph=ph) if back is None else back
    for i in range(nx):
        x = -w / 2 + bx / 2 + bx * i
        f = front[i] if i < len(front) and front[i] else piece
        with b.at((x, -d / 2 + t / 2, z), 0, (bx / kit.BAY, 1, sz)):
            f(b)
        if back:
            with b.at((x, d / 2 - t / 2, z), 180, (bx / kit.BAY, 1, sz)):
                back(b)
    if side is not False:
        for j in range(ny):
            y = -d / 2 + by / 2 + by * j
            for sx, turn in ((-w / 2 + t / 2, -90), (w / 2 - t / 2, 90)):
                with b.at((sx, y, z), turn, (by / kit.BAY, 1, sz)):
                    (side or piece)(b)
    for x in (-w / 2 + t / 2, w / 2 - t / 2):
        for y in (-d / 2 + t / 2, d / 2 - t / 2):
            b.box((t + 0.06, t + 0.06, h), (x, y, z + h / 2), corner)


def upper(b, w, d, z, front=(), side=kit.timber_wall, back=None):
    """A jettied timber storey on a `w` x `d` storey whose top is at `z`: it stands JETTY out over
    the front on the ends of its joists, a moulded bressumer along them."""
    with b.at((0, -JETTY / 2, 0)):
        walls(b, w, d + JETTY, front=front, z=z, h=UPPER, side=side, back=back)
    n = max(2, round(w / 0.7))
    for k in range(n):
        x = -w / 2 + 0.2 + (w - 0.4) * k / (n - 1)
        b.box((0.12, JETTY + 0.1, 0.14), (x, -d / 2 - JETTY / 2 + 0.05, z - 0.07), kit.OAK)
    b.box((w + 0.04, 0.12, 0.2), (0, -d / 2 - JETTY + 0.04, z + 0.06), kit.OAK)


def roof(b, w, d, z, along="x", pitch=1.0, eave=0.35, swatch=kit.THATCH, gable=kit.DAUB):
    """A gable roof over a `w` x `d` block at height `z`, its ridge along X or Y, a ridge roll on a
    thatch, a ridge tile on slate or tile. Returns its rise."""
    turn = 0 if along == "x" else 90
    length, span = (w, d) if along == "x" else (d, w)
    with b.at((0, 0, z), turn):
        rise = kit.gable_roof(b, length, span, pitch, eave, swatch, gable)
        if swatch == kit.THATCH:
            b.cylinder(0.2, length + 2 * eave + 0.1, (0, 0, rise), kit.THATCH, rot=(0, 90, 0), segments=6)
            if along == "x":  # a lip along the front eave for the thatch's thickness
                drop = rise * eave / (span / 2)
                b.box((length + 2 * eave, 0.1, 0.26), (0, -span / 2 - eave + 0.04, -drop - 0.1), kit.THATCH)
        else:
            b.box((length + 2 * eave, 0.18, 0.12), (0, 0, rise + 0.02), kit.GREY if swatch == kit.SLATE else kit.DARK)
    return rise


def gable_timbers(b, w, d, z, rise, swatch=kit.OAK):
    """The oak framing of a gable facing the camera: tie beam, collar and king post."""
    y = -d / 2 - 0.04
    b.box((w, 0.08, 0.16), (0, y, z + 0.08), swatch)
    b.box((0.14, 0.08, rise * 0.8), (0, y, z + rise * 0.4), swatch)
    b.box((w * 0.55, 0.08, 0.12), (0, y, z + rise * 0.45), swatch)


def hip_roof(b, w, d, z, pitch=1.0, eave=0.35, swatch=kit.THATCH):
    """A hipped roof over a `w` x `d` block at height `z`, its ridge along X, every slope at the same
    pitch — from the camera a trapezoid, where a gable's front slope reads as a flat board. A thatch
    gets a ridge roll and a lip along its front eave for its thickness. Returns its rise."""
    rise = d / 2 * pitch
    hw, hd = w / 2 + eave, d / 2 + eave
    drop = rise * eave / (d / 2)
    r = max(0.05, hw - hd)
    verts = [(-hw, -hd, -drop), (hw, -hd, -drop), (hw, hd, -drop), (-hw, hd, -drop), (-r, 0, rise), (r, 0, rise)]
    with b.at((0, 0, z)):
        b.mesh(verts, [(0, 1, 5, 4), (2, 3, 4, 5), (3, 0, 4), (1, 2, 5), (3, 2, 1, 0)], swatch)
        if swatch == kit.THATCH:
            b.cylinder(0.18, 2 * r + 0.3, (0, 0, rise), kit.THATCH, rot=(0, 90, 0), segments=6)
            b.box((2 * hw, 0.1, 0.26), (0, -hd + 0.04, -drop - 0.1), kit.THATCH)
        else:
            b.box((2 * r + 0.1, 0.16, 0.1), (0, 0, rise + 0.02), kit.GREY if swatch == kit.SLATE else kit.DARK)
    return rise


def flat(b, outline, y, swatch):
    """A one-sided shape on a wall's face (toward -Y), outline counter-clockwise from the front: a
    window or a door laid on for a few triangles where a prism would take twenty."""
    b.mesh([(x, y, z) for x, z in outline], [tuple(range(len(outline)))], swatch)


def arch(b, x, z, width, spring, y, swatch, segments=2):
    """A flat pointed opening `width` wide, its jambs `spring` high, its sill at (x, z)."""
    flat(b, [(x + px, z + pz) for px, pz in kit.pointed_arch(width, spring, segments)], y, swatch)


def rect(b, x, z, width, height, y, swatch):
    """A flat rectangle on a wall's face, its bottom centre at (x, z)."""
    flat(b, [(x - width / 2, z), (x + width / 2, z), (x + width / 2, z + height), (x - width / 2, z + height)], y, swatch)


def beam(b, p0, p1, size, swatch):
    """A square timber `size` thick from point `p0` to point `p1`."""
    p0, p1 = Vector(p0), Vector(p1)
    d = p1 - p0
    rot = Vector((0, 0, 1)).rotation_difference(d).to_euler()
    b.box((size, size, d.length), tuple((p0 + p1) / 2), swatch, rot=tuple(math.degrees(a) for a in rot))


def shutters(b, x, y, z=1.75, gap=0.52):
    """A pair of painted shutters in the owner's colour either side of a window at (x, z)."""
    for side in (-1, 1):
        b.box((0.26, 0.05, 0.62), (x + side * gap, y, z), PLAYER)


def flint_run(b, length, height=1.5):
    """A low flint wall `length` along X under an ashlar coping."""
    b.box((length, 0.5, height), (0, 0, height / 2), kit.FLINT)
    b.box((length + 0.06, 0.6, 0.16), (0, 0, height + 0.08), kit.ASHLAR)


def hedge_run(b, length):
    """A clipped hedge `length` along X, round-topped."""
    b.box((length, 0.8, 0.9), (0, 0, 0.45), kit.LEAF_DARK)
    b.cylinder(0.4, length, (0, 0, 0.9), kit.LEAF_DARK, rot=(0, 90, 0), segments=6)


def rail_fence(b, x0, x1, y, step=1.3):
    """Posts and two rails from x0 to x1 along X."""
    n = max(1, round((x1 - x0) / step))
    for k in range(n + 1):
        b.box((0.14, 0.14, 1.2), (x0 + (x1 - x0) * k / n, y, 0.6), kit.OAK)
    for z in (0.5, 1.0):
        b.box((x1 - x0, 0.08, 0.1), ((x0 + x1) / 2, y, z), kit.WOOD)


def sack(b, at):
    b.cylinder(0.28, 0.6, (at[0], at[1], 0.3), FELT, segments=6, top=0.18)


def log_stack(b, x, y, length=2.4, rows=(3, 2, 1), r=0.26, along="y"):
    """Logs stacked in a pyramid, their length along `along`."""
    rot = (90, 0, 0) if along == "y" else (0, 90, 0)
    for row, n in enumerate(rows):
        for k in range(n):
            o = (k - (n - 1) / 2) * 2 * r
            at = (x + o, y, r + row * r * 1.7) if along == "y" else (x, y + o, r + row * r * 1.7)
            b.cylinder(r, length, at, kit.WOOD, rot=rot, segments=6)


def drum(b, r, h, merlons=8):
    """A round drum tower `r` across its shaft and `h` to its parapet: a battered foot, a string
    course, square merlons, a slate cone and the owner's pennon — the nation's silhouette."""
    b.cylinder(r * 1.12, h * 0.16, (0, 0, h * 0.08), kit.GREY, segments=10, top=r, caps=False)
    b.cylinder(r, h, (0, 0, h / 2), kit.ASHLAR, segments=10)
    b.cylinder(r * 1.05, 0.22, (0, 0, h - 0.11), kit.GREY, segments=10, caps=False)
    for k in range(merlons):
        t = 2 * math.pi * (k + 0.5) / merlons
        b.box((0.5, 0.4, 0.6), ((r - 0.15) * math.sin(t), -(r - 0.15) * math.cos(t), h + 0.3), kit.ASHLAR, rot=(0, 0, math.degrees(t)))
    for z in (h * 0.4, h * 0.7):
        rect(b, 0, z, 0.14, 0.8, -r - 0.02, kit.DARK)
    b.cylinder(r * 0.95, r * 1.5, (0, 0, h + r * 0.75), kit.SLATE, segments=10, top=0.03)
    with b.at((0, 0, h + r * 1.4), 0, (0.6, 0.6, 0.6)):
        kit.pennon(b, 2.6)


# --- the six tribal-age kinds, tribal and kingdom ------------------------------------------------

def town_center(b):
    # The thegn's hall: a long half-timbered hall under a steep thatch with a smoke louvre on its
    # ridge, a gabled porch to the yard, a palisade round the yard with an open gateway under the
    # owner's arms, a well and a haystack; 10 x 10 m.
    with b.at((0, 2.4, 0)):
        walls(b, 8.0, 4.4, front=(kit.timber_window, kit.timber_wall, kit.timber_wall, kit.timber_window))
        rise = roof(b, 8.0, 4.4, S, pitch=1.05, eave=0.4)
        b.box((0.6, 0.6, 0.6), (-2.4, 0, S + rise + 0.1), kit.OAK)  # the smoke louvre
        with b.at((-2.4, 0, S + rise + 0.4)):
            kit.gable_roof(b, 0.9, 0.9, 0.9, 0.12)
    with b.at((0, -0.9, 0)):  # the porch, its roof run back into the hall's
        walls(b, 2.4, 2.2, front=(kit.timber_door,), back=False)
        with b.at((0, 0.6, 0)):
            r = roof(b, 2.4, 3.4, S, along="y", pitch=1.3, eave=0.3)
            gable_timbers(b, 2.4, 3.4, S, r)
    for x0, x1 in ((-5.0, -1.5), (1.5, 5.0)):
        with b.at(((x0 + x1) / 2, -4.85, 0)):
            kit.stockade(b, x1 - x0, 2.0)
    for x, turn in ((-4.85, -90), (4.85, 90)):
        with b.at((x, 0, 0), turn):
            kit.stockade(b, 9.7, 2.0)
    for x in (-1.5, 1.5):  # the gateway
        b.box((0.34, 0.34, 3.2), (x, -4.85, 1.6), kit.OAK)
    b.box((3.4, 0.3, 0.3), (0, -4.85, 3.05), kit.OAK)
    with b.at((0, -5.03, 2.5)):
        kit.shield(b)
    with b.at((-2.8, -2.4, 0)):
        kit.well(b)
    with b.at((3.1, -3.0, 0), 0, (0.65, 0.65, 0.65)):
        kit.haystack(b)
    with b.at((2.2, -1.2, 0)):
        kit.banner_pole(b)


def town_center_kingdom(b):
    # The manor: a hall of ashlar gone up a jettied timber storey under slate, a crenellated solar
    # tower at its end flying the owner's banner, a flint wall round the yard, its gate between two
    # drum turrets, the market cross; 10 x 10 m.
    with b.at((1.6, 2.6, 0)):
        walls(b, 6.4, 4.0, front=(kit.ashlar_window, kit.pointed_door, kit.ashlar_window), piece=kit.ashlar_wall,
              side=kit.ashlar_wall, t=kit.STONE_WALL, ph=AS, corner=kit.GREY, back=plain(kit.ASHLAR, kit.STONE_WALL, AS))
        upper(b, 6.4, 4.0, AS, front=(kit.timber_window, kit.timber_window, kit.timber_window))
        with b.at((0, -JETTY / 2, 0)):
            roof(b, 6.4, 4.0 + JETTY, AS + UPPER, pitch=1.0, eave=0.3, swatch=kit.SLATE, gable=kit.ASHLAR)
        for x in (-2.1, 2.1):
            shutters(b, x, -2.0 - JETTY - 0.12, AS + 1.75 * UPPER / S, gap=0.42)
    with b.at((-3.2, 2.0, 0)):  # the solar tower
        b.box((3.2, 3.2, 9.6), (0, 0, 4.8), kit.ASHLAR)
        b.box((3.3, 3.3, 0.6), (0, 0, 0.3), kit.GREY)
        b.box((3.26, 3.26, 0.2), (0, 0, 6.0), kit.GREY)
        for z in (3.6, 7.0):
            arch(b, 0, z, 0.5, 0.9, -1.62, kit.DARK)
        for side in range(4):
            with b.at((0, 0, 0), 90 * side):
                for x in (-1.25, 0.0, 1.25):
                    b.box((0.55, 0.5, 0.7), (x, -1.35, 9.95), kit.ASHLAR)
        with b.at((0, 0, 9.6), 0, (0.6, 0.6, 0.6)):
            kit.banner_pole(b)
    for x0, x1 in ((-5.0, -1.9), (1.9, 5.0)):
        with b.at(((x0 + x1) / 2, -4.75, 0)):
            flint_run(b, x1 - x0)
    for x, turn in ((-4.75, -90), (4.75, 90)):
        with b.at((x, -2.4, 0), turn):
            flint_run(b, 4.7)
    with b.at((0, -4.75, 0)):  # the gateway: an ashlar arch under a crenellated parapet
        passage = list(reversed(kit.pointed_arch(2.4, 1.9, 3)[2:]))
        b.prism([(-1.9, 0), (-1.2, 0)] + passage + [(1.2, 0), (1.9, 0), (1.9, 3.8), (-1.9, 3.8)], 0.8, (0, 0, 0), kit.ASHLAR)
        for x in (-1.5, -0.5, 0.5, 1.5):
            b.box((0.5, 0.5, 0.55), (x, -0.1, 4.07), kit.ASHLAR)
        with b.at((0, -0.44, 3.15), 0, (0.8, 0.8, 0.8)):
            kit.shield(b)
    for x in (-2.4, 2.4):
        with b.at((x, -4.0, 0)):
            kit.pennon(b, 5.0)
    with b.at((-1.6, -1.8, 0)):
        kit.market_cross(b)


def house(b):
    # A cottage: half-timbered walls under a steep thatch, its gable and door to the lane, painted
    # shutters, a flint chimney; 4 x 4 m.
    w, d = 3.4, 3.4
    walls(b, w, d, front=(kit.timber_door, kit.timber_window))
    r = roof(b, w, d, S, along="y", pitch=1.15, eave=0.3)
    gable_timbers(b, w, d, S, r)
    with b.at((0.95, 1.0, S + 0.2)):
        kit.chimney(b)
    shutters(b, 0.85, -d / 2 - 0.08, gap=0.44)


def house_kingdom(b):
    # A town house: a flint footing, a timber storey, a jettied storey over it, a steep tile roof
    # with its gable to the street, painted shutters; 4 x 4 m.
    w, d = 3.4, 3.2
    with b.at((0, 0.3, 0)):
        b.box((w + 0.1, d + 0.1, 0.6), (0, 0, 0.3), kit.FLINT)
        walls(b, w, d, front=(kit.timber_door, kit.timber_window), z=0.6)
        z = 0.6 + S
        upper(b, w, d, z, front=(kit.timber_window, kit.timber_window))
        with b.at((0, -JETTY / 2, 0)):
            r = roof(b, w, d + JETTY, z + UPPER, along="y", pitch=1.2, eave=0.25, swatch=TILE)
            gable_timbers(b, w, d + JETTY, z + UPPER, r)
        with b.at((-1.0, 1.0, z + UPPER + 0.2)):
            kit.chimney(b)
        for x in (-0.85, 0.85):
            shutters(b, x, -d / 2 - JETTY - 0.08, z + 1.75 * UPPER / S, gap=0.44)


def barracks(b):
    # A long barrack hall under thatch at the back of an open drill yard fenced in rails, the owner's
    # shields hung along its front, straw men to strike at and a rack of spears; 8 x 8 m.
    with b.at((0, 2.1, 0)):
        walls(b, 7.2, 3.4, front=(kit.timber_window, kit.timber_door, kit.timber_wall, kit.timber_window))
        hip_roof(b, 7.2, 3.4, S, pitch=1.1, eave=0.35)
        for x in (-1.8, 0.45, 1.35):
            with b.at((x, -1.8, 1.55)):
                kit.shield(b)
    rail_fence(b, -3.8, -1.3, -3.8)
    rail_fence(b, 1.3, 3.8, -3.8)
    for x in (-3.8, 3.8):
        with b.at((x, -1.75, 0), 90):
            rail_fence(b, -2.05, 2.05, 0)
    for x in (-2.0, 0.0):  # straw men: a post, a crossbar for arms, a sack body, a head
        b.box((0.14, 0.14, 1.8), (x, -1.7, 0.9), kit.DARK)
        b.box((0.9, 0.12, 0.12), (x, -1.7, 1.45), kit.DARK)
        b.cylinder(0.28, 0.7, (x, -1.7, 1.35), kit.HAY, segments=6)
        b.cylinder(0.2, 0.3, (x, -1.7, 1.95), kit.HAY, segments=6)
    for x in (1.7, 2.1, 2.5, 2.9):  # a rack of spears
        b.cylinder(0.04, 2.4, (x, -1.5, 1.2), kit.IRON, segments=4)
    for x in (1.5, 3.1):
        b.box((0.12, 0.12, 1.7), (x, -1.5, 0.85), kit.OAK)
    b.box((1.8, 0.12, 0.12), (2.3, -1.5, 1.6), kit.OAK)
    with b.at((-3.1, -2.9, 0)):
        kit.banner_pole(b)


def barracks_kingdom(b):
    # The hall rebuilt in ashlar under a jettied storey and slate, the shields along its front; the
    # yard walled in flint, its gate between two drum turrets under slate cones; 8 x 8 m.
    with b.at((0, 2.0, 0)):
        walls(b, 7.2, 3.0, front=(kit.ashlar_window, kit.pointed_door, kit.ashlar_wall, kit.ashlar_window),
              piece=kit.ashlar_wall, t=kit.STONE_WALL, ph=AS, corner=kit.GREY, back=plain(kit.ASHLAR, kit.STONE_WALL, AS))
        upper(b, 7.2, 3.0, AS, front=(kit.timber_window, kit.timber_wall, kit.timber_wall, kit.timber_window))
        with b.at((0, -JETTY / 2, 0)):
            roof(b, 7.2, 3.0 + JETTY, AS + UPPER, pitch=1.0, eave=0.3, swatch=kit.SLATE, gable=kit.ASHLAR)
        for x in (0.55, 1.25):
            with b.at((x, -1.85, 1.7)):
                kit.shield(b)
    for x0, x1 in ((-3.8, -1.9), (1.9, 3.8)):
        with b.at(((x0 + x1) / 2, -3.75, 0)):
            flint_run(b, x1 - x0, 1.8)
    for x, turn in ((-3.75, -90), (3.75, 90)):
        with b.at((x, -1.85, 0), turn):
            flint_run(b, 3.8, 1.8)
    for x in (-1.5, 1.5):
        with b.at((x, -3.4, 0)):
            kit.turret(b, 0.75, 3.4)
    b.box((2.2, 0.6, 0.6), (0, -3.4, 3.0), kit.ASHLAR)
    b.box((0.14, 0.14, 1.8), (-1.6, -1.2, 0.9), kit.DARK)  # a pell to strike at
    b.cylinder(0.28, 0.7, (-1.6, -1.2, 1.35), kit.HAY, segments=6)
    for x in (1.6, 2.0, 2.4, 2.8):
        b.cylinder(0.04, 2.4, (x, -1.1, 1.2), kit.IRON, segments=4)
    b.box((1.6, 0.12, 0.12), (2.2, -1.1, 1.6), kit.OAK)


def lumber_camp(b):
    # A woodcutters' shed: a hipped thatch on oak posts over logs stacked to its eaves, a log pile,
    # a saw horse with a log on it, a chopping block with its axe, the owner's pennon; 6 x 6 m.
    with b.at((0, 1.2, 0)):
        for x in (-2.0, 0.0, 2.0):
            for y in (-1.1, 1.1):
                b.box((0.24, 0.24, 2.4), (x, y, 1.2), kit.OAK)
        for y in (-1.1, 1.1):
            b.box((4.3, 0.2, 0.22), (0, y, 2.3), kit.OAK)
        with b.at((0, 1.15, 0), 180, (2.1, 1, 0.85)):
            kit.timber_wall(b)
        hip_roof(b, 4.4, 2.6, 2.4, pitch=1.15, eave=0.4)
        log_stack(b, -0.9, 0.1, 1.8, rows=(4, 3, 2), r=0.24)
        log_stack(b, 1.2, 0.1, 1.8, rows=(3, 2), r=0.24)
    log_stack(b, -1.6, -2.0, 2.4, rows=(3, 2), r=0.22, along="x")
    for x in (0.5, 1.1):  # a saw horse and its log
        beam(b, (x, -2.0, 0), (x, -1.7, 0.9), 0.08, kit.OAK)
        beam(b, (x, -1.4, 0), (x, -1.7, 0.9), 0.08, kit.OAK)
    b.cylinder(0.2, 2.0, (0.8, -1.7, 0.95), kit.WOOD, rot=(0, 90, 0), segments=6)
    b.cylinder(0.42, 0.55, (2.3, -2.2, 0.275), kit.WOOD, segments=8)  # the chopping block
    beam(b, (2.3, -2.2, 0.5), (2.65, -2.45, 1.1), 0.06, kit.OAK)
    b.box((0.22, 0.05, 0.16), (2.3, -2.2, 0.6), kit.IRON)
    with b.at((-2.8, -1.2, 0)):
        kit.pennon(b, 4.5)


def lumber_camp_kingdom(b):
    # A timber store: its loft a jettied half-timbered storey on oak posts under slate, logs
    # stacked beneath, a saw pit before it with a log on its trestles; 6 x 6 m.
    with b.at((0, 1.0, 0)):
        with b.at((0, 1.4, 0), 180, (2.75, 1, 1)):
            plain()(b)
        for x in (-2.6, 2.6):
            with b.at((x, 0.0, 0), 90 if x > 0 else -90, (1.4, 1, 1)):
                kit.timber_wall(b)
        for x in (-2.6, -0.9, 0.9, 2.6):
            b.box((0.26, 0.26, S), (x, -1.3, S / 2), kit.OAK)
        b.box((5.5, 0.2, 0.24), (0, -1.3, S - 0.12), kit.OAK)
        upper(b, 5.5, 2.8, S, front=(kit.timber_window, kit.timber_wall, kit.timber_window))
        with b.at((0, -JETTY / 2, 0)):
            roof(b, 5.5, 2.8 + JETTY, S + UPPER, pitch=1.0, eave=0.2, swatch=kit.SLATE, gable=kit.DAUB)
        for row, n in enumerate((5, 4, 3)):
            for k in range(n):
                b.cylinder(0.25, 2.0, ((k - (n - 1) / 2) * 0.5, 0.2, 0.25 + row * 0.42), kit.WOOD, rot=(90, 0, 0), segments=6)
    for x in (-1.6, 0.6):  # the saw pit's trestles and the log on them
        b.box((0.16, 1.0, 1.0), (x, -2.2, 0.5), kit.OAK)
    b.cylinder(0.24, 3.0, (-0.5, -2.2, 1.2), kit.WOOD, rot=(0, 90, 0), segments=6)
    b.box((0.05, 0.05, 1.8), (-0.3, -2.2, 1.3), kit.IRON)
    with b.at((2.4, -2.2, 0)):
        kit.banner_pole(b)


def _sails(b, hub, length, angles, y):
    """A mill's four sails turning about a hub at `hub` (x, z), their faces to -Y: a stock and a
    sail of cloth on its lattice to one side of it."""
    hx, hz = hub
    b.cylinder(0.24, 0.5, (hx, y + 0.1, hz), kit.OAK, rot=(90, 0, 0), segments=8)
    for a in angles:
        s, c = math.sin(math.radians(a)), math.cos(math.radians(a))
        b.box((0.12, 0.12, length), (hx + s * length / 2, y, hz + c * length / 2), kit.OAK, rot=(0, a, 0))
        at = (hx + s * length * 0.6 + c * 0.46, y - 0.02, hz + c * length * 0.6 - s * 0.46)
        b.box((0.8, 0.04, length * 0.75), at, "plaster", rot=(0, a, 0))
        for k in (0.35, 0.85):
            bar = (hx + s * length * k + c * 0.46, y - 0.05, hz + c * length * k - s * 0.46)
            b.box((0.86, 0.05, 0.05), bar, kit.OAK, rot=(0, a, 0))


def mill(b):
    # A post mill: its weatherboarded buck on a trestle of quarter-bars, four sails to the front, a
    # tail pole and ladder behind, sacks at its foot, the owner's pennon on its roof; 6 x 6 m.
    for turn in (45, -45):
        b.box((3.6, 0.3, 0.3), (0, 0, 0.15), kit.OAK, rot=(0, 0, turn))
    b.box((0.4, 0.4, 2.6), (0, 0, 1.3), kit.OAK)
    for k in range(4):
        t = math.radians(45 + 90 * k)
        beam(b, (1.15 * math.cos(t), 1.15 * math.sin(t), 0.3), (0.25 * math.cos(t), 0.25 * math.sin(t), 1.9), 0.16, kit.OAK)
    b.box((2.2, 2.6, 2.6), (0, 0, 3.7), kit.WOOD)  # the buck
    for x in (-1.08, 1.08):
        b.box((0.1, 2.62, 2.6), (x, 0, 3.7), kit.DARK)
    b.box((2.24, 2.64, 0.12), (0, 0, 2.45), kit.DARK)
    rect(b, 0, 3.3, 0.5, 0.6, -1.32, kit.DARK)  # a window in its breast
    r = roof(b, 2.2, 2.6, 5.0, along="y", pitch=0.75, eave=0.15, swatch=kit.WOOD, gable=kit.WOOD)
    _sails(b, (0, 4.4), 3.0, (20, 110, 200, 290), -1.55)
    beam(b, (0, 1.3, 2.6), (0, 2.7, 0.3), 0.16, kit.OAK)  # the tail pole
    b.box((0.7, 0.06, 2.4), (0.0, 1.9, 1.3), kit.WOOD, rot=(-38, 0, 0))  # the ladder
    for at in ((1.6, -1.7), (2.0, -2.0), (1.5, -2.2)):
        sack(b, at)
    with b.at((0, 0.6, 5.0 + r - 0.1), 0, (0.5, 0.5, 0.5)):
        kit.pennon(b, 3.0)


def mill_kingdom(b):
    # A tower mill: a tall tapering ashlar tower, a boarded cap with its ridge to the wind, four
    # larger sails, a sack store against its back, carts of sacks, the owner's banner; 6 x 6 m.
    with b.at((0, 0.6, 0)):
        b.cylinder(1.5, 7.0, (0, 0, 3.5), kit.ASHLAR, segments=10, top=1.05)
        b.cylinder(1.56, 0.5, (0, 0, 0.25), kit.GREY, segments=10)
        b.cylinder(1.34, 0.18, (0, 0, 3.6), kit.GREY, segments=10, caps=False)
        arch(b, 0, 0.3, 0.8, 1.2, -1.53, kit.OAK)
        for z in (2.4, 4.8):
            rect(b, 0, z, 0.36, 0.55, -1.5 + 0.45 * z / 7.0 - 0.03, kit.DARK)
        with b.at((0, -0.1, 7.0)):  # the cap
            b.box((2.0, 2.6, 0.5), (0, 0, 0.25), kit.WOOD)
            roof(b, 2.0, 2.6, 0.5, along="y", pitch=0.9, eave=0.1, swatch=kit.WOOD, gable=kit.WOOD)
        with b.at((0, 1.6, 0)):  # the sack store
            b.box((3.4, 1.4, 2.2), (0, 0.2, 1.1), kit.DAUB)
            with b.at((0, 0.2, 2.2)):
                kit.gable_roof(b, 3.6, 1.6, 0.8, 0.2, kit.SLATE, kit.DAUB)
    _sails(b, (0, 7.4), 3.2, (45, 135, 225, 315), -1.05)
    for at in ((-1.7, -1.4), (-2.1, -1.7), (-1.6, -2.0), (1.8, -1.9)):
        sack(b, at)
    with b.at((2.4, -1.0, 0)):
        kit.banner_pole(b)


def mining_camp(b):
    # A mine head: a windlass on two timber A-frames over a planked shaft, a thatched shed for the
    # tools, a spoil heap and a barrow of ore, the owner's pennon; 6 x 6 m.
    for x in (-1.0, 1.0):
        beam(b, (x, -1.3, 0.08), (x, -0.7, 2.1), 0.16, kit.OAK)
        beam(b, (x, -0.1, 0.08), (x, -0.7, 2.1), 0.16, kit.OAK)
    b.cylinder(0.14, 2.3, (0, -0.7, 1.9), kit.WOOD, rot=(0, 90, 0), segments=6)
    b.box((0.08, 0.5, 0.08), (1.2, -0.95, 1.9), kit.IRON)
    b.cylinder(0.03, 1.2, (0, -0.7, 1.3), kit.HAY, segments=4)
    b.cylinder(0.18, 0.3, (0, -0.7, 0.75), kit.WOOD, segments=6)
    for (sx, sy), (x, y) in (((1.8, 0.2), (0, -1.6)), ((1.8, 0.2), (0, 0.2)), ((0.2, 1.6), (-0.8, -0.7)), ((0.2, 1.6), (0.8, -0.7))):
        b.box((sx, sy, 0.25), (x, y, 0.125), kit.WOOD)  # the shaft's curb
    b.box((1.4, 1.6, 0.02), (0, -0.7, 0.01), kit.DARK)
    with b.at((1.0, 1.7, 0)):  # the shed
        for x in (-1.3, 1.3):
            for y in (-0.8, 0.8):
                b.box((0.2, 0.2, 2.2), (x, y, 1.1), kit.OAK)
        b.box((2.8, 0.2, 1.8), (0, 0.85, 0.9), kit.DAUB)
        hip_roof(b, 2.8, 1.8, 2.2, pitch=1.2, eave=0.3)
    for (x, y, r, h) in ((-1.9, 1.3, 1.1, 0.9), (-1.2, 2.0, 0.8, 0.6), (-2.3, 0.4, 0.7, 0.5)):  # spoil
        b.cylinder(r, h, (x, y, h / 2), "cut_stone", segments=7, top=r * 0.35)
    b.box((0.8, 1.2, 0.45), (1.9, -1.4, 0.45), kit.WOOD)  # a barrow of ore
    b.box((0.65, 0.95, 0.2), (1.9, -1.4, 0.75), kit.GOLD)
    b.cylinder(0.25, 0.1, (1.9, -2.1, 0.25), kit.DARK, rot=(0, 90, 0), segments=6)
    with b.at((-2.4, -2.0, 0)):
        kit.pennon(b, 4.5)


def mining_camp_kingdom(b):
    # The mine head gone to a headframe with a great wheel over the shaft, a flint ore house under
    # slate, carts of ore, the owner's banner; 6 x 6 m.
    for x in (-1.0, 1.0):
        for y in (-1.5, 0.1):
            b.box((0.2, 0.2, 3.6), (x, y, 1.8), kit.OAK)
        beam(b, (x, -1.5, 0.3), (x, 0.1, 3.2), 0.12, kit.OAK)
        b.box((0.2, 1.8, 0.2), (x, -0.7, 3.5), kit.OAK)
    b.cylinder(1.1, 0.16, (0, -0.7, 4.0), kit.WOOD, rot=(0, 90, 0), segments=10)  # the great wheel
    b.cylinder(0.12, 2.2, (0, -0.7, 4.0), kit.IRON, rot=(0, 90, 0), segments=6)
    b.cylinder(0.03, 3.0, (0, -1.75, 2.4), kit.HAY, segments=4)
    b.box((1.6, 1.8, 0.25), (0, -0.7, 0.125), kit.ASHLAR)
    b.box((1.2, 1.4, 0.02), (0, -0.7, 0.26), kit.DARK)
    with b.at((0.6, 2.0, 0)):  # the ore house
        walls(b, 4.0, 2.4, front=(kit.flint_wall, kit.flint_wall), piece=kit.flint_wall, side=plain(kit.FLINT), back=plain(kit.FLINT), corner=kit.ASHLAR)
        rect(b, -1.0, 0, 0.9, 1.8, -1.42, kit.DARK)
        b.box((1.1, 0.12, 0.16), (-1.0, -1.42, 1.85), kit.OAK)
        hip_roof(b, 4.0, 2.4, S, pitch=1.2, eave=0.25, swatch=kit.SLATE)
    for x in (1.6, 2.5):  # carts of ore
        b.box((0.8, 1.1, 0.5), (x, -1.6, 0.5), kit.WOOD)
        b.box((0.65, 0.9, 0.2), (x, -1.6, 0.8), kit.GOLD)
        b.cylinder(0.25, 0.9, (x, -1.6, 0.25), kit.DARK, rot=(0, 90, 0), segments=6)
    b.cylinder(1.0, 0.8, (-2.2, 0.2, 0.4), kit.FLINT, segments=8, top=0.3)
    with b.at((-2.3, -2.0, 0)):
        kit.banner_pole(b)



# --- the six tribal-age kinds in the Industrial Age -------------------------------------------------
# The Georgian and Victorian town (design document, section 3: the nation's architecture turns
# 18th–19th century): red brick with ashlar quoins and cornices, white sash windows in rows, slate
# hipped roofs, chimney stacks and their pots; the town hall's portico and its clock in a cupola,
# the terrace house's bay window and painted door, the barracks' crenellated gate tower; the camps
# turn to steam, and at the pit the Cornish engine house.

BRICK = "brick"
WHITE = "whitewash"


def brick_block(b, w, d, h, at=(0.0, 0.0, 0.0), floors=2, trim=kit.ASHLAR):
    """A red brick block with ashlar quoins at its corners, a plinth, a string course between its
    floors and a cornice under the roof."""
    x, y, z = at
    b.box((w, d, h), (x, y, z + h / 2), BRICK)
    b.box((w + 0.06, d + 0.06, 0.4), (x, y, z + 0.2), trim)
    for k in range(1, floors):
        b.box((w + 0.05, d + 0.05, 0.14), (x, y, z + h * k / floors), trim)
    b.box((w + 0.2, d + 0.2, 0.24), (x, y, z + h - 0.12), trim)
    for sx in (-1, 1):
        for sy in (-1, 1):
            b.box((0.42, 0.42, h - 0.5), (x + sx * (w / 2 - 0.16), y + sy * (d / 2 - 0.16), z + 0.4 + (h - 0.5) / 2), trim)


def sashes(b, xs, y, zs, w=0.8, h=1.3):
    """Sash windows laid flat on a wall's face at `y`, centred on each `x` and `z`: a white frame,
    the dark glass, the meeting rail across."""
    for x in xs:
        for z in zs:
            rect(b, x, z - h / 2 - 0.08, w + 0.16, h + 0.16, y, WHITE)
            rect(b, x, z - h / 2, w, h, y - 0.01, kit.DARK)
            rect(b, x, z - 0.03, w, 0.06, y - 0.02, WHITE)


def stack(b, x, y, z, w=0.8, h=1.6, pots=2):
    """A brick chimney stack under its ashlar cap, its pots on top; `z` is its foot."""
    b.box((w, 0.5, h), (x, y, z + h / 2), BRICK)
    b.box((w + 0.1, 0.6, 0.12), (x, y, z + h), kit.ASHLAR)
    for k in range(pots):
        b.cylinder(0.1, 0.4, (x - w / 2 + w * (k + 0.5) / pots, y, z + h + 0.26), TILE, segments=5)


def town_center_industrial(b):
    # The town hall: a two-storey red brick block, white sashes in rows, a portico of four ashlar
    # columns under a pediment before its door, a slate hipped roof, the clock in a cupola on its
    # ridge; the square railed in iron with gas lamps at its gate, an elm at its corner; 10 x 10 m.
    brick_block(b, 8.4, 4.2, 5.8, (0, 2.5, 0))
    y = 2.5 - 2.1 - 0.01
    sashes(b, (-3.4, -2.35, 2.35, 3.4), y, (1.7, 4.4))
    sashes(b, (-0.8, 0.8), y, (4.4,), w=0.7)
    rect(b, 0, 0.4, 1.3, 2.4, y, kit.DARK)  # the door
    b.box((4.4, 1.6, 0.3), (0, -0.5, 0.15), kit.ASHLAR)  # the portico's floor and steps
    b.box((4.0, 0.5, 0.15), (0, -1.45, 0.08), kit.ASHLAR)
    for x in (-1.65, -0.55, 0.55, 1.65):
        b.cylinder(0.2, 4.7, (x, -0.9, 0.3 + 2.35), kit.ASHLAR, segments=8)
    b.box((4.0, 1.5, 0.55), (0, -0.4, 5.3), kit.ASHLAR)  # the entablature
    ind.pediment(b, 4.2, 1.2, (0, -0.4, 5.57), kit.ASHLAR, depth=1.5)
    with b.at((0, 2.5, 0)):
        hip_roof(b, 8.4, 4.2, 5.8, pitch=0.6, eave=0.3, swatch=kit.SLATE)
        b.box((1.6, 1.6, 2.2), (0, 0, 5.8 + 1.1), kit.ASHLAR)  # the cupola's base, up through the roof
        b.box((1.5, 1.5, 1.3), (0, 0, 8.0 + 0.65), WHITE)
        ind.clock(b, (0, -0.76, 8.65), 0.5, face=WHITE, rim=kit.GOLD)
        ind.clock(b, (0.76, 0, 8.65), 0.5, face=WHITE, rim=kit.GOLD, turn=90)
        b.box((1.7, 1.7, 0.16), (0, 0, 9.38), kit.ASHLAR)
        b.cylinder(0.6, 1.0, (0, 0, 9.96), WHITE, segments=8)  # the lantern
        b.dome(0.68, (0, 0, 10.46), kit.IRON, segments=8, rings=2, rise=0.7)
        b.cylinder(0.04, 0.8, (0, 0, 11.5), kit.GOLD, segments=4)  # the weathervane
        b.box((0.5, 0.04, 0.2), (0.15, 0, 11.75), kit.GOLD)
        stack(b, -3.0, 0.6, 6.3, h=1.4)
        stack(b, 3.0, 0.6, 6.3, h=1.4)
    ind.railing(b, -4.8, -1.2, -4.8)
    ind.railing(b, 1.2, 4.8, -4.8)
    for x in (-1.2, 1.2):
        b.box((0.5, 0.5, 1.7), (x, -4.8, 0.85), kit.ASHLAR)
        ind.gas_lamp(b, (x * 1.6, -4.3))
    with b.at((-3.9, -3.2, 0), 0, (0.7, 0.7, 0.7)):
        kit.elm_tree(b)
    with b.at((3.6, -2.8, 0), 0, (0.8, 0.8, 0.8)):
        kit.banner_pole(b)


def house_industrial(b):
    # A Victorian terrace house: two storeys of red brick, a bay window on the ground floor, the
    # front door painted in the owner's colour under its fanlight, a slate hipped roof between two
    # stacks, area railings before it; 4 x 4 m.
    brick_block(b, 3.4, 2.8, 5.4, (0, 0.55, 0))
    y = 0.55 - 1.4 - 0.01
    sashes(b, (-0.75, 0.85), y, (4.0,), w=0.7, h=1.2)
    b.box((1.5, 0.6, 2.4), (-0.75, y - 0.3, 1.2), BRICK)  # the bay window
    sashes(b, (-0.75,), y - 0.61, (1.6,), w=1.0, h=1.3)
    b.box((1.7, 0.8, 0.12), (-0.75, y - 0.32, 2.46), kit.SLATE)
    rect(b, 0.85, 0.4, 0.85, 1.9, y, PLAYER)  # the door
    rect(b, 0.85, 2.36, 0.85, 0.4, y, WHITE)  # its fanlight
    b.box((1.1, 0.5, 0.2), (0.85, y - 0.25, 0.1), kit.ASHLAR)  # the step
    with b.at((0, 0.55, 0)):
        hip_roof(b, 3.4, 2.8, 5.4, pitch=0.8, eave=0.25, swatch=kit.SLATE)
        for x in (-1.25, 1.25):
            stack(b, x, 0.2, 5.6, w=0.7, h=1.3)
    ind.railing(b, -1.7, 0.3, -1.75, height=0.9, spacing=0.5)


def barracks_industrial(b):
    # Victorian barracks: a long two-storey red brick block in rows of sashes, its crenellated gate
    # tower in the middle flying the owner's banner, a slate roof; the parade ground railed in iron,
    # a sentry box and a field gun by the gate; 8 x 8 m.
    brick_block(b, 7.4, 3.0, 5.4, (0, 2.4, 0))
    y = 2.4 - 1.5 - 0.01
    sashes(b, (-3.0, -2.1, 2.1, 3.0), y, (1.6, 4.1), w=0.6, h=1.1)
    with b.at((0, 2.4, 0)):
        hip_roof(b, 7.4, 3.0, 5.4, pitch=0.6, eave=0.25, swatch=kit.SLATE)
    brick_block(b, 2.2, 3.4, 8.0, (0, 2.2, 0), floors=3)  # the gate tower
    arch(b, 0, 0.4, 1.3, 1.5, 2.2 - 1.7 - 0.01, kit.DARK)
    sashes(b, (0,), 2.2 - 1.7 - 0.01, (4.0, 6.4), w=0.6, h=1.1)
    for side in range(4):
        w = 2.2 if side % 2 == 0 else 3.4
        d = 3.4 if side % 2 == 0 else 2.2
        with b.at((0, 2.2, 8.0), 90 * side):
            for x in (-w / 2 + 0.3, 0.0, w / 2 - 0.3):
                b.box((0.5, 0.4, 0.6), (x, -d / 2 + 0.2, 0.3), kit.ASHLAR)
    with b.at((0, 2.2, 8.0), 0, (0.6, 0.6, 0.6)):
        kit.banner_pole(b)
    ind.railing(b, -3.8, -1.0, -3.8)
    ind.railing(b, 1.0, 3.8, -3.8)
    for x in (-1.0, 1.0):
        b.box((0.5, 0.5, 1.8), (x, -3.8, 0.9), kit.ASHLAR)
    b.box((0.8, 0.8, 2.0), (-1.7, -3.1, 1.0), PLAYER)  # the sentry box
    with b.at((-1.7, -3.1, 2.0)):
        hip_roof(b, 0.8, 0.8, 0.0, pitch=1.2, eave=0.12, swatch=kit.SLATE)
    ind.field_gun(b, (1.9, -1.6), carriage=kit.OAK)


def lumber_camp_industrial(b):
    # The steam sawmill: a brick engine house and its stack, the saw at its bench under an open
    # slate shed on oak posts, logs in, planks out, the owner's banner; 6 x 6 m.
    brick_block(b, 2.0, 2.4, 3.4, (-1.9, 1.5, 0), floors=1)
    sashes(b, (-1.9,), 1.5 - 1.2 - 0.01, (1.9,), w=0.7, h=1.2)
    with b.at((-1.9, 1.5, 0)):
        hip_roof(b, 2.0, 2.4, 3.4, pitch=0.8, eave=0.2, swatch=kit.SLATE)
    ind.smokestack(b, (-2.3, 2.5, 0), 7.5, radius=0.3, swatch=BRICK)
    with b.at((1.1, 0.8, 0)):
        for x in (-1.6, 1.6):
            for y in (-1.1, 1.1):
                b.box((0.2, 0.2, 2.5), (x, y, 1.25), kit.OAK)
        hip_roof(b, 3.2, 2.2, 2.5, pitch=0.7, eave=0.3, swatch=kit.SLATE)
        b.box((2.0, 0.8, 0.8), (0, -0.7, 0.4), kit.DARK)  # the saw bench
        ind.wheel(b, (0, -0.7, 1.1), 0.45, "steel", spokes=2, segments=8, thickness=0.06)
        b.cylinder(0.08, 2.2, (-1.4, 0.4, 1.5), kit.DARK, rot=(0, 90, 0), segments=5)  # the drive shaft from the engine
    log_stack(b, 1.6, -2.2, length=2.2, rows=(3, 2), along="x")
    for z in (0.1, 0.3, 0.5):
        b.box((2.0, 0.9, 0.16), (-1.2, -2.2, z), kit.WOOD)  # sawn planks
    with b.at((-0.3, -2.4, 0), 0, (0.7, 0.7, 0.7)):
        kit.banner_pole(b)


def mill_industrial(b):
    # The steam mill: three storeys of red brick, sashes in rows, its loading doors one over the
    # other under the hoist, a slate hipped roof; the engine house and its tall stack at the side,
    # sacks at the door, the owner's banner; 6 x 6 m.
    brick_block(b, 4.0, 3.0, 7.2, (-0.7, 1.3, 0), floors=3)
    y = 1.3 - 1.5 - 0.01
    sashes(b, (-2.1, -1.3, 0.7), y, (1.4, 3.8, 6.2), w=0.55, h=1.0)
    for z in (0.4, 2.8, 5.2):
        rect(b, -0.3, z, 0.8, 1.6, y, kit.DARK)  # the loading doors
    b.box((0.14, 1.0, 0.14), (-0.3, y - 0.5, 7.0), kit.OAK)  # the hoist beam
    with b.at((-0.7, 1.3, 0)):
        hip_roof(b, 4.0, 3.0, 7.2, pitch=0.6, eave=0.25, swatch=kit.SLATE)
    brick_block(b, 1.4, 2.0, 2.6, (2.2, 1.0, 0), floors=1)  # the engine house
    with b.at((2.2, 1.0, 0)):
        hip_roof(b, 1.4, 2.0, 2.6, pitch=0.8, eave=0.15, swatch=kit.SLATE)
    ind.smokestack(b, (2.2, 2.5, 0), 9.5, radius=0.34, swatch=BRICK)
    for at in ((-1.0, -1.0), (-0.4, -1.4), (0.3, -1.1), (-0.7, -1.9)):
        sack(b, at)
    with b.at((1.9, -1.9, 0), 0, (0.7, 0.7, 0.7)):
        kit.banner_pole(b)


def mining_camp_industrial(b):
    # The pit: the Cornish engine house — a tall narrow house of grey stone under slate, its arched
    # door and window, its stack built into the back corner, stone below and brick above — an iron
    # headframe over the shaft leaning on it, a track out with an ore cart, the spoil heap; 6 x 6 m.
    b.box((2.2, 2.6, 6.2), (1.6, 1.5, 3.1), kit.GREY)
    b.box((2.3, 2.7, 0.3), (1.6, 1.5, 0.15), kit.FLINT)
    y = 1.5 - 1.3 - 0.01
    arch(b, 1.6, 0.0, 1.1, 2.2, y, kit.DARK)
    arch(b, 1.6, 3.6, 0.8, 1.2, y, kit.DARK)
    with b.at((1.6, 1.5, 0)):
        roof(b, 2.2, 2.6, 6.2, along="y", pitch=0.9, eave=0.2, swatch=kit.SLATE, gable=kit.GREY)
    b.box((0.8, 0.8, 4.0), (2.4, 2.5, 2.0), kit.GREY)  # the stack: stone below,
    ind.smokestack(b, (2.4, 2.5, 4.0), 5.5, radius=0.28, swatch=BRICK)  # brick above
    b.box((1.8, 1.6, 0.3), (-1.4, 0.4, 0.15), kit.ASHLAR)  # the shaft's collar
    b.box((1.2, 1.0, 0.06), (-1.4, 0.4, 0.31), kit.DARK)
    ind.headframe(b, (-1.4, 0.4), height=5.4, run=1.8)
    ind.rails(b, -1.4, -2.8, -0.4)
    ind.ore_cart(b, (-1.4, -1.6), load=kit.FLINT)
    b.cylinder(1.0, 0.9, (1.4, -1.8, 0.45), kit.FLINT, segments=7, top=0.25)  # the spoil heap
    with b.at((0.2, -2.6, 0), 0, (0.7, 0.7, 0.7)):
        kit.banner_pole(b)

# --- the kingdom-age kinds: one model each --------------------------------------------------------

def archery_range(b):
    # The butts: three turfed mounds with targets ringed in the owner's colour, a hedge behind
    # them, a thatched shelter with a rack of longbows by the shooting line, pennons at its ends;
    # 8 x 8 m.
    for x in (-2.4, 0.0, 2.4):
        with b.at((x, 1.9, 0)):
            b.prism([(-0.95, 0), (0.95, 0), (0.6, 1.6), (-0.6, 1.6)], 1.1, (0, 0, 0), kit.TURF)
            b.cylinder(0.55, 0.08, (0, -0.58, 0.9), FELT, rot=(90, 0, 0), segments=10)
            b.cylinder(0.38, 0.08, (0, -0.62, 0.9), PLAYER, rot=(90, 0, 0), segments=10)
            b.cylinder(0.16, 0.08, (0, -0.66, 0.9), kit.GOLD, rot=(90, 0, 0), segments=8)
    with b.at((0, 3.4, 0)):
        hedge_run(b, 8.0)
    for x in (-3.6, 3.6):
        with b.at((x, 1.4, 0), 90):
            hedge_run(b, 3.2)
    with b.at((-2.7, -2.4, 0)):  # the shelter
        for x in (-1.0, 1.0):
            for y in (-0.7, 0.7):
                b.box((0.18, 0.18, 2.3), (x, y, 1.15), kit.OAK)
        b.box((2.2, 0.15, 1.4), (0, 0.75, 0.9), kit.DAUB)
        hip_roof(b, 2.2, 1.6, 2.3, pitch=1.2, eave=0.3)
        for x in (-0.6, -0.2, 0.2, 0.6):  # longbows on the rack
            b.box((0.05, 0.05, 1.8), (x, 0.55, 1.1), kit.WOOD, rot=(0, 6, 0))
    for x in (-0.6, 1.0, 2.6):  # the shooting line's marks
        b.box((0.12, 0.12, 0.6), (x, -2.4, 0.3), kit.OAK)
    for x in (1.0,):
        b.box((3.6, 0.06, 0.04), (1.0, -2.4, 0.5), kit.HAY)
    for x in (-0.4, 2.4):
        with b.at((x, -3.4, 0)):
            kit.pennon(b, 4.0)


def _stall_door(b):
    """A stable door: a plank door in its frame, its upper leaf open."""
    kit.timber_door(b)
    b.box((0.9, 0.06, 0.8), (0, -kit.FACE - 0.07, 1.5), kit.DARK)


def stable(b):
    # A stable range under a long thatch, its stall doors with the upper leaves open, a loft wing
    # with its gable and hay door to the yard, a paddock rail, a trough and a haystack; 8 x 8 m.
    with b.at((1.0, 2.3, 0)):
        walls(b, 5.6, 3.2, front=(_stall_door, _stall_door, _stall_door))
        hip_roof(b, 5.6, 3.2, S, pitch=1.1, eave=0.3)
    with b.at((-2.5, -0.2, 0)):  # the loft wing, two storeys under its gable
        walls(b, 2.4, 4.0, front=(_stall_door,), h=3.4, back=False)
        with b.at((0, 0.6, 0)):
            r = roof(b, 2.4, 5.2, 3.4, along="y", pitch=1.3, eave=0.3)
            gable_timbers(b, 2.4, 5.2, 3.4, r)
        rect(b, 0, 3.6, 0.7, 0.8, -2.06, kit.DARK)  # the hay door
        b.box((0.6, 0.3, 0.3), (0, -2.15, 3.7), kit.HAY)
    rail_fence(b, 0.4, 3.8, -3.8)
    with b.at((3.8, -1.8, 0), 90):
        rail_fence(b, -2.0, 2.0, 0)
    b.box((0.9, 0.06, 0.7), (2.0, -3.8, 0.8), PLAYER)  # a horse blanket over the rail
    b.box((1.8, 0.5, 0.5), (1.2, -0.5, 0.25), kit.FLINT)  # the trough
    b.box((1.6, 0.36, 0.05), (1.2, -0.5, 0.48), kit.SLATE)
    with b.at((2.7, -2.0, 0), 0, (0.75, 0.75, 0.75)):
        kit.haystack(b)
    with b.at((-0.6, -3.2, 0)):
        kit.pennon(b, 4.5)


def blacksmith(b):
    # A flint smithy under slate with a tall stack, a thatched lean-to over its forge and anvil,
    # a quenching tub, the owner's sign on a bracket; 6 x 6 m.
    with b.at((0, 1.0, 0)):
        walls(b, 4.4, 3.0, front=(plain(kit.FLINT), plain(kit.FLINT)), piece=kit.flint_wall, side=kit.flint_wall,
              back=plain(kit.FLINT), corner=kit.ASHLAR)
        roof(b, 4.4, 3.0, S, along="y", pitch=0.9, eave=0.2, swatch=kit.SLATE, gable=kit.FLINT)
        rect(b, 0, S + 0.5, 0.5, 0.6, -1.53, kit.DARK)
        b.box((1.0, 1.0, 6.4), (1.5, 0.9, 3.2), kit.FLINT)  # the stack
        b.box((1.12, 1.12, 0.2), (1.5, 0.9, 6.5), kit.ASHLAR)
        b.cylinder(0.15, 0.5, (1.5, 0.9, 6.8), kit.DARK, segments=6)
        rect(b, 0.9, 0, 1.0, 1.9, -1.52, kit.DARK)
    with b.at((-0.5, -1.5, 0)):  # the forge's open shed
        for x in (-1.3, 1.3):
            b.box((0.2, 0.2, 2.3), (x, -0.9, 1.15), kit.OAK)
        hip_roof(b, 2.8, 2.0, 2.3, pitch=1.2, eave=0.3, swatch=kit.THATCH)
    b.box((1.0, 0.8, 0.8), (-1.3, -1.1, 0.4), kit.FLINT)  # the hearth, its fire
    b.box((0.7, 0.5, 0.1), (-1.3, -1.1, 0.85), kit.GOLD)
    b.box((0.4, 0.4, 0.55), (0.0, -2.0, 0.275), kit.DARK)  # the anvil on its block
    b.box((0.7, 0.28, 0.22), (0.0, -2.0, 0.66), kit.IRON)
    b.cylinder(0.3, 0.6, (1.5, -2.0, 0.3), kit.WOOD, segments=8)
    b.box((0.06, 0.9, 0.06), (-2.15, -0.85, 2.3), kit.IRON)  # the sign's bracket
    b.box((0.05, 0.6, 0.5), (-2.15, -1.0, 1.95), PLAYER)
    with b.at((2.6, -2.4, 0), 0, (0.85, 0.85, 0.85)):
        kit.pennon(b, 4.5)


def _stall(b):
    """A market stall: a counter with wares under an awning in the owner's colour."""
    b.box((1.6, 0.8, 0.8), (0, 0, 0.4), kit.WOOD)
    for x in (-0.75, 0.75):
        b.box((0.1, 0.1, 2.0), (x, -0.4, 1.0), kit.OAK)
        b.box((0.1, 0.1, 2.3), (x, 0.4, 1.15), kit.OAK)
    b.box((1.8, 1.2, 0.06), (0, 0, 2.15), PLAYER, rot=(-14, 0, 0))
    b.box((0.5, 0.4, 0.25), (-0.4, 0, 0.92), kit.LEAF)
    b.box((0.5, 0.4, 0.25), (0.35, 0, 0.92), kit.HAY)


def market(b):
    # A market house: its half-timbered hall a jettied storey up on open oak posts, a tile roof with
    # a gable over the middle bearing the town's arms, wares beneath, the market cross before it and
    # two stalls under awnings in the owner's colour; 8 x 8 m.
    with b.at((0, 1.6, 0)):
        for x in (-3.0, -1.0, 1.0, 3.0):
            for y in (-1.1, 1.3):
                b.box((0.3, 0.3, S), (x, y, S / 2), kit.OAK)
        b.box((6.4, 2.8, 0.25), (0, 0.1, S - 0.12), kit.OAK)
        upper(b, 6.4, 2.6, S, front=(kit.timber_window, kit.timber_window, kit.timber_window))
        with b.at((0, -JETTY / 2, 0)):
            roof(b, 6.4, 2.6 + JETTY, S + UPPER, pitch=1.1, eave=0.3, swatch=TILE)
        with b.at((0, -0.9, 0)):  # the gable over the middle
            r = roof(b, 1.8, 2.4, S + UPPER, along="y", pitch=1.2, eave=0.2, swatch=TILE)
            gable_timbers(b, 1.8, 2.4, S + UPPER, r)
            with b.at((0, -1.26, S + UPPER + 0.75), 0, (0.9, 1, 0.9)):
                kit.shield(b)
        for x in (-2.0, 2.0):
            sack(b, (x, 0.2))
        b.cylinder(0.3, 0.8, (0.0, 0.4, 0.4), kit.WOOD, segments=8)
        b.box((0.7, 0.6, 0.6), (-0.8, 0.6, 0.3), kit.WOOD)
    with b.at((0, -2.6, 0), 0, (0.8, 0.8, 0.8)):
        kit.market_cross(b)
    for x in (-2.6, 2.6):
        with b.at((x, -2.9, 0)):
            _stall(b)


# --- the Empire and Sovereignty ages' (design document, sections 4 and 6) ---------------------------

def castle(b):
    # A Norman castle: four drum towers under slate cones joined by a crenellated curtain wall, a
    # gate tower with its portcullis and the owner's arms in the front, inside a great square keep
    # with corner turrets flying the owner's banner; 14 x 14 m.
    for x in (-4.9, 4.9):
        for y in (-4.9, 4.9):
            with b.at((x, y, 0)):
                drum(b, 1.9, 8.0)
    def curtain(length):
        b.box((length, 1.6, 6.0), (0, 0, 3.0), kit.ASHLAR)
        b.box((length + 0.04, 1.8, 0.5), (0, 0, 0.25), kit.GREY)
        n = round(length / 1.1)
        for k in range(n):
            b.box((0.55, 0.4, 0.6), (-length / 2 + length * (k + 0.5) / n, -0.6, 6.3), kit.ASHLAR)
    for x, turn in ((-4.9, -90), (4.9, 90)):
        with b.at((x, 0, 0), turn):
            curtain(6.4)
    with b.at((0, 4.9, 0), 180):
        curtain(6.4)
    for x in (-2.7, 2.7):
        with b.at((x, -4.9, 0)):
            curtain(1.6)
    with b.at((0, -4.9, 0)):  # the gate tower
        b.box((3.8, 2.6, 8.0), (0, 0, 4.0), kit.ASHLAR)
        b.box((3.9, 2.7, 0.5), (0, 0, 0.25), kit.GREY)
        b.box((3.86, 2.66, 0.2), (0, 0, 6.0), kit.GREY)
        arch(b, 0, 0, 2.0, 1.8, -1.32, kit.DARK, segments=3)
        for z in (0.9, 1.6, 2.3):
            b.box((1.9, 0.06, 0.08), (0, -1.36, z), kit.IRON)
        for x in (-0.6, 0.0, 0.6):
            b.box((0.08, 0.06, 2.6), (x, -1.36, 1.3), kit.IRON)
        for x in (-1.5, -0.5, 0.5, 1.5):
            b.box((0.55, 0.45, 0.65), (x, -1.08, 8.32), kit.ASHLAR)
        with b.at((0, -1.36, 4.6), 0, (1.5, 1.0, 1.5)):
            kit.shield(b)
    with b.at((0, 1.4, 0)):  # the keep
        b.box((5.0, 5.0, 11.0), (0, 0, 5.5), kit.ASHLAR)
        b.box((5.1, 5.1, 0.6), (0, 0, 0.3), kit.GREY)
        for z in (5.0, 8.6):
            b.box((5.06, 5.06, 0.18), (0, 0, z), kit.GREY)
        for x in (-2.2, 2.2):
            for y in (-2.2, 2.2):
                b.box((1.0, 1.0, 12.4), (x, y, 6.2), kit.ASHLAR)
        for side in range(4):
            with b.at((0, 0, 0), 90 * side):
                for x in (-0.8, 0.8):
                    b.box((0.55, 0.45, 0.6), (x, -2.3, 11.3), kit.ASHLAR)
        for x in (-0.9, 0.9):
            arch(b, x, 9.4, 0.5, 0.8, -2.52, kit.DARK)
        rect(b, 0, 5.6, 1.4, 2.8, -2.53, PLAYER)  # the banner hung down the keep
        with b.at((0, 0, 11.0), 0, (0.9, 0.9, 0.9)):
            kit.banner_pole(b)


def foundry(b):
    # A gun foundry: a flint casting house under slate with two tall brick furnace stacks, a water
    # wheel turning its bellows against its front, a new-cast gun on a carriage in the owner's
    # colour before its doors and shot piled by them; 8 x 8 m.
    with b.at((-0.4, 1.6, 0)):
        walls(b, 7.0, 3.6, front=(kit.flint_wall, plain(kit.FLINT), kit.flint_wall, plain(kit.FLINT)), piece=kit.flint_wall,
              side=plain(kit.FLINT), back=plain(kit.FLINT), corner=kit.ASHLAR, h=3.2)
        rect(b, -1.75, 0, 1.6, 2.4, -1.82, kit.WOOD)  # the great doors
        b.box((0.06, 0.06, 2.4), (-1.75, -1.86, 1.2), kit.OAK)
        b.box((1.9, 0.14, 0.2), (-1.75, -1.84, 2.5), kit.OAK)
        hip_roof(b, 7.0, 3.6, 3.2, pitch=1.1, eave=0.25, swatch=kit.SLATE)
        for x in (-2.5, 1.0):
            b.box((1.1, 1.1, 8.6), (x, 1.0, 4.3), "brick")
            b.box((1.24, 1.24, 0.3), (x, 1.0, 8.6), kit.ASHLAR)
    with b.at((2.0, -0.45, 0)):  # the water wheel against the front, its race below it
        b.cylinder(1.5, 0.3, (0, 0, 1.6), kit.WOOD, rot=(90, 0, 0), segments=10)
        for k in range(4):
            b.box((0.18, 0.36, 3.1), (0, -0.04, 1.6), kit.OAK, rot=(0, 45 * k, 0))
        b.cylinder(0.22, 0.6, (0, 0.2, 1.6), kit.IRON, rot=(90, 0, 0), segments=6)
        b.box((3.8, 0.9, 0.25), (0.2, 0, 0.125), kit.ASHLAR)
        b.box((3.8, 0.6, 0.06), (0.2, 0, 0.27), kit.SLATE)
        b.box((0.5, 0.5, 0.3), (1.6, 0, 3.3), kit.WOOD)  # the launder
        b.box((0.2, 0.2, 3.2), (1.75, 0.0, 1.6), kit.OAK)
    with b.at((-1.6, -2.8, 0)):  # the gun, its muzzle toward the camera
        for x in (-0.5, 0.5):
            b.cylinder(0.42, 0.12, (x, 0.3, 0.42), kit.OAK, rot=(0, 90, 0), segments=8)
        b.box((0.6, 1.7, 0.35), (0, 0.6, 0.5), PLAYER, rot=(-10, 0, 0))
        b.cylinder(0.2, 2.2, (0, -0.2, 0.85), kit.IRON, rot=(90, 0, 0), segments=8, top=0.15)
    for (x, y, z) in ((0.1, -2.6, 0.17), (0.45, -2.6, 0.17), (0.28, -2.9, 0.17), (0.28, -2.72, 0.45)):
        b.cylinder(0.17, 0.3, (x, y, z), kit.IRON, segments=6)
    with b.at((-3.5, -2.6, 0)):
        kit.banner_pole(b)


def temple(b):
    # A parish church: a west tower under a tall broach spire, a nave of ashlar with lancets and
    # buttresses under slate, a lower chancel, a gabled porch to the churchyard, a banner in the
    # owner's colour hung from the belfry, a yew and gravestones; 8 x 8 m.
    with b.at((0.7, 0.4, 0)):  # the nave
        walls(b, 3.8, 3.8, front=(plain(kit.ASHLAR, kit.STONE_WALL, AS), kit.lancet), piece=kit.ashlar_wall, side=False,
              back=plain(kit.ASHLAR, kit.STONE_WALL, AS), t=kit.STONE_WALL, ph=AS, h=3.8, corner=kit.GREY)
        roof(b, 3.8, 3.8, 3.8, pitch=1.0, eave=0.25, swatch=kit.SLATE, gable=kit.ASHLAR)
        for x in (0.0, 1.9):
            with b.at((x, -1.9, 0)):
                kit.buttress(b, 3.4)
        with b.at((-0.95, -2.5, 0)):  # the porch
            walls(b, 1.6, 1.3, front=(kit.pointed_door,), piece=kit.ashlar_wall, back=False, t=0.4, ph=AS, h=2.4, corner=kit.GREY)
            roof(b, 1.6, 1.6, 2.4, along="y", pitch=1.1, eave=0.15, swatch=kit.SLATE, gable=kit.ASHLAR)
    with b.at((3.2, 0.4, 0)):  # the chancel
        b.box((1.4, 3.0, 3.0), (0, 0, 1.5), kit.ASHLAR)
        b.box((1.44, 3.1, 0.4), (0, 0, 0.2), kit.GREY)
        arch(b, 0, 1.0, 0.5, 1.0, -1.52, kit.GLASS)
        roof(b, 1.4, 3.0, 3.0, pitch=1.0, eave=0.15, swatch=kit.SLATE, gable=kit.ASHLAR)
    with b.at((-2.6, 0.4, 0)):  # the tower
        b.box((2.8, 2.8, 8.0), (0, 0, 4.0), kit.ASHLAR)
        b.box((2.9, 2.9, 0.5), (0, 0, 0.25), kit.GREY)
        for z in (3.4, 6.0):
            b.box((2.86, 2.86, 0.16), (0, 0, z), kit.GREY)
        arch(b, 0, 1.4, 0.6, 1.2, -1.42, kit.GLASS)
        for x in (-0.5, 0.5):
            arch(b, x, 6.4, 0.4, 0.8, -1.42, kit.DARK)
        rect(b, 0, 3.7, 0.9, 2.0, -1.43, PLAYER)  # the banner hung from the belfry
        for x in (-1.25, 1.25):
            for y in (-1.25, 1.25):
                b.cylinder(0.3, 1.2, (x, y, 8.6), kit.ASHLAR, segments=4, top=0.02, rot=(0, 0, 45))
        b.cylinder(1.35, 6.8, (0, 0, 11.4), kit.SLATE, segments=8, top=0.05, rot=(0, 0, 22.5))  # the spire
        b.prism([(-0.3, 0), (0.3, 0), (0, 0.55)], 0.3, (0, -1.0, 9.0), kit.SLATE)  # a lucarne
        b.box((0.06, 0.06, 0.9), (0, 0, 15.2), kit.GOLD)
        b.box((0.4, 0.06, 0.06), (0, 0, 15.4), kit.GOLD)
    # The churchyard: a yew, three headstones, a lych gate.
    b.cylinder(0.2, 1.0, (3.0, -2.8, 0.5), kit.DARK, segments=5)
    b.cylinder(1.0, 2.6, (3.0, -2.8, 2.2), kit.LEAF_DARK, segments=7, top=0.15)
    for x in (-3.4, -2.6, -1.8):
        b.box((0.45, 0.14, 0.6), (x, -2.9, 0.3), kit.GREY)
    with b.at((1.0, -3.4, 0)):
        for x in (-0.6, 0.6):
            b.box((0.16, 0.16, 1.9), (x, 0, 0.95), kit.OAK)
        roof(b, 1.6, 1.0, 1.9, pitch=1.2, eave=0.15, swatch=kit.THATCH, gable=kit.OAK)


def wonder(b):
    # A great Gothic cathedral: its west front with three receding portals, the rose window and two
    # pinnacled turrets hung with the owner's banners; a nave under slate over lower aisles held by
    # flying buttresses, transepts, and over the crossing a square tower and a tall slate spire —
    # the silhouette a player knows from across the map; 16 x 16 m.
    b.box((9.6, 15.0, 0.3), (0, 0.2, 0.15), kit.GREY)  # the close's stylobate
    # The west front.
    with b.at((0, -7.1, 0)):
        b.prism([(-3.6, 0), (3.6, 0), (3.6, 9.0), (0, 12.8), (-3.6, 9.0)], 1.0, (0, 0, 0), kit.ASHLAR)
        for k, (wd, sw) in enumerate(((2.8, kit.GREY), (2.3, kit.ASHLAR), (1.8, kit.GREY))):
            arch(b, 0, 0, wd, 3.0 - 0.2 * k, -0.52 - 0.02 * k, sw, segments=3)
        arch(b, 0, 0, 1.4, 2.2, -0.58, kit.OAK, segments=3)
        for x in (-2.4, 2.4):  # the side portals
            arch(b, x, 0, 1.0, 2.0, -0.52, kit.GREY)
            arch(b, x, 0, 0.7, 1.7, -0.54, kit.OAK)
        n = 12
        ring = [(1.7 * math.cos(2 * math.pi * k / n), 7.6 + 1.7 * math.sin(2 * math.pi * k / n)) for k in range(n)]
        flat(b, ring, -0.52, kit.GREY)
        flat(b, [(x * 0.8, 7.6 + (z - 7.6) * 0.8) for x, z in ring], -0.54, kit.GLASS)
        b.box((2.7, 0.06, 0.1), (0, -0.56, 7.6), kit.GREY)
        b.box((0.1, 0.06, 2.7), (0, -0.56, 7.6), kit.GREY)
        for x in (-4.3, 4.3):  # the west turrets
            b.box((1.6, 1.6, 14.0), (x, 0.1, 7.0), kit.ASHLAR)
            b.box((1.7, 1.7, 0.2), (x, 0.1, 9.0), kit.GREY)
            b.cylinder(0.95, 3.2, (x, 0.1, 15.6), kit.SLATE, segments=8, top=0.02, rot=(0, 0, 22.5))
            arch(b, x, 10.5, 0.5, 1.5, -0.72, kit.DARK)
            rect(b, x, 3.6, 1.0, 4.6, -0.73, PLAYER)  # the banners hung down them
    # The nave over its aisles.
    b.box((7.0, 8.2, 9.0), (0, -2.6, 4.5), kit.ASHLAR)
    with b.at((0, -2.6, 0)):
        roof(b, 7.0, 8.2, 9.0, along="y", pitch=1.0, eave=0.25, swatch=kit.SLATE, gable=kit.ASHLAR)
    for side in (-1, 1):
        x = side * 4.6
        b.box((2.2, 8.2, 5.0), (x, -2.6, 2.5), kit.ASHLAR)
        b.box((2.6, 8.4, 0.16), (side * 4.7, -2.6, 5.9), kit.SLATE, rot=(0, -side * 40, 0))  # the aisle roof
        for y in (-5.4, -2.6, 0.2):
            with b.at((side * 5.7, y, 0), 90 * side):
                arch(b, 0, 1.4, 0.8, 1.9, -0.02, kit.GLASS)
            b.box((0.7, 0.9, 6.6), (side * 6.1, y + 1.4, 3.3), kit.ASHLAR)  # a buttress
            b.cylinder(0.4, 1.6, (side * 6.1, y + 1.4, 7.4), kit.ASHLAR, segments=4, top=0.02, rot=(0, 0, 45))
            beam(b, (side * 5.9, y + 1.4, 6.2), (side * 3.5, y + 1.4, 8.2), 0.35, kit.ASHLAR)  # a flyer
            with b.at((side * 3.52, y, 5.6), 90 * side):
                arch(b, 0, 0.6, 0.7, 1.6, -0.02, kit.GLASS)  # a clerestory light
    # The transepts.
    for side in (-1, 1):
        with b.at((side * 5.3, 3.6, 0)):
            b.box((4.6, 4.4, 8.6), (0, 0, 4.3), kit.ASHLAR)
            b.box((4.7, 4.5, 0.4), (0, 0, 0.2), kit.GREY)
            roof(b, 4.6, 4.4, 8.6, pitch=1.0, eave=0.25, swatch=kit.SLATE, gable=kit.ASHLAR)
            for x in (-0.9, 0.9):
                arch(b, x, 2.6, 0.9, 2.8, -2.22, kit.GLASS)
            b.box((0.7, 0.9, 7.6), (side * 2.0, -2.5, 3.8), kit.ASHLAR)
            b.cylinder(0.4, 1.6, (side * 2.0, -2.5, 8.4), kit.ASHLAR, segments=4, top=0.02, rot=(0, 0, 45))
    # The chancel.
    b.box((6.0, 3.6, 8.0), (0, 6.0, 4.0), kit.ASHLAR)
    with b.at((0, 6.0, 0)):
        roof(b, 6.0, 3.6, 8.0, along="y", pitch=1.0, eave=0.2, swatch=kit.SLATE, gable=kit.ASHLAR)
    # The crossing tower and its spire.
    with b.at((0, 3.6, 0)):
        b.box((5.0, 5.0, 17.0), (0, 0, 8.5), kit.ASHLAR)
        for z in (12.6, 16.8):
            b.box((5.08, 5.08, 0.2), (0, 0, z), kit.GREY)
        for side in range(4):
            with b.at((0, 0, 0), 90 * side):
                for x in (-1.1, 1.1):
                    arch(b, x, 13.2, 0.8, 2.0, -2.52, kit.DARK)
                for x in (-1.2, 0.0, 1.2):
                    b.box((0.5, 0.4, 0.6), (x, -2.3, 17.3), kit.ASHLAR)
        for x in (-2.3, 2.3):
            for y in (-2.3, 2.3):
                b.cylinder(0.45, 2.2, (x, y, 18.1), kit.ASHLAR, segments=4, top=0.02, rot=(0, 0, 45))
        b.cylinder(2.3, 13.0, (0, 0, 23.5), kit.SLATE, segments=8, top=0.06, rot=(0, 0, 22.5))
        for side in range(4):
            with b.at((0, 0, 17.0), 90 * side + 45):
                b.prism([(-0.4, 0), (0.4, 0), (0, 1.0)], 0.4, (0, -1.85, 0.6), kit.SLATE)
        b.box((0.1, 0.1, 1.4), (0, 0, 30.6), kit.GOLD)
        b.box((0.7, 0.1, 0.1), (0, 0, 30.9), kit.GOLD)
    for x in (-3.0, 3.0):
        with b.at((x, -7.6, 0.3)):
            kit.pennon(b, 6.0)


# --- the sea buildings (section 7): on the shore, their land half to -X, their water half to +X ---

def harbour(b):
    # A half-timbered storehouse under thatch on a planked wharf with a flint edge, its gable and
    # hoist door to the yard; a landing on piles over the water, a jetty and a boat moored between,
    # barrels and bales, the owner's pennon; 8 x 8 m.
    b.box((4.0, 8.0, 0.3), (-2.0, 0, 0.15), kit.WOOD)  # the wharf
    b.box((0.4, 8.0, 0.5), (-0.1, 0, 0.25), kit.FLINT)  # its edge
    with b.at((-2.1, 1.0, 0.3)):
        walls(b, 3.4, 4.6, front=(kit.timber_door, kit.timber_window))
        r = roof(b, 3.4, 4.6, S, along="y", pitch=1.1, eave=0.25)
        gable_timbers(b, 3.4, 4.6, S, r)
        rect(b, 0, S + 0.2, 0.6, 0.8, -2.36, kit.DARK)  # the hoist door in the gable
        b.box((0.14, 0.9, 0.14), (0, -2.6, S + 1.2), kit.OAK)  # the hoist beam
    blockout.piles(b, 0.0, 4.0, -1.0, 4.0, swatch=kit.DARK)
    blockout.piles(b, 0.0, 4.0, -4.0, -3.2, deck=0.7, swatch=kit.DARK)
    blockout.boat(b, 3.0, (2.3, -2.1), swatch=kit.WOOD)
    for (x, y) in ((-3.3, -2.7), (-2.7, -3.2), (-3.5, -3.5)):
        b.cylinder(0.32, 0.8, (x, y, 0.7), kit.WOOD, segments=8)
    b.box((0.9, 0.9, 0.8), (1.0, 3.0, 1.3), kit.WOOD)
    b.box((0.8, 0.7, 0.6), (1.9, 3.2, 1.2), FELT)
    for (x, y) in ((3.7, 3.7), (3.7, -0.8), (3.7, -3.7)):
        b.cylinder(0.12, 1.5, (x, y, 0.75), kit.DARK, segments=5)
    with b.at((-3.7, 3.7, 0.3)):
        kit.pennon(b, 6.0)


def _slip_shed(b, hull):
    """A timber slipway shed, 4 m wide: oak posts along its sides, a half-timbered back wall, a steep
    slate roof with its ridge along X, its mouth open to the water (+X); with `hull`, a ship on the
    stocks running out of it."""
    for y in (-1.8, 1.8):
        for x in (-4.8, -3.2, -1.6, 0.0):
            b.box((0.26, 0.26, 3.2), (x, y, 1.6), kit.OAK)
        b.box((5.2, 0.24, 0.26), (-2.4, y, 3.1), kit.OAK)
        for x in (-4.0, -2.4, -0.8):
            beam(b, (x - 0.7, y, 2.0), (x + 0.1, y, 3.0), 0.12, kit.OAK)
    with b.at((-5.05, 0, 0), -90, (1.85, 1, 3.2 / S)):
        kit.timber_wall(b)
    with b.at((-2.4, 0, 0)):
        roof(b, 5.6, 3.9, 3.2, pitch=1.1, eave=0.3, swatch=kit.SLATE, gable=kit.DAUB)
    b.box((5.0, 3.2, 0.2), (-2.6, 0, 0.1), kit.GREY)
    if hull:
        blockout.building_hull(b, 7.6, (0.6, 0, 0.4), planks=kit.WOOD, ribs=kit.OAK)


def dockyard(b):
    # Two timber slipway sheds under slate side by side on the shore, a ship on the stocks running
    # out of the nearer one over the water, a crane over it, timber on the landing; 10 x 10 m.
    with b.at((0, -2.5, 0)):
        _slip_shed(b, hull=True)
    with b.at((0, 2.5, 0)):
        _slip_shed(b, hull=False)
    blockout.piles(b, 0.5, 4.6, 1.2, 5.0, deck=0.9, swatch=kit.DARK)
    for i in range(4):
        b.cylinder(0.22, 3.4, (2.8, 2.0 + i * 0.46, 1.12), kit.WOOD, rot=(0, 90, 0), segments=6)
    b.box((1.0, 0.9, 0.7), (4.2, 4.3, 1.35), kit.DARK)
    b.box((0.4, 0.4, 7.0), (0.6, -0.4, 3.5), kit.OAK)  # the crane
    b.box((4.2, 0.3, 0.3), (2.4, -0.9, 6.6), kit.OAK, rot=(0, 0, -15))
    b.cylinder(0.04, 3.4, (4.0, -1.4, 4.9), kit.HAY, segments=4)
    b.box((0.4, 0.4, 0.4), (4.0, -1.4, 3.1), kit.IRON)
    with b.at((-4.8, -4.8, 0)):
        kit.pennon(b, 5.5)


def coastal_tower(b):
    # A drum tower on a flint plinth at the water's edge under a slate cone and the owner's pennon,
    # a banner on its landward face, rocks round its foot; 4 x 4 m.
    b.box((4.0, 4.0, 0.7), (0, 0, 0.35), kit.FLINT)
    b.box((4.04, 4.04, 0.16), (0, 0, 0.62), kit.ASHLAR)
    with b.at((0, 0, 0.7)):
        drum(b, 1.45, 7.6)
    rect(b, 0, 4.4, 0.9, 1.4, -1.47, PLAYER)
    b.box((0.06, 0.12, 0.7), (1.47, 0, 5.0), kit.DARK)  # a slit to the sea
    for (x, y) in ((1.6, 1.6), (1.65, -1.5), (-1.5, 1.65)):
        b.cylinder(0.45, 0.6, (x, y, 0.3), kit.FLINT, segments=5, top=0.2)


# --- the nation's own building -------------------------------------------------------------------

def motte(b):
    # The motte: a turfed mound with a track up its front, a palisade round its top, and on it the
    # plank keep with its hoarding and shingle roof, the owner's banner on its face; 6 x 6 m.
    with b.at((0, 0, 0), 0, (0.6, 0.6, 0.8)):
        kit.motte(b)
    top = 2.4
    n = 6
    for k in range(n):
        if k == 0:
            continue  # the gate, at the track's head
        t = 2 * math.pi * k / n
        with b.at((1.5 * math.sin(t), -1.5 * math.cos(t), top - 0.05), math.degrees(t)):
            kit.stockade(b, 1.7, 1.1, stake=0.3)
    with b.at((0, 0.1, top), 0, (0.5, 0.5, 0.55)):
        kit.timber_keep(b)
    rect(b, 0, top + 1.4, 0.7, 1.0, 0.1 - 0.92, PLAYER)


# --- the Industrial Age's own kinds: one model each ------------------------------------------------

def factory(b):
    # A cotton mill: three storeys of red brick in rows of white sashes under slate, the owner's
    # name painted across it over the loading door, the stair tower a storey higher at its end, the
    # engine house with its tall arched window, the square chimney behind; bales in the yard, the
    # owner's banner; 8 x 8 m.
    brick_block(b, 6.6, 3.4, 8.4, (-0.4, 1.9, 0), floors=3)
    y = 1.9 - 1.7 - 0.01
    sashes(b, (-1.6, -0.5, 1.7, 2.6), y, (1.5,), w=0.6, h=1.2)
    sashes(b, (-1.6, -0.5, 0.6, 1.7, 2.6), y, (4.3, 7.0), w=0.6, h=1.2)
    rect(b, 0.6, 0.0, 1.2, 2.2, y, kit.DARK)  # the loading door
    rect(b, 0.5, 2.95, 3.4, 0.5, y - 0.02, PLAYER)  # the owner's name
    with b.at((-0.4, 1.9, 0)):
        hip_roof(b, 6.6, 3.4, 8.4, pitch=0.5, eave=0.25, swatch=kit.SLATE)
    brick_block(b, 1.6, 1.6, 10.4, (-3.0, 0.0, 0), floors=4)  # the stair tower
    rect(b, -3.0, 0.0, 0.9, 1.9, -0.81, kit.DARK)
    sashes(b, (-3.0,), -0.81, (3.6, 6.2, 8.8), w=0.5, h=1.0)
    with b.at((-3.0, 0.0, 0)):
        hip_roof(b, 1.6, 1.6, 10.4, pitch=1.2, eave=0.15, swatch=kit.SLATE)
        b.cylinder(0.04, 0.7, (0, 0, 11.6), kit.GOLD, segments=4)  # the weathervane
        b.box((0.45, 0.04, 0.18), (0.14, 0, 11.85), kit.GOLD)
    brick_block(b, 1.6, 2.0, 4.2, (3.1, 0.7, 0), floors=1)  # the engine house
    arch(b, 3.1, 1.0, 0.7, 1.8, 0.7 - 1.0 - 0.01, kit.DARK)
    with b.at((3.1, 0.7, 0)):
        hip_roof(b, 1.6, 2.0, 4.2, pitch=0.8, eave=0.15, swatch=kit.SLATE)
    b.box((1.5, 1.5, 1.4), (3.2, 3.0, 0.7), BRICK)  # the chimney: its plinth, its square shaft
    b.box((1.6, 1.6, 0.15), (3.2, 3.0, 1.45), kit.ASHLAR)
    b.cylinder(0.72, 9.0, (3.2, 3.0, 5.9), BRICK, segments=4, top=0.5, rot=(0, 0, 45))
    b.box((0.95, 0.95, 0.3), (3.2, 3.0, 10.55), kit.ASHLAR)
    for x, yy in ((1.0, -2.4), (1.6, -2.8), (2.2, -2.3)):
        sack(b, (x, yy))  # cotton bales
    b.box((0.65, 0.65, 0.6), (-0.4, -3.0, 0.3), kit.WOOD)
    with b.at((-1.6, -3.2, 0), 0, (0.8, 0.8, 0.8)):
        kit.banner_pole(b)


def telegraph_tower(b):
    # The Admiralty's shutter telegraph on a brick tower: red brick with ashlar quoins, its door in
    # the owner's colour, an ashlar parapet, and on the roof the frame of six shutters, four shut
    # and two open in a signal, the owner's flag over it; 2 x 2 m.
    brick_block(b, 1.6, 1.6, 6.0, (0, 0, 0), floors=2)
    rect(b, 0, 0.0, 0.7, 1.7, -0.81, PLAYER)  # the door
    sashes(b, (0,), -0.81, (4.3,), w=0.5, h=0.9)
    b.box((1.8, 1.8, 0.2), (0, 0, 6.1), kit.ASHLAR)
    for x in (-0.62, 0.62):
        b.box((0.1, 0.1, 2.9), (x, 0, 7.65), WHITE)  # the frame
    for z in (6.4, 9.1):
        b.box((1.34, 0.1, 0.1), (0, 0, z), WHITE)
    b.box((0.06, 0.06, 2.7), (0, 0, 7.75), WHITE)
    for (x, z, shut) in ((-0.3, 8.6, True), (0.3, 8.6, False), (-0.3, 7.8, False), (0.3, 7.8, True), (-0.3, 7.0, True), (0.3, 7.0, True)):
        if shut:
            b.box((0.46, 0.05, 0.62), (x, 0, z), kit.DARK)
        else:
            b.box((0.46, 0.5, 0.05), (x, 0, z), kit.DARK)
    b.cylinder(0.03, 0.8, (0, 0, 9.55), kit.DARK, segments=4)  # the flagstaff
    b.box((0.55, 0.04, 0.35), (0.3, 0, 9.75), PLAYER)


def star_fort(b):
    # A bastioned fort of the coast: grey ashlar faced, turfed, an ashlar course round it, a gun on
    # each bastion; the gate under a crenellated brick gatehouse flying the owner's banner; inside,
    # a Martello tower with its gun on the roof and the barracks under slate; 14 x 14 m.
    half = 4.4
    ind.bastions(b, half, 2.2, kit.GREY, kit.TURF, band=kit.ASHLAR)
    brick_block(b, 2.6, 1.8, 3.4, (0, -half, 0), floors=1)  # the gatehouse
    arch(b, 0, 0.0, 1.2, 1.5, -half - 0.91, kit.DARK)
    for x in (-1.05, -0.35, 0.35, 1.05):
        b.box((0.45, 0.4, 0.5), (x, -half - 0.7, 3.65), kit.ASHLAR)
    with b.at((0, -half + 0.2, 3.4), 0, (0.6, 0.6, 0.6)):
        kit.banner_pole(b)
    with b.at((-1.6, 0.8, 0)):  # the Martello tower
        b.cylinder(1.9, 0.5, (0, 0, 0.25), kit.GREY, segments=12, top=1.7)
        b.cylinder(1.7, 3.4, (0, 0, 2.2), kit.ASHLAR, segments=12, top=1.5)
        b.cylinder(1.56, 0.4, (0, 0, 4.1), kit.GREY, segments=12)
        rect(b, 0, 2.0, 0.6, 1.1, -1.66, kit.DARK)  # its door, a floor up
        with b.at((0, 0, 4.3)):
            ind.field_gun(b, (0, 0.2), carriage=kit.OAK)
    brick_block(b, 3.2, 1.8, 2.8, (1.8, 2.0, 0), floors=1)  # the barracks
    sashes(b, (0.9, 1.8, 2.7), 2.0 - 0.9 - 0.01, (1.5,), w=0.55, h=0.9)
    with b.at((1.8, 2.0, 0)):
        hip_roof(b, 3.2, 1.8, 2.8, pitch=0.7, eave=0.2, swatch=kit.SLATE)


BUILDINGS = {
    f.__name__: f
    for f in (
        town_center, town_center_kingdom, house, house_kingdom, barracks, barracks_kingdom,
        lumber_camp, lumber_camp_kingdom, mill, mill_kingdom, mining_camp, mining_camp_kingdom,
        town_center_industrial, house_industrial, barracks_industrial, lumber_camp_industrial,
        mill_industrial, mining_camp_industrial,
        archery_range, stable, blacksmith, market, castle, foundry, temple, wonder,
        harbour, dockyard, coastal_tower, motte, factory, telegraph_tower, star_fort,
    )
}


#: Every building has its damaged states (damage.py).
DAMAGED = tuple(BUILDINGS)


def make(name: str):
    b = Builder(kit.NATION)
    base, level = damage.damaged(name)
    BUILDINGS[base](b)
    if level:
        damage.ruin(b, level, S * 0.8, rubble=(kit.FLINT, kit.WOOD), char=kit.DARK, soot=kit.IRON)
    obj = b.to_object(name)
    # Centred on its footprint by its bounds: a flag or a haystack off to one side is not to pull
    # the building off its cells.
    xs = [v.co.x for v in obj.data.vertices]
    ys = [v.co.y for v in obj.data.vertices]
    dx, dy = (max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2
    for v in obj.data.vertices:
        v.co.x -= dx
        v.co.y -= dy
    return obj


def sheet(out, names):
    """Renders the named buildings side by side through the game camera to `out`."""
    import sheet as sheets
    import sov

    scene = sov.reset_scene()
    objs = [make(n) for n in names]
    for o in objs:
        xs = [c[0] for c in o.bound_box]
        ys = [c[1] for c in o.bound_box]
        print(f"  {o.name}: {sov.triangles(o)} triangles, {max(xs) - min(xs):.1f} x {max(ys) - min(ys):.1f} m")
    # Rows of three for a damage sheet (a building whole, then its two states), of four otherwise.
    sheets.render_sheet(scene, objs, out, per_row=3 if len(names) % 3 == 0 and len(names) % 4 else 4)


def main():
    import sov

    args = sov.args()
    if args[:1] == ["--sheet"]:
        sheet(Path(args[1]), args[2:])
        return
    names = args or [*BUILDINGS, *(f"{n}_damaged{level}" for n in DAMAGED for level in damage.DAMAGE)]
    prints = build_models.footprints()
    failed = [n for n in names if not build_models.build_one(n, prints, make=make, folder="england", kind="building")]
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
