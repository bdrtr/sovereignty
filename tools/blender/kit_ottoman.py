"""The Ottoman architecture kit: about forty pieces the nation's buildings are assembled from.

Whitewashed masonry with ochre stone courses, projecting timber upper floors painted dark red, red
tile hipped roofs, lead domes on octagonal drums, pencil minarets, Iznik tile bands, marble
fountains and cypresses (docs/art/moodboards.md, "Ottomans": the silhouette is **dome plus
minaret**). Every piece samples the Ottoman atlas (`atlas_ottoman.png`), stands on z = 0 with its
front to -Y, and is built at its own origin on the 2 m module, so a building places pieces with
`Builder.at` and they meet edge to edge:

    from blockout import Builder
    import kit_ottoman as kit
    b = Builder("ottoman")
    with b.at((2, 0, 0)):
        kit.wall_window(b)

    blender --background --factory-startup --python tools/blender/kit_ottoman.py -- [out.png]

builds every piece, checks each against the prop budget, saves assets/source/kits/ottoman.blend
(one object per piece, laid out in a grid) and renders the contact sheet (default
docs/art/ottoman-kit.png).
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402

import sov  # noqa: E402
from blockout import PLAYER, Builder  # noqa: E402

NATION = "ottoman"
#: The building module: walls come in 2 m bays.
BAY = 2.0
#: Ground-floor wall height and thickness.
STOREY = 2.6
WALL = 0.4
#: The timber upper floor's height and how far it projects past the wall below.
UPPER = 2.2
JETTY = 0.5

# Swatches.
PLASTER = "ottoman_plaster"
WHITE = "whitewash"
OCHRE = "ottoman_ochre"
TIMBER = "painted_timber"
TILE = "ottoman_tile"
LEAD = "ottoman_lead"
MARBLE = "marble"
BLUE = "ottoman_tile_blue"
TURQUOISE = "iznik_turquoise"
GOLD = "gold_trim"
DARK = "dark_timber"
STONE = "cut_stone"
CYPRESS = "cypress"
IRON = "iron"


def pointed_arch(width, spring, rise, segments=4):
    """The outline of a pointed arch opening, counter-clockwise from the front: straight jambs up
    to `spring`, then two arcs meeting `rise` above it."""
    half = width / 2
    left = [(-half, 0.0), (half, 0.0), (half, spring)]
    arc = []
    for k in range(1, segments):
        t = k / segments
        arc.append((half * (1 - t) ** 0.8, spring + rise * math.sin(t * math.pi / 2)))
    top = [(0.0, spring + rise)]
    mirror = [(-x, z) for (x, z) in reversed(arc)]
    return left + arc + top + mirror + [(-half, spring)]


# --- walls -------------------------------------------------------------------------------------------

def _wall_body(b, height=STOREY, swatch=PLASTER):
    b.box((BAY, WALL, height), (0, 0, height / 2), swatch)
    b.box((BAY + 0.02, WALL + 0.06, 0.35), (0, 0, 0.175), OCHRE)  # stone plinth course


def wall(b):
    """A plain whitewashed bay."""
    _wall_body(b)


def wall_window(b):
    """A bay with a marble-framed window and its iron grille."""
    _wall_body(b)
    b.box((0.9, 0.06, 1.1), (0, -WALL / 2 - 0.02, 1.45), MARBLE)
    b.box((0.7, 0.06, 0.9), (0, -WALL / 2 - 0.04, 1.45), DARK)
    for x in (-0.18, 0.18):
        b.box((0.04, 0.04, 0.9), (x, -WALL / 2 - 0.08, 1.45), IRON)


def wall_door(b):
    """A bay with a pointed-arch door in an ochre frame."""
    _wall_body(b)
    b.prism(pointed_arch(1.25, 1.5, 0.55), 0.06, (0, -WALL / 2 - 0.02, 0), OCHRE)
    b.prism(pointed_arch(1.0, 1.4, 0.45), 0.06, (0, -WALL / 2 - 0.05, 0), DARK)


def wall_corner(b):
    """A corner pier of ochre stone that closes two walls meeting at right angles."""
    b.box((WALL + 0.1, WALL + 0.1, STOREY + 0.1), (0, 0, (STOREY + 0.1) / 2), OCHRE)


def wall_stone(b):
    """A bay of banded ashlar for the second age: stone courses with whitewash between."""
    b.box((BAY, WALL, STOREY), (0, 0, STOREY / 2), PLASTER)
    for z in (0.25, 1.05, 1.85):
        b.box((BAY + 0.02, WALL + 0.04, 0.42), (0, 0, z), OCHRE)


def wall_arcade(b):
    """An open arcade bay: two marble piers carrying a pointed arch."""
    for x in (-BAY / 2 + 0.15, BAY / 2 - 0.15):
        b.box((0.3, 0.3, 1.9), (x, 0, 0.95), MARBLE)
    b.prism([(-BAY / 2, 1.9), (BAY / 2, 1.9), (BAY / 2, STOREY), (-BAY / 2, STOREY)], 0.3, (0, 0, 0), PLASTER)
    b.prism(pointed_arch(1.4, 1.9, 0.45), 0.32, (0, 0, 0), DARK)


def tile_band(b):
    """A frieze of Iznik tile along a bay, under the eaves or over a door."""
    b.box((BAY, 0.05, 0.3), (0, -WALL / 2 - 0.03, STOREY - 0.3), BLUE)
    for x in (-0.6, 0.0, 0.6):
        b.box((0.16, 0.06, 0.16), (x, -WALL / 2 - 0.06, STOREY - 0.3), TURQUOISE, rot=(0, 45, 0))


# --- the timber upper floor -----------------------------------------------------------------------

def _upper_body(b):
    # A floor that projects JETTY past the wall below on the front.
    y = -JETTY / 2
    b.box((BAY, WALL + JETTY, 0.2), (0, y, 0.1), TIMBER)  # floor beam
    b.box((BAY, WALL, UPPER), (0, y - JETTY / 2, UPPER / 2 + 0.2), WHITE)
    for x in (-BAY / 2 + 0.06, BAY / 2 - 0.06):
        b.box((0.12, WALL + 0.04, UPPER), (x, y - JETTY / 2, UPPER / 2 + 0.2), TIMBER)
    b.box((BAY, WALL + 0.04, 0.12), (0, y - JETTY / 2, UPPER + 0.14), TIMBER)


def jetty(b):
    """A bay of the timber upper floor, projecting over the street; set it on a wall (z = STOREY)."""
    _upper_body(b)


def jetty_window(b):
    """An upper-floor bay with a latticed window."""
    _upper_body(b)
    y = -JETTY - WALL / 2 - 0.03
    b.box((0.9, 0.05, 1.0), (0, y, 1.3), TIMBER)
    b.box((0.75, 0.05, 0.85), (0, y - 0.02, 1.3), DARK)
    for x in (-0.2, 0.2):
        b.box((0.04, 0.05, 0.85), (x, y - 0.05, 1.3), TIMBER)


def jetty_brackets(b):
    """The diagonal timber braces under a projecting floor; set them at the top of the wall."""
    for x in (-BAY / 2 + 0.25, BAY / 2 - 0.25):
        b.prism([(0, 0), (0.12, 0), (0.12, 0.08), (-JETTY + 0.04, 0.6), (-JETTY - 0.08, 0.6)], 0.12, (x, -WALL / 2, -0.6), TIMBER, turn=90)


def bay_window(b):
    """A *cumba*: an enclosed window box projecting from the upper floor."""
    b.box((1.4, 0.7, 1.5), (0, -JETTY - WALL / 2 - 0.35, 1.25), TIMBER)
    b.box((1.2, 0.05, 0.9), (0, -JETTY - WALL / 2 - 0.72, 1.35), DARK)
    for x in (-0.66, 0.66):
        b.box((0.05, 0.6, 0.9), (x, -JETTY - WALL / 2 - 0.35, 1.35), DARK)
    b.box((1.6, 0.9, 0.12), (0, -JETTY - WALL / 2 - 0.35, 2.05), TILE)


# --- roofs ----------------------------------------------------------------------------------------

def hip_roof(b, width=4.0, depth=4.0, rise=1.6, eave=0.6, swatch=TILE):
    """A hipped roof over a `width` x `depth` block, overhanging `eave` all round: four planes,
    meeting at a point over a square and along a ridge over an oblong. Set it on the walls' top."""
    w, d = width / 2 + eave, depth / 2 + eave
    ridge = max(0.0, (width - depth) / 2)
    ridge_y = max(0.0, (depth - width) / 2)
    verts = [(-w, -d, 0), (w, -d, 0), (w, d, 0), (-w, d, 0), (-ridge, -ridge_y, rise), (ridge, ridge_y, rise)]
    if ridge > 0:
        faces = [(0, 1, 5, 4), (1, 2, 5), (2, 3, 4, 5), (3, 0, 4)]
    elif ridge_y > 0:
        faces = [(0, 1, 4), (1, 2, 5, 4), (2, 3, 5), (3, 0, 4, 5)]
    else:
        verts = verts[:5]
        faces = [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)]
    faces.append((3, 2, 1, 0))  # the soffit, seen from below
    b.mesh(verts, faces, swatch)
    b.box((2 * w, 0.08, 0.14), (0, -d + 0.04, 0.0), TIMBER)  # the eave board


def hip_roof_square(b):
    """A pyramidal hipped roof over a 4 x 4 m house."""
    hip_roof(b, 4.0, 4.0)


def hip_roof_long(b):
    """A hipped roof with a ridge, over a 6 x 4 m block."""
    hip_roof(b, 6.0, 4.0, rise=1.7)


def lean_to(b):
    """A single-pitch tile roof against a wall, over a porch or a stall row: 2 m deep."""
    run, rise = 2.2, 0.9
    b.box((BAY, math.hypot(run, rise), 0.12), (0, -run / 2, rise / 2), TILE, rot=(-math.degrees(math.atan2(rise, run)), 0, 0))


def chimney(b):
    """An Ottoman chimney: a slim plastered stack under a little conical cap."""
    b.box((0.45, 0.45, 1.3), (0, 0, 0.65), PLASTER)
    b.cylinder(0.32, 0.45, (0, 0, 1.55), TILE, segments=6, top=0.02)


# --- domes ----------------------------------------------------------------------------------------

def drum(b, radius=1.8, height=1.2):
    """The octagonal drum a dome sits on, with a window on every other face."""
    b.cylinder(radius, height, (0, 0, height / 2), PLASTER, segments=8, rot=(0, 0, 22.5))
    for k in range(0, 8, 2):
        t = math.radians(45 * k)
        r = radius * math.cos(math.radians(22.5)) + 0.02
        b.box((0.45, 0.06, 0.6), (r * math.sin(t), -r * math.cos(t), height * 0.55), DARK, rot=(0, 0, math.degrees(t)))
    b.cylinder(radius + 0.12, 0.15, (0, 0, height), OCHRE, segments=8, rot=(0, 0, 22.5))  # cornice


def drum_octagonal(b):
    """A drum for a small dome."""
    drum(b)


def alem(b, z=0.0, size=1.0):
    """The finial: a gilded rod with balls and a crescent."""
    b.cylinder(0.05 * size, 0.9 * size, (0, 0, z + 0.45 * size), GOLD, segments=4)
    b.ball(0.13 * size, (0, 0, z + 0.3 * size), GOLD)
    b.box((0.36 * size, 0.04, 0.08 * size), (0, 0, z + 0.95 * size), GOLD, rot=(0, 30, 0))
    b.box((0.36 * size, 0.04, 0.08 * size), (0, 0, z + 0.95 * size), GOLD, rot=(0, -30, 0))


def dome_small(b):
    """A lead dome on its drum, 3.6 m across, crowned by the finial."""
    drum(b, 1.8, 1.2)
    b.dome(1.85, (0, 0, 1.27), LEAD, segments=10, rings=3)
    alem(b, 1.27 + 1.85, 0.8)


def dome_large(b):
    """The great dome of a mosque, 7 m across, its drum ringed with windows and buttresses."""
    drum(b, 3.5, 1.6)
    for k in range(8):
        t = math.radians(45 * k + 22.5)
        b.box((0.5, 0.9, 1.2), (3.7 * math.sin(t), -3.7 * math.cos(t), 1.6), OCHRE, rot=(0, 0, math.degrees(t)))
        b.cylinder(0.22, 0.6, (3.7 * math.sin(t), -3.7 * math.cos(t), 2.5), LEAD, segments=6, top=0.0)
    b.dome(3.55, (0, 0, 1.67), LEAD, segments=14, rings=4, rise=3.2)
    alem(b, 1.67 + 3.2, 1.2)


def half_dome(b):
    """A half-dome that steps down from a great dome, its open side to +Y against the hall."""
    r = 2.6
    verts, faces = [], []
    rings, seg = 3, 6
    for k in range(rings + 1):
        a = (math.pi / 2) * k / rings
        rr, z = r * math.cos(a), r * 0.85 * math.sin(a)
        for s in range(seg + 1):
            t = math.pi * s / seg  # 0..180° across the front
            verts.append((rr * math.cos(t), -rr * math.sin(t), z))
    for k in range(rings):
        for s in range(seg):
            a = k * (seg + 1) + s
            faces.append((a + 1, a, a + seg + 1, a + seg + 2))
    b.mesh(verts, faces, LEAD)
    b.prism([(-r, 0), (r, 0), (r, 0.3), (-r, 0.3)], 0.2, (0, 0.1, -0.3), OCHRE)


def corner_turret(b):
    """A little domed turret for the corners round a great dome."""
    b.cylinder(0.45, 1.0, (0, 0, 0.5), PLASTER, segments=8)
    b.dome(0.5, (0, 0, 1.0), LEAD, segments=8, rings=2)
    alem(b, 1.5, 0.4)


# --- the minaret ----------------------------------------------------------------------------------

def minaret_base(b):
    """The square stone base a minaret rises from, chamfered to a polygon at the top."""
    b.box((1.6, 1.6, 2.6), (0, 0, 1.3), OCHRE)
    b.cylinder(0.95, 0.6, (0, 0, 2.9), OCHRE, segments=12, top=0.7)


def minaret_shaft(b, height=6.0):
    """A pencil shaft segment, 6 m: stack them for a taller minaret."""
    b.cylinder(0.62, height, (0, 0, height / 2), WHITE, segments=12)
    b.cylinder(0.64, 0.12, (0, 0, height - 0.06), OCHRE, segments=12)


def minaret_balcony(b):
    """The *şerefe*: a balcony on corbels round the shaft, with a marble parapet."""
    b.cylinder(0.62, 1.2, (0, 0, 0.6), WHITE, segments=12)
    b.cylinder(1.05, 0.35, (0, 0, 0.55), OCHRE, segments=12, top=0.65)  # corbelling, widening upward
    b.cylinder(1.08, 0.12, (0, 0, 0.78), MARBLE, segments=12)
    b.cylinder(1.06, 0.45, (0, 0, 1.05), MARBLE, segments=12, top=1.06)


def minaret_cap(b):
    """The tall lead cone that ends a minaret, with its finial."""
    b.cylinder(0.55, 0.8, (0, 0, 0.4), WHITE, segments=12)
    b.cylinder(0.7, 2.6, (0, 0, 2.1), LEAD, segments=12, top=0.02)
    alem(b, 3.35, 0.6)


def minaret(b):
    """A whole minaret, base to finial, 17 m: the pieces above stacked."""
    minaret_base(b)
    with b.at((0, 0, 3.2)):
        minaret_shaft(b, 6.0)
    with b.at((0, 0, 9.2)):
        minaret_balcony(b)
    with b.at((0, 0, 10.7)):
        minaret_shaft(b, 2.0)
    with b.at((0, 0, 12.7)):
        minaret_cap(b)


# --- arcades and porticoes ------------------------------------------------------------------------

def column(b):
    """A marble column with a muqarnas-like capital and a stone base."""
    b.box((0.45, 0.45, 0.3), (0, 0, 0.15), OCHRE)
    b.cylinder(0.17, 2.0, (0, 0, 1.3), MARBLE, segments=8)
    b.cylinder(0.32, 0.3, (0, 0, 2.45), MARBLE, segments=8, top=0.18, rot=(180, 0, 0))


def portico_bay(b):
    """A portico bay: an arch between two columns under a small dome, 2 m wide."""
    for x in (-BAY / 2, BAY / 2):
        with b.at((x, 0, 0)):
            column(b)
    b.prism([(-BAY / 2, 2.6), (BAY / 2, 2.6), (BAY / 2, 3.2), (-BAY / 2, 3.2)], 0.3, (0, 0, 0), PLASTER)
    b.box((BAY + 0.3, BAY, 0.2), (0, BAY / 2 - 0.15, 3.3), OCHRE)
    b.dome(0.9, (0, BAY / 2 - 0.15, 3.4), LEAD, segments=8, rings=2)


def stairs(b):
    """Three stone steps up to a raised floor, 2 m wide."""
    for k in range(3):
        b.box((BAY, 0.9 - 0.3 * k, 0.18), (0, -0.3 * k / 2 - 0.3, 0.09 + 0.18 * k), STONE)


# --- defences -------------------------------------------------------------------------------------

def crenel_wall(b):
    """A stretch of town wall with its walk and swallowtail-free square merlons, 2 m."""
    b.box((BAY, 1.2, 4.0), (0, 0, 2.0), STONE)
    b.box((BAY + 0.02, 1.26, 0.5), (0, 0, 0.25), OCHRE)
    for x in (-0.6, 0.6):
        b.box((0.55, 0.35, 0.7), (x, -0.42, 4.35), STONE)


def tower_round(b):
    """A round wall tower, 4 m across, crenellated and roofed with a lead cone."""
    b.cylinder(2.0, 6.0, (0, 0, 3.0), STONE, segments=12)
    b.cylinder(2.04, 0.5, (0, 0, 0.25), OCHRE, segments=12)
    for k in range(8):
        t = math.radians(45 * k)
        b.box((0.6, 0.35, 0.7), (1.85 * math.sin(t), -1.85 * math.cos(t), 6.35), STONE, rot=(0, 0, math.degrees(t)))
    b.cylinder(1.7, 2.4, (0, 0, 7.2), LEAD, segments=12, top=0.05)


def gate_arch(b):
    """A town gate: a deep pointed arch through a stone block, 6 m wide, a banner over it."""
    b.prism([(-3, 0), (-1.2, 0), (-1.2, 2.6)] + [(x, z) for (x, z) in pointed_arch(2.4, 2.6, 1.0)[3:-1]] + [(1.2, 2.6), (1.2, 0), (3, 0), (3, 5.5), (-3, 5.5)], 2.0, (0, 0, 0), STONE)
    b.prism(pointed_arch(2.8, 2.6, 1.15), 0.08, (0, -1.03, 0), OCHRE)
    b.prism(pointed_arch(2.4, 2.6, 1.0), 0.08, (0, -1.06, 0), DARK)
    b.box((6.1, 2.1, 0.4), (0, 0, 5.7), OCHRE)
    b.box((1.2, 0.05, 1.4), (0, -1.08, 4.4), PLAYER)


# --- ornament and props ---------------------------------------------------------------------------

def fountain(b):
    """A *şadırvan*: an octagonal marble basin under an eight-posted lead-roofed canopy."""
    b.cylinder(1.6, 0.6, (0, 0, 0.3), MARBLE, segments=8, rot=(0, 0, 22.5))
    b.cylinder(1.3, 0.1, (0, 0, 0.6), TURQUOISE, segments=8, rot=(0, 0, 22.5))  # the water
    b.cylinder(0.35, 1.0, (0, 0, 1.1), MARBLE, segments=8)
    for k in range(8):
        t = math.radians(45 * k + 22.5)
        b.box((0.14, 0.14, 2.4), (1.75 * math.sin(t), -1.75 * math.cos(t), 1.2), TIMBER)
    b.cylinder(2.3, 1.2, (0, 0, 3.0), LEAD, segments=8, top=0.3, rot=(0, 0, 22.5))
    alem(b, 3.6, 0.5)


def cypress(b):
    """A cypress: a tall dark flame, the Ottoman town's tree."""
    b.cylinder(0.12, 0.8, (0, 0, 0.4), DARK, segments=5)
    b.cylinder(0.75, 3.0, (0, 0, 2.1), CYPRESS, segments=7, top=0.55)
    b.cylinder(0.55, 2.8, (0, 0, 5.0), CYPRESS, segments=7, top=0.02)


def awning(b):
    """A striped cloth awning in the owner's colour over a door or a stall, 2 m."""
    b.box((BAY, 1.1, 0.06), (0, -0.55, 0), PLAYER, rot=(-18, 0, 0))
    for x in (-BAY / 2 + 0.05, BAY / 2 - 0.05):
        b.cylinder(0.03, 1.2, (x, -1.05, -0.6), DARK, segments=4)


def banner_pole(b):
    """A tall pole with a swallow-tailed pennant in the owner's colour and a gilded tip."""
    b.cylinder(0.06, 5.0, (0, 0, 2.5), DARK, segments=5)
    b.prism([(0, 0), (1.3, 0.15), (1.0, 0.45), (1.3, 0.75), (0, 0.9)], 0.04, (0.06, 0, 3.9), PLAYER)
    b.ball(0.12, (0, 0, 5.05), GOLD)


def lattice_screen(b):
    """A turned-wood lattice screen for a window or a gallery, 2 m."""
    b.box((BAY, 0.08, 1.2), (0, 0, 0.6), TIMBER)
    for k in range(5):
        b.box((0.05, 0.1, 1.0), (-0.8 + 0.4 * k, -0.02, 0.6), DARK)
    b.box((BAY - 0.2, 0.1, 0.05), (0, -0.02, 0.6), DARK)


def well(b):
    """A well: a round stone kerb under a timber frame and pulley."""
    b.cylinder(0.75, 0.8, (0, 0, 0.4), STONE, segments=8)
    b.cylinder(0.55, 0.05, (0, 0, 0.78), DARK, segments=8)
    for x in (-0.7, 0.7):
        b.box((0.12, 0.12, 1.9), (x, 0, 0.95), TIMBER)
    b.box((1.6, 0.14, 0.14), (0, 0, 1.9), TIMBER)
    b.cylinder(0.15, 0.2, (0, 0, 1.75), IRON, segments=6, rot=(0, 90, 0))


def market_stall(b):
    """A market stall: a timber counter under a canopy in the owner's colour, 2 m."""
    b.box((1.8, 0.8, 0.9), (0, 0, 0.45), TIMBER)
    for x in (-0.85, 0.85):
        for y in (-0.35, 0.35):
            b.cylinder(0.04, 2.1, (x, y, 1.05), DARK, segments=4)
    b.box((2.1, 1.2, 0.06), (0, 0, 2.1), PLAYER, rot=(-8, 0, 0))
    for x, s in ((-0.5, "berry"), (0.0, "gold_trim"), (0.5, "leaf")):
        b.box((0.4, 0.4, 0.2), (x, -0.05, 1.0), s)


def tomb(b):
    """A *türbe*: a small octagonal tomb with a pointed door and a ribbed lead dome."""
    b.cylinder(1.6, 0.3, (0, 0, 0.15), OCHRE, segments=8, rot=(0, 0, 22.5))
    b.cylinder(1.4, 2.8, (0, 0, 1.7), PLASTER, segments=8, rot=(0, 0, 22.5))
    b.prism(pointed_arch(0.8, 1.2, 0.4), 0.06, (0, -1.32, 0.3), DARK)
    b.cylinder(1.5, 0.15, (0, 0, 3.1), OCHRE, segments=8, rot=(0, 0, 22.5))
    b.dome(1.35, (0, 0, 3.15), LEAD, segments=8, rings=3, rise=1.6)
    alem(b, 4.75, 0.5)


def courtyard_wall(b):
    """A low courtyard wall bay with a tile-capped coping, 2 m."""
    b.box((BAY, 0.3, 1.6), (0, 0, 0.8), PLASTER)
    b.box((BAY + 0.04, 0.42, 0.14), (0, 0, 1.67), TILE)
    b.box((BAY + 0.02, 0.34, 0.25), (0, 0, 0.125), OCHRE)


def eave_cornice(b):
    """A carved timber eave cornice along a bay, under a roof's edge."""
    b.box((BAY, 0.5, 0.12), (0, -0.2, 0.0), TIMBER)
    for x in (-0.75, -0.25, 0.25, 0.75):
        b.prism([(0, 0), (0.1, 0), (0.1, -0.3), (0.0, -0.35)], 0.08, (x, -0.35, 0.0), TIMBER, turn=90)


def gallery_rail(b):
    """A marble balustrade for a gallery or a terrace edge, 2 m."""
    b.box((BAY, 0.2, 0.12), (0, 0, 0.9), MARBLE)
    b.box((BAY, 0.25, 0.12), (0, 0, 0.06), MARBLE)
    for k in range(6):
        b.cylinder(0.05, 0.8, (-0.85 + 0.34 * k, 0, 0.5), MARBLE, segments=5)


#: Every piece by name, in sheet order.
PIECES = {
    f.__name__: f
    for f in (
        wall, wall_window, wall_door, wall_corner, wall_stone, wall_arcade, tile_band, courtyard_wall,
        jetty, jetty_window, jetty_brackets, bay_window, eave_cornice, lattice_screen, gallery_rail, stairs,
        hip_roof_square, hip_roof_long, lean_to, chimney, drum_octagonal, dome_small, dome_large, half_dome,
        corner_turret, minaret_base, minaret_shaft, minaret_balcony, minaret_cap, minaret, column, portico_bay,
        crenel_wall, tower_round, gate_arch, fountain, tomb, cypress, well, market_stall, awning, banner_pole,
    )
}


def build(name: str):
    """One piece as its own object, sampling the Ottoman atlas."""
    b = Builder(NATION)
    PIECES[name](b)
    return b.to_object(f"ottoman_{name}")


def main():
    import sheet

    args = sov.args()
    out = Path(args[0]) if args else sov.REPO / "docs/art/ottoman-kit.png"
    scene = sov.reset_scene()
    budget = sov.BUDGET["prop"]["tris"]
    objs, failed = [], []
    for name in PIECES:
        obj = build(name)
        tris = sov.triangles(obj)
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
    sov.save(sov.REPO / "assets/source/kits/ottoman.blend")
    print(f"kit: {len(objs)} pieces" + (f"; over budget: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
