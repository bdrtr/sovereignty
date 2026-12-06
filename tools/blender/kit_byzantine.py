"""The Byzantine architecture kit: about forty pieces the nation's buildings are assembled from.

Red brick banded with pale stone, from houses to the land walls; round arches framed in stone;
low-pitched orange tile roofs and barrel vaults; shallow domes on drums ringed with windows, tiled
on small churches and leaded on great ones; apses and narthexes; arcaded markets under awnings;
marble and porphyry columns; olives, vines and amphorae (docs/art/moodboards.md, "Byzantium": the
silhouette is **the striped wall and the low dome**). Every piece samples the Byzantine atlas
(`atlas_byzantine.png`), stands on z = 0 with its front to -Y, and is built at its own origin on
the 2 m module, so a building places pieces with `Builder.at` and they meet edge to edge:

    from blockout import Builder
    import kit_byzantine as kit
    b = Builder("byzantine")
    with b.at((2, 0, 0)):
        kit.wall_window(b)

    blender --background --factory-startup --python tools/blender/kit_byzantine.py -- [out.png]

builds every piece, checks each against the prop budget, saves assets/source/kits/byzantine.blend
(one object per piece) and renders the contact sheet (default docs/art/byzantine-kit.png).
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402

import sov  # noqa: E402
from blockout import PLAYER, Builder  # noqa: E402

NATION = "byzantine"
#: The building module: walls come in 2 m bays.
BAY = 2.0
#: Ground-floor wall height and thickness.
STOREY = 2.8
WALL = 0.45
#: The pale stone bands across a storey of brick, (centre, height): the plinth, two courses, the
#: course under the eaves.
BANDS = ((0.18, 0.36), (1.1, 0.24), (1.85, 0.24), (2.66, 0.28))
#: A provincial wall's: only the plinth and the course under the eaves, the brick plain between.
PLAIN = (BANDS[0], BANDS[-1])
#: How far in front of a wall's face its frames and openings stand: clear of the bands.
FACE = WALL / 2 + 0.04

# Swatches.
BRICK = "byzantine_brick"
STONE = "limestone"
SAND = "sandstone"
TILE = "byzantine_tile"
PURPLE = "imperial_purple"
PORPHYRY = "porphyry"
MARBLE = "byzantine_marble"
OLIVE = "olive_leaf"
LEAD = "lead_dome"
GOLD = "gold_trim"
DARK = "dark_timber"
WOOD = "raw_wood"
IRON = "iron"
LEAF = "leaf"
CYPRESS = "leaf_dark"
GRAPES = "byzantine_purple"
#: The shared Iznik blue reads as water in a basin.
WATER = "ottoman_tile_blue"


def round_arch(width, spring, segments=6):
    """The outline of a round-arched opening, counter-clockwise from the front: straight jambs up
    to `spring`, a half circle over them."""
    h = width / 2
    arc = [(h * math.cos(math.pi * k / segments), spring + h * math.sin(math.pi * k / segments)) for k in range(1, segments)]
    return [(-h, 0.0), (h, 0.0), (h, spring)] + arc + [(-h, spring)]


def arch_ring(inner, outer, spring=0.0, segments=6):
    """The outline of an arch's frame — a band from radius `inner` to `outer` over jambs `spring`
    high — counter-clockwise from the front."""
    inside = [(inner * math.cos(math.pi * k / segments), spring + inner * math.sin(math.pi * k / segments)) for k in range(segments, -1, -1)]
    outside = [(outer * math.cos(math.pi * k / segments), spring + outer * math.sin(math.pi * k / segments)) for k in range(segments + 1)]
    return [(-outer, 0.0), (-inner, 0.0)] + inside + [(inner, 0.0), (outer, 0.0)] + outside


def _arched(b, width, spring, z, frame=STONE, y=-FACE):
    """An arched opening on a wall's face: dark, in a frame of `frame`."""
    b.prism(round_arch(width, spring), 0.05, (0, y - 0.01, z), DARK)
    b.prism(arch_ring(width / 2, width / 2 + 0.14, spring), 0.06, (0, y - 0.02, z), frame)


# --- walls -------------------------------------------------------------------------------------------

def _banded(b, width=BAY, height=STOREY, depth=WALL, body=BRICK, band=STONE, bands=BANDS):
    """A block of `body` with the `bands` of `band` across it that fit its height."""
    b.box((width, depth, height), (0, 0, height / 2), body)
    for z, h in bands:
        if z + h / 2 <= height + 0.01:
            b.box((width + 0.02, depth + 0.04, h), (0, 0, z), band)


def wall(b):
    """A bay of brick banded with pale stone."""
    _banded(b)


def wall_window(b):
    """A banded bay with a round-arched window framed in stone."""
    _banded(b)
    _arched(b, 0.7, 0.75, 1.0)
    b.box((0.95, 0.14, 0.08), (0, -FACE - 0.04, 0.98), STONE)  # the sill


def wall_door(b):
    """A banded bay with a round-arched door in a marble frame."""
    _banded(b)
    _arched(b, 1.05, 1.45, 0.0, frame=MARBLE)


def wall_plain(b):
    """A provincial bay: plain brick on a stone plinth under a stone eaves course."""
    _banded(b, bands=PLAIN)


def wall_plain_window(b):
    """A plain brick bay with a small round-arched window, its arch turned in brick."""
    _banded(b, bands=PLAIN)
    _arched(b, 0.6, 0.65, 1.05, frame=BRICK)


def wall_plain_door(b):
    """A plain brick bay with a round-arched timber door under a brick arch."""
    _banded(b, bands=PLAIN)
    b.prism(round_arch(1.0, 1.35), 0.05, (0, -FACE - 0.01, 0.0), WOOD)
    b.prism(arch_ring(0.5, 0.64, 1.35), 0.06, (0, -FACE - 0.02, 0.0), BRICK)


def wall_trifora(b):
    """A church's bay: three narrow arched lights under one stone relieving arch."""
    _banded(b)
    b.prism(round_arch(1.5, 0.95), 0.05, (0, -FACE - 0.01, 0.75), STONE)
    for x in (-0.47, 0.0, 0.47):
        b.prism(round_arch(0.32, 0.7), 0.05, (x, -FACE - 0.03, 0.85), DARK)
    b.prism(arch_ring(0.75, 0.9, 0.95), 0.06, (0, -FACE - 0.04, 0.75), BRICK)


def wall_blind_arch(b):
    """A bay with a blind arch: a recessed stone panel framed by a stepped brick arch."""
    _banded(b)
    b.prism(round_arch(1.3, 1.4), 0.05, (0, -FACE - 0.01, 0.36), STONE)
    b.prism(arch_ring(0.65, 0.82, 1.4), 0.08, (0, -FACE - 0.04, 0.36), BRICK)


def wall_ashlar(b):
    """A bay of the capital's tan ashlar with thin brick courses: the stripes the other way round."""
    _banded(b, body=SAND, band=BRICK)


def wall_corner(b):
    """A pier of pale stone that closes two walls meeting at right angles."""
    b.box((WALL + 0.12, WALL + 0.12, STOREY + 0.1), (0, 0, (STOREY + 0.1) / 2), STONE)


def cornice(b):
    """A brick cornice over a stone string course along a bay, set on a wall's top."""
    b.box((BAY + 0.02, WALL + 0.3, 0.12), (0, -0.05, 0.06), STONE)
    b.box((BAY + 0.02, WALL + 0.2, 0.18), (0, -0.02, 0.21), BRICK)


def column(b, height=2.0):
    """A marble column on a stone base under an impost capital, `height` to the arch's spring."""
    b.box((0.4, 0.4, 0.2), (0, 0, 0.1), STONE)
    b.cylinder(0.14, height - 0.5, (0, 0, 0.2 + (height - 0.5) / 2), MARBLE, segments=8)
    b.cylinder(0.3, 0.3, (0, 0, height - 0.15), MARBLE, segments=4, top=0.15, rot=(180, 0, 45))
    b.box((0.46, 0.46, 0.06), (0, 0, height - 0.03), STONE)


def arcade(b):
    """An arcade bay: a round arch on two marble columns, brick spandrels, a stone band, 2 m."""
    r, spring = 0.7, 2.0
    for x in (-0.84, 0.84):
        with b.at((x, 0, 0)):
            column(b, spring)
    arc = [(r * math.cos(math.pi * k / 6), spring + r * math.sin(math.pi * k / 6)) for k in range(6, -1, -1)]
    top = STOREY + 0.2
    b.prism([(-BAY / 2, spring), (-r, spring)] + arc[1:-1] + [(r, spring), (BAY / 2, spring), (BAY / 2, top), (-BAY / 2, top)],
            0.4, (0, 0, 0), BRICK)
    b.prism(arch_ring(r, r + 0.14), 0.05, (0, -0.22, spring), STONE)
    b.box((BAY + 0.02, 0.44, 0.22), (0, 0, top + 0.11), STONE)


def balcony(b):
    """A timber balcony on raking brackets, its floor at the origin: set it at an upper floor."""
    b.box((BAY, 1.0, 0.14), (0, -0.5, 0.07), WOOD)
    for x in (-0.92, -0.31, 0.31, 0.92):
        b.box((0.08, 0.08, 0.9), (x, -0.95, 0.52), DARK)
    b.box((BAY, 0.1, 0.08), (0, -0.95, 0.96), DARK)
    b.box((BAY, 0.05, 0.06), (0, -0.95, 0.5), DARK)
    for x in (-0.75, 0.75):
        b.box((0.09, 1.1, 0.09), (x, -0.45, -0.45), DARK, rot=(-40, 0, 0))


def stairs(b):
    """Three marble steps up to a raised floor, 2 m wide."""
    for k in range(3):
        b.box((BAY, 0.9 - 0.3 * k, 0.18), (0, -0.3 * k / 2 - 0.3, 0.09 + 0.18 * k), MARBLE)


# --- roofs and vaults ----------------------------------------------------------------------------

def gable_roof(b, width=4.0, depth=4.0, rise=None, eave=0.4, swatch=TILE):
    """A low-pitched gable roof over a `width` x `depth` block, ridge along X, overhanging `eave`,
    with its brick gable ends. Set it on the walls' top."""
    # Low, as the moodboard's, but steep enough that the two slopes read apart from above.
    rise = depth * 0.3 if rise is None else rise
    w, d = width / 2 + eave, depth / 2 + eave
    # The ridge `rise` over the wall line, the slope running on past it and down to the eave.
    drop = rise * eave / (depth / 2)
    verts = [(-w, -d, -drop), (w, -d, -drop), (w, d, -drop), (-w, d, -drop), (-w, 0, rise), (w, 0, rise)]
    b.mesh(verts, [(0, 1, 5, 4), (2, 3, 4, 5), (3, 2, 1, 0)], swatch)
    gable = [(-depth / 2, 0), (depth / 2, 0), (0, rise)]
    for x in (-width / 2 + WALL / 2, width / 2 - WALL / 2):
        b.prism(gable, WALL, (x, 0, -0.01), BRICK, turn=90)
    b.box((2 * w + 0.04, 0.22, 0.12), (0, 0, rise + 0.03), swatch)  # the ridge
    for y in (-d + 0.04, d - 0.04):
        b.box((2 * w, 0.08, 0.12), (0, y, -drop), DARK)  # eave boards


def hip_roof(b, width=4.0, depth=4.0, rise=None, eave=0.4, swatch=TILE):
    """A low hipped tile roof over a `width` x `depth` block, its ridge along the longer side,
    overhanging `eave`. Set it on the walls' top."""
    rise = min(width, depth) * 0.3 if rise is None else rise
    w, d = width / 2 + eave, depth / 2 + eave
    drop = rise * eave / (min(width, depth) / 2)
    r = abs(w - d)
    if r < 0.05:  # square: a pyramid
        verts = [(-w, -d, -drop), (w, -d, -drop), (w, d, -drop), (-w, d, -drop), (0, 0, rise)]
        faces = [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (3, 2, 1, 0)]
    elif w > d:
        verts = [(-w, -d, -drop), (w, -d, -drop), (w, d, -drop), (-w, d, -drop), (-r, 0, rise), (r, 0, rise)]
        faces = [(0, 1, 5, 4), (2, 3, 4, 5), (1, 2, 5), (3, 0, 4), (3, 2, 1, 0)]
    else:
        verts = [(-w, -d, -drop), (w, -d, -drop), (w, d, -drop), (-w, d, -drop), (0, -r, rise), (0, r, rise)]
        faces = [(0, 1, 4), (2, 3, 5), (1, 2, 5, 4), (3, 0, 4, 5), (3, 2, 1, 0)]
    b.mesh(verts, faces, swatch)
    b.box((2 * w, 0.08, 0.1), (0, -d + 0.04, -drop), DARK)  # the eave board at the front


def hip_roof_square(b):
    """A hipped roof over a 4 x 4 m house."""
    hip_roof(b, 4.0, 4.0)


def gable_roof_square(b):
    """A gable roof over a 4 x 4 m house."""
    gable_roof(b, 4.0, 4.0)


def gable_roof_long(b):
    """A gable roof over a 6 x 4 m block."""
    gable_roof(b, 6.0, 4.0)


def _pyramid(b, half, rise, swatch, eave=0.3):
    w = half + eave
    verts = [(-w, -w, 0), (w, -w, 0), (w, w, 0), (-w, w, 0), (0, 0, rise)]
    b.mesh(verts, [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (3, 2, 1, 0)], swatch)


def tower_roof(b):
    """A pyramidal tile roof over a 4 x 4 m tower."""
    _pyramid(b, 2.0, 1.6, TILE)


def lean_to(b):
    """A single-pitch tile roof against a wall, over a porch or a stall row: 2 m deep."""
    run, rise = 2.2, 0.7
    b.box((BAY, math.hypot(run, rise), 0.12), (0, -run / 2, rise / 2), TILE, rot=(-math.degrees(math.atan2(rise, run)), 0, 0))


def barrel_vault(b, length=4.0, radius=2.0, segments=8):
    """A tiled barrel vault along Y over a 4 m wide arm, its arched brick ends showing: the roof of
    a cross-in-square church's arms."""
    verts = []
    for y in (-length / 2, length / 2):
        for k in range(segments + 1):
            t = math.pi * k / segments
            verts.append(((radius + 0.1) * math.cos(t), y, (radius + 0.1) * math.sin(t) * 0.6))
    n = segments + 1
    b.mesh(verts, [(k, n + k, n + k + 1, k + 1) for k in range(segments)], TILE)
    half_disc = [(radius * math.cos(math.pi * k / segments), radius * math.sin(math.pi * k / segments) * 0.6) for k in range(segments + 1)]
    for y in (-length / 2 + WALL / 2, length / 2 - WALL / 2):
        b.prism(half_disc, WALL, (0, y, 0), BRICK)
    b.prism(arch_ring(radius - 0.1, radius + 0.06, 0.0, segments), 0.06, (0, -length / 2 - 0.02, 0), STONE)


# --- drums and domes -----------------------------------------------------------------------------

def drum(b, radius=1.6, height=1.1, windows=6, swatch=BRICK):
    """The twelve-sided drum a dome sits on, a round-arched window in every other face."""
    faces = 2 * windows
    b.cylinder(radius, height, (0, 0, height / 2), swatch, segments=faces, rot=(0, 0, 180 / faces))
    ap = radius * math.cos(math.pi / faces) + 0.02
    for k in range(windows):
        t = 2 * math.pi * k / windows
        with b.at((ap * math.sin(t), -ap * math.cos(t), height * 0.22), math.degrees(t)):
            b.prism(round_arch(0.36, 0.42), 0.05, (0, 0, 0), DARK)
    b.cylinder(radius + 0.1, 0.14, (0, 0, height + 0.07), STONE, segments=faces, rot=(0, 0, 180 / faces))


def cross(b, z=0.0, size=1.0):
    """The gilded cross that crowns a dome: a ball and a cross on a rod."""
    b.ball(0.13 * size, (0, 0, z + 0.13 * size), GOLD)
    b.box((0.07 * size, 0.07 * size, 0.85 * size), (0, 0, z + 0.62 * size), GOLD)
    b.box((0.42 * size, 0.07 * size, 0.07 * size), (0, 0, z + 0.78 * size), GOLD)


def _dome_on_drum(b, swatch):
    drum(b)
    b.dome(1.66, (0, 0, 1.24), swatch, segments=12, rings=3, rise=1.1)
    cross(b, 1.24 + 1.1, 0.8)


def dome_tile(b):
    """A low tile dome on its windowed drum, 3.3 m across, crowned with a cross: a small church's."""
    _dome_on_drum(b, TILE)


def dome_lead(b):
    """The same dome leaded, for the capital's churches."""
    _dome_on_drum(b, LEAD)


def dome_great(b):
    """The great dome of the wonder, 8 m across and shallow, ringed by sixteen windows between
    sixteen buttresses."""
    r, h = 3.8, 0.9
    b.cylinder(r, h, (0, 0, h / 2), BRICK, segments=16, rot=(0, 0, 11.25))
    ap = r * math.cos(math.radians(11.25)) + 0.02
    for k in range(16):
        t = math.radians(22.5 * k)
        with b.at((ap * math.sin(t), -ap * math.cos(t), 0.15), math.degrees(t)):
            b.prism(round_arch(0.5, 0.35), 0.05, (0, 0, 0), DARK)
        u = t + math.radians(11.25)
        b.box((0.22, 0.35, h + 0.1), ((r + 0.05) * math.sin(u), -(r + 0.05) * math.cos(u), (h + 0.1) / 2), STONE, rot=(0, 0, math.degrees(u)))
    b.dome(r + 0.05, (0, 0, h), LEAD, segments=16, rings=3, rise=r * 0.45)
    cross(b, h + r * 0.45, 1.2)


def _half_dome(b, r, rise, swatch, segments=6, rings=3):
    verts, faces = [], []
    for k in range(rings + 1):
        a = (math.pi / 2) * k / rings
        rr, z = r * math.cos(a), rise * math.sin(a)
        for s in range(segments + 1):
            t = math.pi * s / segments
            verts.append((rr * math.cos(t), -rr * math.sin(t), z))
    for k in range(rings):
        for s in range(segments):
            a = k * (segments + 1) + s
            faces.append((a + 1, a, a + segments + 1, a + segments + 2))
    b.mesh(verts, faces, swatch)


def half_dome(b):
    """A leaded half-dome stepping down from a great dome, its open side to +Y against the hall."""
    _half_dome(b, 2.4, 1.6, LEAD)
    b.prism([(-2.4, 0), (2.4, 0), (2.4, 0.3), (-2.4, 0.3)], 0.2, (0, 0.1, -0.3), STONE)


def _half_ring(b, r, z, h, swatch, segments=6):
    verts = []
    for zz in (z, z + h):
        for k in range(segments + 1):
            t = math.pi * k / segments
            verts.append((r * math.cos(t), -r * math.sin(t), zz))
    n = segments + 1
    b.mesh(verts, [(k, n + k, n + k + 1, k + 1) for k in range(segments)], swatch)


def apse(b):
    """A church's apse: a half-round banded wall with three arched windows under a tile half-dome,
    its open side to +Y against the church, 3.6 m across."""
    r = 1.8
    _half_ring(b, r, 0.0, STOREY, BRICK)
    for z, h in BANDS:
        _half_ring(b, r + 0.02, z - h / 2, h, STONE)
    for t in (math.pi / 4, math.pi / 2, 3 * math.pi / 4):
        with b.at(((r + 0.03) * math.cos(t), -(r + 0.03) * math.sin(t), 0.95), math.degrees(math.pi / 2 - t)):
            b.prism(round_arch(0.34, 0.75), 0.05, (0, 0, 0), DARK)
    with b.at((0, 0, STOREY)):
        _half_dome(b, r + 0.15, 1.3, TILE)


def narthex(b):
    """A narthex: three arcade bays before a church's door under a lean-to tile roof, 6 m wide and
    2 m deep, its back to +Y against the church."""
    for x in (-2.0, 0.0, 2.0):
        with b.at((x, 0, 0)):
            arcade(b)
    for x in (-3.0 - 0.2, 3.0 + 0.2):
        b.box((0.4, 2.2, STOREY + 0.4), (x, 0.9, (STOREY + 0.4) / 2), BRICK)
    b.box((6.9, 2.6, 0.12), (0, 0.95, STOREY + 0.6), TILE, rot=(12, 0, 0))


# --- defences --------------------------------------------------------------------------------------

def land_wall(b):
    """A bay of the land walls: pale stone with brick courses every metre and a half, its walk
    behind square merlons, 6 m high, 2 m."""
    b.box((BAY, 1.6, 5.6), (0, 0, 2.8), STONE)
    for z in (0.9, 2.3, 3.7, 5.1):
        b.box((BAY + 0.02, 1.64, 0.4), (0, 0, z), BRICK)
    for x in (-0.5, 0.5):
        b.box((0.6, 0.4, 0.8), (x, -0.6, 6.0), STONE)


def outer_wall(b):
    """The lower outer wall before the land walls, 3.2 m high, 2 m."""
    b.box((BAY, 1.0, 2.8), (0, 0, 1.4), STONE)
    for z in (0.9, 2.2):
        b.box((BAY + 0.02, 1.04, 0.35), (0, 0, z), BRICK)
    for x in (-0.5, 0.5):
        b.box((0.6, 0.3, 0.6), (x, -0.35, 3.1), STONE)


def tower_square(b):
    """A square wall tower, 4 m across and 9 m high, banded, crenellated, the owner's hanging on its
    front."""
    b.box((4.0, 4.0, 8.4), (0, 0, 4.2), STONE)
    for z in (0.9, 2.3, 3.7, 5.1, 6.5, 7.9):
        b.box((4.04, 4.04, 0.4), (0, 0, z), BRICK)
    for side in range(4):
        with b.at((0, 0, 0), 90 * side):
            for x in (-1.5, 0.0, 1.5):
                b.box((0.6, 0.4, 0.8), (x, -1.8, 8.8), STONE)
            with b.at((0, -2.04, 6.0)):
                b.prism(round_arch(0.4, 0.6), 0.05, (0, -0.01, 0), DARK)
    b.box((1.3, 0.05, 2.2), (0, -2.06, 3.6), PLAYER)


def tower_octagonal(b):
    """An eight-sided wall tower, 4.4 m across and 9 m high, banded and crenellated."""
    b.cylinder(2.2, 8.4, (0, 0, 4.2), STONE, segments=8, rot=(0, 0, 22.5))
    for z in (0.9, 2.3, 3.7, 5.1, 6.5, 7.9):
        b.cylinder(2.23, 0.4, (0, 0, z), BRICK, segments=8, rot=(0, 0, 22.5), caps=False)
    ap = 2.2 * math.cos(math.radians(22.5))
    for k in range(8):
        t = math.radians(45 * k)
        b.box((0.6, 0.4, 0.8), ((ap - 0.2) * math.sin(t), -(ap - 0.2) * math.cos(t), 8.8), STONE, rot=(0, 0, 45 * k))
    with b.at((0, -ap - 0.02, 6.0)):
        b.prism(round_arch(0.4, 0.6), 0.05, (0, -0.01, 0), DARK)


def gate(b):
    """The great gate: a deep round arch through a banded block, a marble frame, gilded doors, the
    owner's hanging over it, 6 m wide."""
    r, spring, top = 1.3, 3.0, 7.0
    arc = [(r * math.cos(math.pi * k / 8), spring + r * math.sin(math.pi * k / 8)) for k in range(8, -1, -1)]
    b.prism([(-3, 0), (-r, 0), (-r, spring)] + arc[1:-1] + [(r, spring), (r, 0), (3, 0), (3, top), (-3, top)], 2.4, (0, 0, 0), STONE)
    for x in (-2.15, 2.15):
        for z in (0.9, 2.3):
            b.box((1.72, 2.44, 0.4), (x, 0, z), BRICK)
    for z in (4.9, 6.3):
        b.box((6.04, 2.44, 0.4), (0, 0, z), BRICK)
    b.prism(arch_ring(r, r + 0.3, spring, 8), 0.08, (0, -1.24, 0), MARBLE)
    b.prism(round_arch(2 * r, spring, 8), 0.1, (0, 0.3, 0), GOLD)
    for x in (-2.4, -0.8, 0.8, 2.4):
        b.box((0.7, 0.45, 0.8), (x, -1.0, top + 0.4), STONE)
    b.box((1.2, 0.05, 1.1), (0, -1.24, 5.6), PLAYER)


def watchtower(b):
    """An early stone tower under a pyramidal tile roof, 3.2 m across and 8 m high."""
    b.box((3.2, 3.2, 6.6), (0, 0, 3.3), SAND)
    for z in (1.6, 3.4, 5.2):
        b.box((3.24, 3.24, 0.3), (0, 0, z), BRICK)
    with b.at((0, -1.63, 4.0)):
        b.prism(round_arch(0.45, 0.7), 0.05, (0, -0.01, 0), DARK)
    with b.at((0, 0, 6.6)):
        _pyramid(b, 1.6, 1.4, TILE)


# --- columns, water and civic pieces -------------------------------------------------------------

def honorific_column(b):
    """An emperor's column: a porphyry shaft bound with gilded laurel bands on a marble pedestal,
    a gilded cross on top, 12 m."""
    b.box((2.0, 2.0, 0.4), (0, 0, 0.2), MARBLE)
    b.box((1.6, 1.6, 1.8), (0, 0, 1.3), MARBLE)
    b.box((1.7, 1.7, 0.2), (0, 0, 2.3), STONE)
    b.cylinder(0.45, 8.4, (0, 0, 6.6), PORPHYRY, segments=8)
    for z in (4.0, 6.4, 8.8):
        b.cylinder(0.48, 0.18, (0, 0, z), GOLD, segments=8, caps=False)
    b.cylinder(0.8, 0.5, (0, 0, 11.05), MARBLE, segments=4, top=0.45, rot=(180, 0, 45))
    cross(b, 11.3, 1.0)


def phiale(b):
    """A *phiale*: a round marble basin with a gilded pine cone spouting in its middle."""
    b.cylinder(1.3, 0.6, (0, 0, 0.3), MARBLE, segments=10)
    b.cylinder(1.1, 0.06, (0, 0, 0.6), WATER, segments=10)
    b.cylinder(0.14, 0.9, (0, 0, 0.95), MARBLE, segments=6)
    b.cylinder(0.24, 0.5, (0, 0, 1.6), GOLD, segments=6, top=0.04)


def well_head(b):
    """A marble well-head with an iron cover."""
    b.cylinder(0.6, 0.8, (0, 0, 0.4), MARBLE, segments=8)
    b.cylinder(0.45, 0.06, (0, 0, 0.82), IRON, segments=8)


def market_stall(b):
    """A market stall: a timber counter under a striped canopy in the owner's colour, 2 m."""
    b.box((1.8, 0.8, 0.9), (0, 0, 0.45), WOOD)
    for x in (-0.85, 0.85):
        for y in (-0.35, 0.35):
            b.cylinder(0.04, 2.1, (x, y, 1.05), DARK, segments=4)
    b.box((2.1, 1.2, 0.06), (0, 0, 2.1), PLAYER, rot=(-8, 0, 0))
    for x in (-0.7, 0.0, 0.7):
        b.box((0.25, 1.22, 0.02), (x, 0, 2.14), STONE, rot=(-8, 0, 0))
    b.cylinder(0.12, 0.6, (-0.5, -0.05, 1.02), PURPLE, segments=6, rot=(0, 90, 0))  # a bolt of cloth
    for x in (0.3, 0.6):
        b.cylinder(0.12, 0.3, (x, -0.05, 1.05), TILE, segments=6, top=0.06)  # oil jars


def awning(b):
    """A striped cloth awning in the owner's colour over a door or a stall, 2 m."""
    b.box((BAY, 1.1, 0.06), (0, -0.55, 0), PLAYER, rot=(-18, 0, 0))
    for x in (-0.6, 0.0, 0.6):
        b.box((0.22, 1.12, 0.02), (x, -0.55, 0.04), STONE, rot=(-18, 0, 0))
    for x in (-BAY / 2 + 0.05, BAY / 2 - 0.05):
        b.cylinder(0.03, 1.2, (x, -1.05, -0.6), DARK, segments=4)


def banner_pole(b):
    """A *labarum*: a cloth in the owner's colour hanging from a gilded crossbar, a cross on top."""
    b.cylinder(0.06, 5.4, (0, 0, 2.7), DARK, segments=5)
    b.box((1.3, 0.08, 0.08), (0, -0.06, 4.95), GOLD)
    b.prism([(-0.55, -1.4), (0, -1.1), (0.55, -1.4), (0.55, 0), (-0.55, 0)], 0.04, (0, -0.1, 4.9), PLAYER)
    cross(b, 5.4, 0.5)


# --- trees and props -------------------------------------------------------------------------------

def olive_tree(b):
    """An olive: a crooked grey trunk under low silver-green crowns."""
    b.cylinder(0.22, 1.7, (0, 0, 0.85), DARK, segments=6, top=0.14)
    for (x, y, z), turn in (((0.35, 0.0, 1.9), 30), ((-0.35, 0.05, 1.85), -30)):
        b.cylinder(0.1, 0.9, (x, y, z), DARK, segments=5, rot=(0, turn, 0))
    for (x, y, z), r in (((0.0, 0.1, 2.85), 0.95), ((0.9, -0.1, 2.45), 0.75), ((-0.9, 0.0, 2.4), 0.75)):
        with b.at((x, y, z), 0, (1, 1, 0.65)):
            b.ball(r, (0, 0, 0), OLIVE)


def cypress(b):
    """A cypress: a tall dark flame."""
    b.cylinder(0.12, 0.8, (0, 0, 0.4), DARK, segments=5)
    b.cylinder(0.75, 3.0, (0, 0, 2.1), CYPRESS, segments=7, top=0.55)
    b.cylinder(0.55, 2.8, (0, 0, 5.0), CYPRESS, segments=7, top=0.02)


def vine_row(b):
    """A row of vines on posts and a wire, grapes hanging, 2 m."""
    for x in (-0.95, 0.95):
        b.box((0.1, 0.1, 1.4), (x, 0, 0.7), WOOD)
    b.box((BAY, 0.03, 0.03), (0, 0, 1.25), IRON)
    b.box((1.8, 0.45, 0.6), (0, 0, 1.05), LEAF)
    for x in (-0.5, 0.1, 0.6):
        b.box((0.14, 0.14, 0.2), (x, -0.24, 0.75), GRAPES)


def _amphora(b, at):
    with b.at(at):
        b.cylinder(0.05, 0.3, (0, 0, 0.15), TILE, segments=8, top=0.24)
        b.cylinder(0.24, 0.35, (0, 0, 0.475), TILE, segments=8, top=0.08)
        b.cylinder(0.07, 0.2, (0, 0, 0.75), TILE, segments=6)


def amphorae(b):
    """Amphorae stood together by a crate."""
    for at in ((-0.5, 0, 0), (0.0, 0.1, 0), (0.5, -0.05, 0), (-0.25, 0.5, 0)):
        _amphora(b, at)
    b.box((0.7, 0.6, 0.5), (0.4, 0.6, 0.25), WOOD)


def cart(b):
    """A two-wheeled cart loaded with amphorae, its shafts to -Y."""
    b.box((1.2, 2.0, 0.15), (0, 0, 0.75), WOOD)
    for x in (-0.58, 0.58):
        b.box((0.06, 2.0, 0.35), (x, 0, 0.98), WOOD)
        b.cylinder(0.55, 0.1, (x * 1.18, 0.2, 0.53), DARK, segments=10, rot=(0, 90, 0))
        b.box((0.08, 1.6, 0.08), (x * 0.6, -1.6, 0.6), DARK, rot=(-8, 0, 0))
    for x in (-0.3, 0.3):
        _amphora(b, (x, 0.3, 0.82))


#: Every piece by name, in sheet order.
PIECES = {
    f.__name__: f
    for f in (
        wall, wall_window, wall_door, wall_plain, wall_plain_window, wall_plain_door, wall_trifora,
        wall_blind_arch, wall_ashlar, wall_corner, cornice,
        column, arcade, balcony, stairs, gable_roof_square, gable_roof_long, hip_roof_square, tower_roof, lean_to,
        barrel_vault, drum, dome_tile, dome_lead, dome_great, half_dome, apse, narthex, cross,
        land_wall, outer_wall, tower_square, tower_octagonal, gate, watchtower,
        honorific_column, phiale, well_head, market_stall, awning, banner_pole,
        olive_tree, cypress, vine_row, amphorae, cart,
    )
}


def build(name: str):
    """One piece as its own object, sampling the Byzantine atlas."""
    b = Builder(NATION)
    PIECES[name](b)
    return b.to_object(f"byzantine_{name}")


def main():
    import sheet

    args = sov.args()
    out = Path(args[0]) if args else sov.REPO / "docs/art/byzantine-kit.png"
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
    sov.save(sov.REPO / "assets/source/kits/byzantine.blend")
    print(f"kit: {len(objs)} pieces" + (f"; over budget: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
