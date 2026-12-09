"""Blockouts of the 13 common units: primitive shapes at game scale, for silhouette tests and as
the starting volume of every real model.

Blender is Z-up; a unit stands on the origin facing -Y (south, toward the game camera), so its
left is +X and its right -X, as the rigs' .L/.R bones (rigs.py): weapons in the right hand (-X),
shields and bows in the left (+X). Every part is either a palette swatch (UVs at that swatch's
atlas cell) or the player-colour slot.

A part built inside `with b.bone("thigh.L"):` follows that bone of the shared skeleton when the
model is skinned (a vertex group of that name, weight 1): blockouts are rigid parts, so each part
follows one bone whole. Parts built outside any `bone` belong to no bone. Inside
`with b.prefixed("rider."):` bone names get the prefix: a rider's body on the mounted skeleton.

    from blockout import build_unit, UNITS
    obj = build_unit("militia")
"""

import contextlib
import math
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Callable

sys.path.insert(0, str(Path(__file__).parent))
import bmesh  # noqa: E402
import bpy  # noqa: E402
from mathutils import Euler, Matrix, Vector  # noqa: E402

import atlas  # noqa: E402
import sov  # noqa: E402

#: The swatch name standing for "the owner's colour".
PLAYER = "player"


class Builder:
    """Accumulates parts into one bmesh, each face tagged with its material and atlas cell."""

    def __init__(self, nation: str | None = None):
        self.bm = bmesh.new()
        self.uv = self.bm.loops.layers.uv.new("UVMap")
        self.deform = self.bm.verts.layers.deform.verify()
        #: Whose atlas the faces sample: the shared one, or a nation's (its own swatches as well).
        self.nation = nation
        self.cells = atlas.swatch_cells(nation)
        #: Vertex group names, by index, in the order first used.
        self.groups: list[str] = []
        self._bone: str | None = None
        self._prefix = ""
        #: Where the parts being built go: a kit piece built at its own origin, placed by `at`.
        self._frame = Matrix.Identity(4)

    @contextlib.contextmanager
    def at(self, loc=(0.0, 0.0, 0.0), turn=0.0, scale=(1.0, 1.0, 1.0)):
        """The parts built inside are moved to `loc`, turned `turn` degrees about Z and scaled by
        `scale` in their own axes (nesting composes): how a building places kit pieces — a wall bay
        stretched or narrowed to the wall it is part of."""
        outer = self._frame
        self._frame = outer @ Matrix.LocRotScale(Vector(loc), Euler((0, 0, math.radians(turn))).to_quaternion(), Vector(scale))
        try:
            yield
        finally:
            self._frame = outer

    @contextlib.contextmanager
    def prefixed(self, prefix: str):
        """Bones named inside get `prefix` (a rider's, `rider.`)."""
        outer, self._prefix = self._prefix, prefix
        try:
            yield
        finally:
            self._prefix = outer

    @contextlib.contextmanager
    def bone(self, name: str):
        """The parts built inside follow bone `name`."""
        outer, self._bone = self._bone, self._prefix + name
        try:
            yield
        finally:
            self._bone = outer

    def _finish(self, verts, swatch):
        if self._bone is not None:
            if self._bone not in self.groups:
                self.groups.append(self._bone)
            group = self.groups.index(self._bone)
            for v in verts:
                v[self.deform][group] = 1.0
        faces = {f for v in verts for f in v.link_faces}
        if swatch == PLAYER:
            slot, uv = 1, (0.5, 0.5)
        else:
            if swatch not in self.cells:
                raise SystemExit(f"blockout.py: swatch '{swatch}' is not in palette.ron")
            slot, uv = 0, atlas.cell_uv(self.cells[swatch])
        for face in faces:
            face.material_index = slot
            for loop in face.loops:
                loop[self.uv].uv = uv

    @staticmethod
    def _matrix(loc, rot, scale=(1, 1, 1)):
        return Matrix.LocRotScale(Vector(loc), Euler([math.radians(a) for a in rot]).to_quaternion(), Vector(scale))

    def box(self, size, loc, swatch, rot=(0, 0, 0)):
        verts = bmesh.ops.create_cube(self.bm, size=1.0, matrix=self._frame @ self._matrix(loc, rot, size))["verts"]
        self._finish(verts, swatch)

    def cylinder(self, radius, depth, loc, swatch, rot=(0, 0, 0), segments=6, top=None, caps=True):
        """A prism or a frustum (`top` radius); `depth` along its local Z. Without `caps`, an open
        tube: a band round something whose ends nobody sees."""
        verts = bmesh.ops.create_cone(
            self.bm, cap_ends=caps, segments=segments, radius1=radius, radius2=radius if top is None else top,
            depth=depth, matrix=self._frame @ self._matrix(loc, rot),
        )["verts"]
        self._finish(verts, swatch)

    def ball(self, radius, loc, swatch):
        verts = bmesh.ops.create_icosphere(self.bm, subdivisions=1, radius=radius, matrix=self._frame @ self._matrix(loc, (0, 0, 0)))["verts"]
        self._finish(verts, swatch)

    def mesh(self, verts, faces, swatch):
        """Faces over `verts` (local points; each face a tuple of indices, counter-clockwise seen
        from outside)."""
        made = [self.bm.verts.new(self._frame @ Vector(v)) for v in verts]
        for f in faces:
            self.bm.faces.new([made[i] for i in f])
        self._finish(made, swatch)

    def prism(self, outline, depth, loc, swatch, turn=0.0):
        """A flat shape drawn in X (across) and Z (up) — an arch, a bracket, a crenellation —
        thickened `depth` along Y, centred on `loc`, turned `turn` degrees about Z. `outline` is
        counter-clockwise seen from -Y (the front)."""
        m = Matrix.LocRotScale(Vector(loc), Euler((0, 0, math.radians(turn))).to_quaternion(), None)
        n = len(outline)
        verts = [m @ Vector((x, y, z)) for y in (-depth / 2, depth / 2) for (x, z) in outline]
        faces = [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))]
        faces += [(i, n + i, n + (i + 1) % n, (i + 1) % n) for i in range(n)]
        # The front (-Y) face as drawn is counter-clockwise from -Y, so it already faces out.
        self.mesh(verts, faces, swatch)

    def dome(self, radius, loc, swatch, segments=8, rings=3, rise=None, lantern=0.0):
        """A dome on a circle of `radius` at `loc`: `rings` bands up to its crown, `rise` high (a
        hemisphere when None). `lantern` > 0 leaves a flat top of that radius for a finial."""
        rise = radius if rise is None else rise
        verts, faces = [], []
        for r in range(rings + 1):
            a = (math.pi / 2) * r / rings
            rr = max(radius * math.cos(a), lantern) if r < rings else lantern
            z = rise * math.sin(a)
            for s in range(segments):
                t = 2 * math.pi * (s + 0.5) / segments
                verts.append((loc[0] + rr * math.cos(t), loc[1] + rr * math.sin(t), loc[2] + z))
        for r in range(rings):
            for s in range(segments):
                a, b = r * segments + s, r * segments + (s + 1) % segments
                faces.append((a, b, b + segments, a + segments))
        if lantern > 0:
            faces.append(tuple(rings * segments + s for s in range(segments)))
        else:
            verts.append((loc[0], loc[1], loc[2] + rise))
            top = len(verts) - 1
            faces = faces[:-segments] if rings > 0 else faces
            for s in range(segments):
                a, b = (rings - 1) * segments + s, (rings - 1) * segments + (s + 1) % segments
                faces.append((a, b, top))
        self.mesh(verts, faces, swatch)

    def to_object(self, name):
        mesh = bpy.data.meshes.new(name)
        self.bm.normal_update()
        self.bm.to_mesh(mesh)
        self.bm.free()
        mesh.materials.append(atlas_material(self.nation))
        mesh.materials.append(player_material())
        obj = bpy.data.objects.new(name, mesh)
        for group in self.groups:
            obj.vertex_groups.new(name=group)
        bpy.context.scene.collection.objects.link(obj)
        return obj


def atlas_material(nation: str | None = None):
    """The one `atlas` material, sampling the shared atlas or `nation`'s (one file holds one): an
    existing one — the template's — is pointed at the atlas asked for."""
    mat = bpy.data.materials.get(sov.ATLAS_MATERIAL)
    if mat:
        for node in mat.node_tree.nodes if mat.node_tree else []:
            if node.type == "TEX_IMAGE":
                node.image = bpy.data.images.load(str(atlas.out(nation)), check_existing=True)
        return mat
    mat = bpy.data.materials.new(sov.ATLAS_MATERIAL)
    mat.use_nodes = True
    nodes = mat.node_tree.nodes
    tex = nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(str(atlas.out(nation)), check_existing=True)
    tex.interpolation = "Closest"
    bsdf = nodes.get("Principled BSDF")
    bsdf.inputs["Roughness"].default_value = 0.85
    mat.node_tree.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    return mat


def player_material():
    """White here; the game tints it with the owner's colour."""
    return bpy.data.materials.get(sov.PLAYER_MATERIAL) or sov.material(sov.PLAYER_MATERIAL, (1.0, 1.0, 1.0), roughness=0.7)


# --- dress: what a nation puts on the common bodies -------------------------------------------------

def _cone_cap(b: Builder, z, size, swatch):
    radius, height, top = size
    b.cylinder(radius, height, (0, 0, z), swatch, top=top)


def _plate_shield(b: Builder, loc, size):
    b.box(size, loc, PLAYER)


def _plume(b: Builder, loc):
    b.box((0.06, 0.4, 0.3), loc, PLAYER)


def _nothing(*_args):
    pass


def _square_banner(b: Builder, x, top):
    b.box((0.9, 0.04, 0.6), (x - 0.47, 0, top - 0.4), PLAYER)


def _shako(b: Builder, z, mounted):
    # On foot a shako with a brass plate, its peak and a pompom; mounted a brass helmet under a
    # black horsehair crest.
    if mounted:
        b.cylinder(0.21, 0.26, (0, 0, z + 0.07), "gold_trim", segments=8, top=0.16)
        b.box((0.07, 0.48, 0.14), (0, 0.04, z + 0.25), "dark_timber")  # its crest
        return
    b.cylinder(0.19, 0.34, (0, 0.01, z + 0.1), "dark_timber", segments=8, top=0.22)
    b.box((0.13, 0.04, 0.13), (0, -0.2, z + 0.1), "gold_trim")  # its plate
    b.box((0.3, 0.16, 0.03), (0, -0.2, z - 0.06), "dark_timber", rot=(-15, 0, 0))  # its peak
    b.ball(0.06, (0, -0.06, z + 0.33), "whitewash")  # its pompom


def _coat_tails(b: Builder, z):
    b.box((0.44, 0.24, 0.34), (0, 0.02, z + 0.86), PLAYER)


def _cleric(b: Builder):
    # A gilded stole down the priest's front and a gilded ball on his staff; his head bare.
    with b.bone("spine"):
        b.box((0.14, 0.05, 0.8), (0, -0.15, 1.4), "gold_trim")
    with b.bone("upper_arm.R"):
        b.ball(0.1, (-0.38, 0, 2.6), "gold_trim")


@dataclass(frozen=True)
class Dress:
    """What a nation's units wear over the shared bodies (design document: nation variants of the
    common units — headgear, shield, cloth). Each is called inside the bone it rides on, at the
    place the common model puts it, so a nation changes the look and never the skeleton.

    `cap(b, z, size, swatch)`: soft headgear (a worker's hood, an archer's); `helmet(b, z, size)`:
    a soldier's, on foot or mounted (`size` = the common cone's radius, height, top radius);
    `bare(b, z)`: on a head the common model leaves bare; `shield(b, loc, size)`: a shield on the
    left arm, `size` the common plate's; `plume(b, loc)`; `robe(b, z)`: cloth below the tunic of a
    figure standing on its feet, built in the `hips` bone; `banner(b, x, top)`: what a standard
    bearer carries on a pole at `x` whose top is at `top`, facing the way he faces (±Y);
    `uniform(b, z, mounted)`: the Industrial Age soldier's headgear, on foot or mounted;
    `tails(b, z)`: what hangs below his coat on foot, built in the `hips` bone; `cleric(b)`: the
    priest's headgear, what he wears over his robe and the head of his staff, each in the bone it
    rides on (the staff, in `upper_arm.R`, stands at x -0.38 with its top at z 2.6); `belt`: the
    swatch of belts and sashes."""
    cap: Callable = _cone_cap
    helmet: Callable = lambda b, z, size: _cone_cap(b, z, size, "steel")  # noqa: E731
    bare: Callable = _nothing
    shield: Callable = _plate_shield
    plume: Callable = _plume
    robe: Callable = _nothing
    banner: Callable = _square_banner
    uniform: Callable = _shako
    tails: Callable = _coat_tails
    cleric: Callable = _cleric
    belt: str = "dark_timber"
    #: The atlas the dressed model samples: a nation's own swatches are only in its atlas.
    nation: str | None = None


#: Everyone's dress until a nation has its own (`units_<nation>.py`).
COMMON = Dress()


# --- bodies ---------------------------------------------------------------------------------------

def human(b: Builder, tunic=PLAYER, legs="dark_timber", head="skin", z=0.0, seated=False, d: Dress = COMMON):
    """A 2.3 m figure (1.3x real scale), joints as rigs.HUMAN. Seated riders lose their legs."""
    if not seated:
        with b.bone("hips"):
            d.robe(b, z)
        for x, side in ((-0.11, "R"), (0.11, "L")):
            with b.bone(f"thigh.{side}"):
                b.box((0.16, 0.16, 1.0), (x, 0, z + 0.5), legs)
    with b.bone("spine"):
        b.box((0.46, 0.26, 0.8), (0, 0, z + 1.4), tunic)
    for x, side in ((-0.31, "R"), (0.31, "L")):
        with b.bone(f"upper_arm.{side}"):
            b.box((0.12, 0.12, 0.72), (x, 0, z + 1.4), tunic)
    with b.bone("head"):
        b.ball(0.19, (0, 0, z + 2.09), head)  # crown at 2.28 m


def horse(b: Builder, coat="horse_bay"):
    """A horse at 1.3x scale: withers about 1.95 m. Each leg is one part, turning at the hip or
    shoulder (rigs.HORSE `*_upper`)."""
    with b.bone("spine"):
        b.box((0.62, 1.1, 0.5), (0, 0.1, 1.7), PLAYER)  # blanket over the back and flanks
        b.box((0.55, 1.9, 0.75), (0, 0.05, 1.55), coat)
    for x, side in ((-0.18, "R"), (0.18, "L")):
        for y, leg in ((-0.68, "front"), (0.72, "hind")):
            with b.bone(f"{leg}_upper.{side}"):
                b.box((0.14, 0.14, 1.2), (x, y, 0.6), coat)
    with b.bone("neck"):
        b.box((0.3, 0.35, 0.9), (0, -0.98, 2.0), coat, rot=(35, 0, 0))
    with b.bone("head"):
        b.box((0.25, 0.6, 0.28), (0, -1.38, 2.32), coat)
    with b.bone("tail"):
        b.box((0.1, 0.12, 0.7), (0, 1.05, 1.45), "dark_timber", rot=(25, 0, 0))


def rider(b: Builder, tunic=PLAYER, helmet=None, d: Dress = COMMON):
    """A seated figure on a horse's back; on the mounted skeleton its bones are `rider.*`. With
    `helmet` (a swatch), a helmet of the dress; without, the dress's bare head."""
    with b.prefixed("rider."):
        human(b, tunic=tunic, z=sov.RIDER_LIFT, seated=True, d=d)
        with b.bone("hips"):  # the legs astride, thigh and shin each one box
            for x in (-0.3, 0.3):
                b.box((0.15, 0.4, 0.15), (x, -0.15, 2.0), "dark_timber")
                b.box((0.15, 0.15, 0.6), (x, -0.3, 1.75), "dark_timber")
        with b.bone("head"):
            if helmet == "steel":
                d.helmet(b, 3.15, (0.22, 0.3, 0.05))
            elif helmet:
                _cone_cap(b, 3.15, (0.22, 0.3, 0.05), helmet)
            else:
                d.bare(b, 3.15)



def wheel(b: Builder, radius, loc, swatch="raw_wood"):
    b.cylinder(radius, 0.12, loc, swatch, rot=(0, 90, 0), segments=8)


# --- the 13 common units --------------------------------------------------------------------------

def villager(b, d: Dress = COMMON):
    human(b, tunic=PLAYER, legs="plaster", d=d)
    with b.bone("head"):
        d.cap(b, 2.2, (0.24, 0.25, 0.06), PLAYER)  # hood
    with b.bone("hips"):
        b.box((0.48, 0.28, 0.12), (0, 0, 1.0), d.belt)  # belt
    with b.bone("upper_arm.R"):  # the axe is held in the right arm, rigid with it
        b.box((0.05, 0.05, 1.0), (-0.38, 0.05, 1.35), "raw_wood", rot=(0, -20, 0))  # axe haft
        b.box((0.05, 0.28, 0.2), (-0.55, 0.05, 1.8), "steel")  # axe head


def scout(b, d: Dress = COMMON):
    horse(b, coat="horse_grey")
    rider(b, tunic=PLAYER, d=d)
    with b.bone("rider.spine"):  # worn on the rider's back and at the side
        b.box((0.5, 0.06, 0.8), (0, 0.22, 2.4), PLAYER)  # cloak
        b.cylinder(0.06, 0.35, (-0.35, -0.1, 2.5), "gold_trim", rot=(90, 0, 0), top=0.02)  # horn


def militia(b, d: Dress = COMMON, bare=True):
    human(b, d=d)
    if bare:
        with b.bone("head"):
            d.bare(b, 2.2)
    with b.bone("upper_arm.R"):  # the spear, rigid with the right arm
        b.cylinder(0.03, 3.2, (-0.38, -0.05, 1.7), "raw_wood")
        b.cylinder(0.07, 0.3, (-0.38, -0.05, 3.45), "steel", top=0.0)


def ox_cart(b):
    """An ox before a two-wheeled cart, 1.3x scale: the ox on the horse skeleton (bulkier, shorter in
    the leg, horned), the cart rigid with its back. The load is the view's (cargo_* props)."""
    # Shifted so its pivot is the middle of what touches the ground: hooves and wheels.
    with b.at((0, -0.86, 0)):
        with b.bone("spine"):
            b.box((0.75, 1.7, 0.85), (0, 0.05, 1.25), "deer_coat")  # the ox's body
            b.box((0.82, 1.0, 0.5), (0, 0.1, 1.5), PLAYER)  # a blanket over its back
            b.box((0.9, 0.12, 0.12), (0, -0.6, 1.75), "dark_timber")  # the yoke
            # The cart behind it: two shafts, a bed, two wheels, a painted board.
            for x in (-0.35, 0.35):
                b.box((0.08, 1.6, 0.08), (x, 1.3, 1.0), "raw_wood")
            b.box((1.3, 1.4, 0.12), (0, 2.4, 0.95), "raw_wood")
            for x in (-0.65, 0.65):
                b.box((0.08, 1.4, 0.45), (x, 2.4, 1.2), PLAYER)  # painted sides
                b.cylinder(0.5, 0.1, (x * 1.1, 2.4, 0.5), "dark_timber", rot=(0, 90, 0), segments=8)
            b.box((1.3, 0.06, 0.35), (0, 3.1, 1.15), PLAYER)
        for x, side in ((-0.2, "R"), (0.2, "L")):
            for y, leg in ((-0.6, "front"), (0.65, "hind")):
                with b.bone(f"{leg}_upper.{side}"):
                    b.box((0.16, 0.16, 0.85), (x, y, 0.42), "deer_coat")
        with b.bone("neck"):
            b.box((0.4, 0.45, 0.5), (0, -0.95, 1.45), "deer_coat", rot=(20, 0, 0))
        with b.bone("head"):
            b.box((0.32, 0.5, 0.35), (0, -1.25, 1.35), "deer_coat")
            for side in (-1, 1):
                b.box((0.35, 0.06, 0.06), (side * 0.3, -1.15, 1.6), "felt", rot=(0, side * -25, 0))  # horns
        with b.bone("tail"):
            b.box((0.06, 0.08, 0.6), (0, 0.85, 1.25), "dark_timber", rot=(15, 0, 0))


# --- the upgrade lines: each tier the one below, better armed --------------------------------------

def spearman(b, d: Dress = COMMON):
    militia(b, d, bare=False)
    with b.bone("head"):
        d.helmet(b, 2.2, (0.22, 0.3, 0.06))  # an iron cap


def pikeman(b, d: Dress = COMMON):
    human(b, d=d)
    with b.bone("head"):
        d.helmet(b, 2.2, (0.24, 0.32, 0.04))
    with b.bone("chest"):
        b.box((0.62, 0.36, 0.5), (0, 0, 1.55), "steel")  # a breastplate
    with b.bone("upper_arm.R"):  # a pike, a metre longer than the spear
        b.cylinder(0.03, 4.2, (-0.38, -0.05, 2.2), "raw_wood")
        b.cylinder(0.08, 0.35, (-0.38, -0.05, 4.45), "steel", top=0.0)


def long_swordsman(b, d: Dress = COMMON):
    swordsman(b, d)
    with b.bone("head"):
        d.plume(b, (0, 0.02, 2.45))
    with b.bone("chest"):
        b.box((0.62, 0.36, 0.5), (0, 0, 1.55), "steel")


def crossbowman(b, d: Dress = COMMON):
    human(b, tunic=PLAYER, d=d)
    with b.bone("head"):
        d.helmet(b, 2.2, (0.22, 0.28, 0.06))
    with b.bone("hand.L"):  # the crossbow held out in front, its bow across
        b.box((0.08, 0.7, 0.08), (0.3, -0.35, 1.1), "dark_timber")
        b.box((0.7, 0.06, 0.06), (0.3, -0.65, 1.1), "steel")
    with b.bone("spine"):
        b.cylinder(0.1, 0.6, (0.12, 0.2, 1.5), "dark_timber", rot=(-15, 0, 0))  # bolt case


def cavalry_company(b, d: Dress = COMMON):
    light_cavalry(b, d)
    with b.bone("rider.chest"):
        b.box((0.62, 0.36, 0.5), (0, 0, 1.55 + sov.RIDER_LIFT), "steel")  # mail
    with b.bone("neck"):
        b.box((0.34, 0.4, 0.5), (0, -1.0, 2.05), "steel", rot=(35, 0, 0))  # the horse's crinet


# --- the Sovereignty Age's tier of the lines (design document, section 5): the tier below with
# more steel, and something of its own to tell it apart at a glance.

def halberdier(b, d: Dress = COMMON):
    human(b, d=d)
    with b.bone("head"):
        d.helmet(b, 2.2, (0.24, 0.32, 0.04))
    with b.bone("chest"):
        b.box((0.62, 0.36, 0.5), (0, 0, 1.55), "steel")  # a breastplate
    with b.bone("upper_arm.R"):  # the halberd: shorter than the pike, an axe blade and a spike
        b.cylinder(0.035, 3.0, (-0.38, -0.05, 1.9), "raw_wood")
        b.box((0.05, 0.4, 0.32), (-0.38, -0.25, 3.15), "steel")
        b.cylinder(0.06, 0.35, (-0.38, -0.05, 3.57), "steel", top=0.0)


def guard(b, d: Dress = COMMON):
    long_swordsman(b, d)
    with b.bone("chest"):
        for x in (-0.4, 0.4):  # pauldrons
            b.box((0.24, 0.42, 0.14), (x, 0, 1.82), "steel")
        b.box((0.4, 0.04, 0.62), (0, -0.2, 1.3), PLAYER)  # a tabard over the plate


def heavy_crossbowman(b, d: Dress = COMMON):
    crossbowman(b, d)
    with b.bone("chest"):
        b.box((0.62, 0.36, 0.5), (0, 0, 1.55), "steel")
    with b.bone("spine"):
        b.box((0.7, 0.06, 1.0), (0, 0.36, 1.3), PLAYER)  # a pavise slung on the back
    with b.bone("hand.L"):
        b.box((0.14, 0.14, 0.14), (0.3, -0.02, 1.1), "iron")  # the crank


def elite_light_cavalry(b, d: Dress = COMMON):
    cavalry_company(b, d)
    with b.bone("rider.head"):
        d.plume(b, (0, 0.02, 3.4))
    with b.bone("rider.spine"):  # a pennon on a short pole at the rider's back
        b.cylinder(0.025, 1.0, (0, 0.3, 3.4), "raw_wood")
        b.box((0.04, 0.45, 0.3), (0, 0.52, 3.75), PLAYER)


def armoured_cavalry(b, d: Dress = COMMON):
    heavy_cavalry(b, d)
    with b.bone("neck"):
        b.box((0.36, 0.42, 0.95), (0, -0.98, 2.02), "steel", rot=(35, 0, 0))  # crinet
    with b.bone("head"):
        b.box((0.3, 0.5, 0.2), (0, -1.38, 2.45), "steel")  # chanfron
    with b.bone("rider.head"):
        d.plume(b, (0, 0.02, 3.4))


def standard_bearer(b, d: Dress = COMMON):
    human(b, d=d)
    with b.bone("head"):
        d.bare(b, 2.2)
    with b.bone("upper_arm.R"):  # the banner pole, rigid with the right arm
        b.cylinder(0.035, 3.8, (-0.38, 0, 1.9), "raw_wood")
        d.banner(b, -0.38, 3.8)


def swordsman(b, d: Dress = COMMON):
    human(b, tunic=PLAYER, legs="iron", d=d)
    with b.bone("head"):
        d.helmet(b, 2.2, (0.22, 0.32, 0.08))  # helmet
    with b.bone("upper_arm.L"):
        d.shield(b, (0.42, -0.05, 1.3), (0.08, 0.75, 0.95))  # shield, a broad plate on the left arm
    with b.bone("upper_arm.R"):
        b.box((0.07, 0.03, 0.95), (-0.42, -0.1, 1.45), "steel", rot=(15, 0, 0))  # sword


def archer(b, d: Dress = COMMON):
    human(b, tunic=PLAYER, d=d)
    with b.bone("head"):
        d.cap(b, 2.2, (0.23, 0.28, 0.05), "felt")  # hood
    # The bow follows the left hand, not the arm: the hand turns against the arm as it rises, so the
    # bow stays upright when it is drawn.
    with b.bone("hand.L"):
        # Five staves on an arc gripped at its middle by the left hand (about 1.05 m up at rest),
        # its back to the front and its tips curving back toward the archer.
        for i in range(5):
            a = math.radians(-60 + i * 30)
            b.box((0.07, 0.07, 0.5), (0.4, -0.12 - 0.35 * (math.cos(a) - 1), 1.1 + 0.95 * math.sin(a)), "raw_wood", rot=(-math.degrees(a), 0, 0))
    with b.bone("spine"):
        b.cylinder(0.1, 0.7, (0.12, 0.2, 1.55), "dark_timber", rot=(-15, 0, 0))  # quiver


def light_cavalry(b, d: Dress = COMMON):
    horse(b)
    rider(b, helmet="steel", d=d)
    with b.bone("spine"):
        b.box((0.7, 0.9, 0.08), (0, 0.05, 1.95), PLAYER)  # saddle cloth
    with b.bone("rider.upper_arm.R"):  # the spear, rigid with the rider's right arm
        b.cylinder(0.03, 2.4, (-0.38, -0.6, 2.6), "raw_wood", rot=(30, 0, 0))


def caravan(b):
    horse(b, coat="horse_grey")
    with b.bone("spine"):  # the load rides on the back
        for x in (-0.45, 0.45):
            b.box((0.35, 0.7, 0.55), (x, 0.1, 1.6), "raw_wood")  # crates
        b.box((0.7, 0.9, 0.35), (0, 0.1, 2.1), PLAYER)  # covered bundle


def heavy_cavalry(b, d: Dress = COMMON):
    # The light cavalry's horse under a caparison in the owner's colour, the rider in steel with a
    # shield and a couched lance.
    horse(b)
    with b.bone("spine"):
        b.box((0.8, 2.1, 0.95), (0, 0.05, 1.35), PLAYER)  # caparison
    rider(b, tunic="steel", helmet="steel", d=d)
    with b.bone("rider.upper_arm.L"):
        d.shield(b, (0.4, -0.1, 2.5), (0.07, 0.5, 0.7))
    with b.bone("rider.upper_arm.R"):  # the lance, rigid with the rider's right arm
        b.cylinder(0.045, 3.6, (-0.38, -1.3, 2.45), "raw_wood", rot=(80, 0, 0))


def priest(b, d: Dress = COMMON):
    # A figure in a robe to the ankle in the owner's colour, a staff in the right hand; the dress
    # gives his headgear, what he wears over the robe and the head of his staff (the common: a
    # gilded stole and a gilded ball). Not the dress's robe: his own reaches the ground.
    human(b, tunic=PLAYER)
    with b.bone("hips"):
        b.cylinder(0.34, 1.0, (0, 0, 0.55), PLAYER, top=0.26, segments=8)  # the robe's skirt
    with b.bone("upper_arm.R"):  # the staff, rigid with the right arm
        b.cylinder(0.03, 2.6, (-0.38, 0, 1.3), "raw_wood")
    d.cleric(b)


# --- the siege engines (design document, sections 5 and 11): every nation's. Each is skinned to
# its own skeleton (rigs.SIEGE) with the same bones — `frame`, `axle.front` and `axle.back` (the
# cannon has one axle), `arm` (the log, the throwing arm, the barrel) — so one set of clips drives
# them all; where each bone turns is given here, beside the parts that turn about it.

#: engine -> {"axles": {axle: (y, z)}, "arm": (pivot, end)}: where its joints are. The ram's log
#: hangs on `arm.tip` at the ropes' end, turned back as the ropes swing so it stays level.
SIEGE_JOINTS = {
    # A wheel of ten sides stands on an edge: its axle is radius × cos 18° up.
    "ram": {"axles": {"front": (-1.1, 0.4), "back": (1.1, 0.4)}, "arm": ((0, -0.4, 1.98), (0, -0.4, 1.17))},
    "mangonel": {
        "axles": {"front": (-0.9, 0.38), "back": (0.9, 0.38)},
        "arm": ((0, -0.2, 1.95), (0, -0.2 + 3.0 * math.cos(math.radians(35)), 1.95 + 3.0 * math.sin(math.radians(35)))),
    },
    "cannon": {"axles": {"front": (-0.75, 0.595)}, "arm": ((0, -0.62, 1.08), (0, -2.2, 1.08))},
}


def spoked_wheel(b: Builder, radius, at, side, tyre=False):
    """A wheel of `radius` at `at`, its spokes on its outer face (`side` = −1 left of the
    engine, +1 right), with an iron tyre if asked."""
    b.cylinder(radius, 0.14, at, "raw_wood", rot=(0, 90, 0), segments=10)
    for a in (45, -45):
        b.box((0.05, radius * 1.7, 0.08), (at[0] + side * 0.08, at[1], at[2]), "dark_timber", rot=(a, 0, 0))
    b.cylinder(0.09, 0.26, at, "iron", rot=(0, 90, 0), segments=6)  # hub
    if tyre:
        b.cylinder(radius + 0.025, 0.1, at, "iron", rot=(0, 90, 0), segments=10, caps=False)


def _wheels(b: Builder, engine, x, radius, tyre=False):
    for axle, (y, z) in SIEGE_JOINTS[engine]["axles"].items():
        with b.bone(f"axle.{axle}"):
            for side in (-1, 1):
                spoked_wheel(b, radius, (side * x, y, z), side, tyre)


def ram(b):
    # A covered ram: a timber frame on four wheels under a pitched roof of painted hides, the log
    # hung from the ridge by two ropes, its iron head out in front.
    _wheels(b, "ram", 0.88, 0.42)
    with b.bone("frame"):
        for x in (-0.78, 0.78):
            b.box((0.16, 3.0, 0.22), (x, 0, 0.75), "dark_timber")  # side beams
        for y in (-1.1, 1.1):
            b.box((1.6, 0.16, 0.16), (0, y, 0.6), "dark_timber")  # axle trees
        for x in (-0.72, 0.72):
            for y in (-1.3, 1.3):
                b.box((0.14, 0.14, 1.2), (x, y, 1.45), "raw_wood")  # posts
            b.box((0.14, 2.9, 0.14), (x, 0, 2.05), "raw_wood")  # eaves beams
        b.box((0.14, 3.0, 0.14), (0, 0, 2.05), "raw_wood")  # the beam the log hangs from
        b.box((0.16, 3.3, 0.16), (0, 0, 2.62), "dark_timber")  # ridge
        for x in (-1, 1):  # the roof's hides, from eaves to ridge
            b.box((1.1, 3.4, 0.07), (x * 0.38, 0, 2.36), PLAYER, rot=(0, x * 38, 0))
            b.box((0.05, 2.8, 0.55), (x * 0.82, 0, 1.62), PLAYER)  # side skirts of hide
        b.box((1.5, 0.06, 0.35), (0, -1.66, 2.05), PLAYER)  # painted front board
        b.cylinder(0.025, 1.0, (0.55, 1.5, 3.0), "raw_wood")  # pennant
        b.box((0.04, 0.45, 0.3), (0.55, 1.73, 3.32), PLAYER)
    with b.bone("arm"):
        for y in (-1.2, 0.4):
            b.box((0.04, 0.04, 0.66), (0, y, 1.65), "felt")  # the ropes
    with b.bone("arm.tip"):
        b.cylinder(0.19, 3.8, (0, -0.4, 1.17), "dark_timber", rot=(90, 0, 0), segments=8)  # the log
        b.cylinder(0.25, 0.5, (0, -2.5, 1.17), "iron", rot=(90, 0, 0), segments=8, top=0.13)  # its head
        for y in (-1.7, 0.9):
            b.cylinder(0.21, 0.12, (0, y, 1.17), "iron", rot=(90, 0, 0), segments=8, caps=False)  # bands


def mangonel(b):
    # A torsion engine: a low frame on four wheels, A-frames holding a twisted skein of rope through
    # which the arm passes, cocked back; a padded beam it strikes, a windlass behind, a mantlet in
    # front.
    _wheels(b, "mangonel", 0.82, 0.4)
    pivot = SIEGE_JOINTS["mangonel"]["arm"][0]
    with b.bone("frame"):
        for x in (-0.65, 0.65):
            b.box((0.16, 2.6, 0.2), (x, 0, 0.68), "dark_timber")  # side beams
            for dy, tilt in ((-0.3, -18), (0.3, 18)):  # the A-frame, its legs meeting at the skein
                b.box((0.14, 0.14, 1.45), (x, pivot[1] + dy * 0.85, 1.32), "raw_wood", rot=(tilt, 0, 0))
        for y in (-0.9, 0.9):
            b.box((1.5, 0.16, 0.16), (0, y, 0.55), "dark_timber")  # axle trees
        b.box((1.2, 1.5, 0.08), (0, 0.45, 0.8), PLAYER)  # the painted bed
        b.cylinder(0.24, 1.2, pivot, "felt", rot=(0, 90, 0), segments=8)  # the skein
        for x in (-0.5, 0.5):
            b.box((0.12, 0.12, 1.95), (x, -0.62, 1.75), "raw_wood")  # the posts of the beam it strikes
        b.box((1.2, 0.22, 0.24), (0, -0.62, 2.72), PLAYER)  # that beam, padded, where the arm stops
        b.cylinder(0.12, 1.1, (0, 1.05, 0.98), "dark_timber", rot=(0, 90, 0), segments=6)  # windlass
        for x in (-0.6, 0.6):
            b.box((0.05, 0.05, 0.5), (x, 1.05, 1.15), "raw_wood")  # its handles
        b.box((1.5, 0.08, 0.95), (0, -1.35, 1.15), PLAYER)  # mantlet
    a = math.radians(35)
    with b.bone("arm"):
        dy, dz = math.cos(a), math.sin(a)
        b.box((0.14, 3.0, 0.14), (0, pivot[1] + 1.5 * dy, pivot[2] + 1.5 * dz), "dark_timber", rot=(35, 0, 0))
        end = (0, pivot[1] + 3.0 * dy, pivot[2] + 3.0 * dz)
        b.box((0.5, 0.5, 0.18), end, "raw_wood", rot=(35, 0, 0))  # the cup
        b.ball(0.2, (end[0], end[1] - 0.1 * dz, end[2] + 0.12), "grey_ashlar")  # its stone


def cannon(b):
    # A cast gun on a field carriage: two spoked wheels with iron tyres, painted cheeks and a trail
    # resting on the ground behind, the barrel ringed in bronze, its muzzle forward.
    _wheels(b, "cannon", 0.6, 0.6, tyre=True)
    with b.bone("frame"):
        b.box((1.24, 0.16, 0.16), (0, -0.75, 0.6), "dark_timber")  # axle tree
        for x in (-0.24, 0.24):
            b.box((0.1, 1.25, 0.45), (x, -0.62, 0.86), PLAYER)  # cheeks
        b.box((0.42, 1.9, 0.22), (0, 0.1, 0.4), PLAYER, rot=(-16, 0, 0))  # the trail
        b.box((0.46, 0.1, 0.24), (0, 1.02, 0.12), "iron")  # its spade, on the ground
    pivot = SIEGE_JOINTS["cannon"]["arm"][0]
    with b.bone("arm"):
        b.cylinder(0.21, 2.3, (0, -1.25, pivot[2]), "iron", rot=(90, 0, 0), segments=10, top=0.16)  # barrel
        for y, r in ((-2.32, 0.2), (-0.55, 0.23), (-0.05, 0.24)):
            b.cylinder(r, 0.1, (0, y, pivot[2]), "gold_trim", rot=(90, 0, 0), segments=10, caps=False)  # rings
        b.ball(0.11, (0, 0.18, pivot[2]), "iron")  # the cascabel
        b.cylinder(0.06, 0.62, pivot, "iron", rot=(0, 90, 0), segments=6)  # trunnions


def horse_wagon(b):
    """A horse before a four-wheeled wagon on the rails, 1.3x scale: the horse on its skeleton, the
    wagon rigid with its back as the ox cart is. Its wheels sit 1.24 m apart outside its bed, on
    the rails' two timbers. The load is the view's (cargo_* props)."""
    with b.at((0, -1.45, 0)):
        horse(b, coat="horse_grey")
        with b.bone("spine"):
            b.box((0.95, 0.14, 0.14), (0, -0.55, 1.85), "dark_timber")  # the collar's yoke
            for x in (-0.36, 0.36):
                b.box((0.08, 1.4, 0.08), (x, 1.35, 1.05), "raw_wood")  # shafts
            # The wagon: a bed on two axles, painted sides, a driver's board at the front.
            b.box((1.0, 2.4, 0.14), (0, 2.85, 0.95), "raw_wood")
            for x in (-0.48, 0.48):
                b.box((0.08, 2.4, 0.55), (x, 2.85, 1.27), PLAYER)
            for y in (1.68, 4.02):
                b.box((1.0, 0.08, 0.55), (0, y, 1.27), PLAYER)
            b.box((1.0, 0.35, 0.1), (0, 1.9, 1.55), "dark_timber")  # the driver's board
            for y in (2.15, 3.55):
                b.box((1.4, 0.12, 0.12), (0, y, 0.45), "iron")  # axles
                for x in (-0.62, 0.62):
                    b.cylinder(0.42, 0.12, (x, y, 0.42), "dark_timber", rot=(0, 90, 0), segments=8)  # wheels, outside the bed
                    b.cylinder(0.44, 0.04, (x * 0.93, y, 0.44), "iron", rot=(0, 90, 0), segments=8, caps=False)  # their flanges


# --- the Industrial Age's (design document, section 5, "Sanayi Çağı birlikleri") -----------------

def rifleman(b, d: Dress = COMMON):
    # The line infantry of the Industrial Age: a shako with a brass plate and a pompom, a coat in
    # the owner's colour with its tails, crossed by white belts, a long rifle with its bayonet fixed,
    # held as the janissary holds his musket (the left hand; it plays the archer's aim). A nation
    # changes the headgear and what hangs below the coat; the dress's robe is not a uniform's.
    human(b, tunic=PLAYER)
    with b.bone("hips"):
        d.tails(b, 0.0)
    with b.bone("spine"):
        for a in (28, -28):
            b.box((0.07, 0.29, 0.9), (0, 0, 1.42), "whitewash", rot=(0, a, 0))  # cross belts
        b.box((0.26, 0.08, 0.16), (0, 0.17, 1.22), "dark_timber")  # cartridge box
    with b.bone("head"):
        d.uniform(b, 2.2, False)
    with b.bone("hand.L"):
        b.box((0.06, 1.55, 0.06), (0.3, -0.58, 1.1), "iron")  # the barrel
        b.box((0.1, 0.62, 0.13), (0.3, 0.12, 1.06), "raw_wood")  # the stock
        b.box((0.03, 0.42, 0.03), (0.3, -1.55, 1.13), "steel")  # the bayonet


def dragoon(b, d: Dress = COMMON):
    # A mounted rifleman: a brass helmet with a black horsehair crest (the dress's mounted
    # uniform), a coat in the owner's colour, a carbine held out as a horse archer holds his bow (it
    # shoots from the saddle), a sabre at the saddle and a rolled cloak behind it.
    horse(b, coat="horse_bay")
    rider(b, tunic=PLAYER)
    with b.bone("rider.head"):
        d.uniform(b, 3.15, True)
    with b.bone("rider.hand.L"):
        b.box((0.06, 1.0, 0.06), (0.42, -0.42, 2.05), "iron")  # the carbine's barrel
        b.box((0.09, 0.42, 0.12), (0.42, 0.12, 2.0), "raw_wood")  # its stock
    with b.bone("spine"):
        b.box((0.7, 0.9, 0.08), (0, 0.05, 1.95), PLAYER)  # saddle cloth
        b.box((0.05, 0.1, 0.95), (-0.42, 0.25, 1.55), "steel", rot=(28, 0, 0))  # the sabre
        b.cylinder(0.14, 0.75, (0, 0.62, 2.05), "felt", rot=(0, 90, 0), segments=6)  # rolled cloak


def field_gun(b):
    # The Industrial Age's light gun, on the cannon's skeleton: a slim steel barrel with a breech
    # block, a single-pole trail, and a gun shield in the owner's colour that the cannon has not.
    _wheels(b, "cannon", 0.62, 0.6, tyre=True)
    with b.bone("frame"):
        b.box((1.28, 0.14, 0.14), (0, -0.75, 0.6), "iron")  # axle tree
        for x in (-0.18, 0.18):
            b.box((0.08, 1.0, 0.38), (x, -0.6, 0.86), PLAYER)  # cheeks
        b.box((0.22, 2.1, 0.18), (0, 0.15, 0.4), PLAYER, rot=(-15, 0, 0))  # the trail
        b.box((0.4, 0.08, 0.22), (0, 1.12, 0.1), "iron")  # its spade
        b.box((1.35, 0.06, 0.95), (0, -1.05, 1.25), PLAYER, rot=(-8, 0, 0))  # the gun shield
        b.box((1.39, 0.07, 0.08), (0, -1.06, 1.72), "iron", rot=(-8, 0, 0))  # its rim
    pivot = SIEGE_JOINTS["cannon"]["arm"][0]
    with b.bone("arm"):
        b.cylinder(0.13, 2.1, (0, -1.4, pivot[2]), "steel", rot=(90, 0, 0), segments=8, top=0.1)  # barrel
        b.box((0.3, 0.42, 0.28), (0, -0.25, pivot[2]), "iron")  # breech
        b.cylinder(0.05, 0.5, pivot, "iron", rot=(0, 90, 0), segments=6)  # trunnions


def steam_locomotive(b):
    """A steam engine on the rails, 1.3x scale, on the ram's skeleton: its two axles under the
    ram's (SIEGE_JOINTS["ram"]) turn its driving wheels, the rest rides on the frame. A black boiler
    with a flared stack in front and a brass dome, a cab in the owner's colour behind, a cowcatcher;
    its wheels 1.24 m apart on the rails' two timbers, as the horse wagon's."""
    for axle, (y, z) in SIEGE_JOINTS["ram"]["axles"].items():
        with b.bone(f"axle.{axle}"):
            for x in (-0.62, 0.62):
                b.cylinder(0.42, 0.12, (x, y, z), "iron", rot=(0, 90, 0), segments=10)  # driving wheels
                b.cylinder(0.12, 0.16, (x, y, z), "gold_trim", rot=(0, 90, 0), segments=6)  # hubs
    with b.bone("frame"):
        b.box((1.0, 4.4, 0.3), (0, 0, 0.75), "dark_timber")  # the frame
        for x in (-0.62, 0.62):
            b.box((0.08, 2.6, 0.1), (x * 1.08, 0, 0.62), "iron")  # coupling rods
        b.cylinder(0.55, 3.0, (0, -0.55, 1.45), "iron", rot=(90, 0, 0), segments=10)  # the boiler
        b.cylinder(0.56, 0.08, (0, -1.2, 1.45), "gold_trim", rot=(90, 0, 0), segments=10, caps=False)  # its bands
        b.cylinder(0.56, 0.08, (0, 0.2, 1.45), "gold_trim", rot=(90, 0, 0), segments=10, caps=False)
        b.cylinder(0.5, 0.12, (0, -2.08, 1.45), "dark_timber", rot=(90, 0, 0), segments=10)  # the smokebox door
        b.cylinder(0.16, 0.9, (0, -1.7, 2.35), "iron", segments=8, top=0.3)  # the stack, flared
        b.dome(0.24, (0, -0.5, 1.95), "gold_trim", segments=8, rings=2)  # the steam dome
        b.box((1.4, 1.3, 1.5), (0, 1.5, 1.65), PLAYER)  # the cab
        b.box((1.6, 1.5, 0.1), (0, 1.5, 2.45), "dark_timber")  # its roof
        for x in (-0.71, 0.71):
            b.box((0.02, 0.5, 0.45), (x, 1.5, 1.9), "dark_timber")  # its windows
        b.prism([(-0.6, 0.0), (0.6, 0.0), (0.0, 0.55)], 0.6, (0, -2.25, 0.45), "iron")  # cowcatcher
        b.ball(0.12, (0, -2.16, 1.9), "gold_trim")  # the headlamp
        b.box((1.42, 0.1, 0.3), (0, -2.15, 0.95), PLAYER)  # the buffer beam


# --- the ships (design document, section 8). Each is built along X, its bow to +X, and turned so
# it faces -Y as every unit does. Its origin is on the waterline: the hull goes `draft` below it,
# so a ship sits in the water rather than on it (src/view/fleet.rs rides the origin on the swell).
# Sails and pennants are the player's colour; the nations' sail patterns come with their models.

#: Each ship's hull: length, beam, depth from keel to gunwale, draft, sheer (`ship`).
SHIP_HULLS = {
    "fishing_boat": (3.6, 1.4, 0.75, 0.3, 0.25),
    "transport": (5.6, 2.4, 0.95, 0.35, 0.2),
    "trade_ship": (5.4, 2.3, 1.3, 0.45, 0.45),
    "galley": (7.0, 1.6, 0.8, 0.3, 0.35),
    "fire_ship": (4.8, 1.5, 0.75, 0.28, 0.3),
    "siege_ship": (6.4, 2.5, 1.0, 0.38, 0.3),
    "galleon": (8.0, 2.8, 1.6, 0.55, 0.5),
    "steam_frigate": (9.0, 2.8, 1.5, 0.6, 0.3),
}
#: Each ship's masts, bow to stern: where along her (bow +X), how far above the deck it is stepped,
#: how tall. A mast is a bone (`mast.<i>`, rigs.py) turning at its foot; its sails and flag go with
#: it.
SHIP_MASTS = {
    "fishing_boat": ((0.35, 0.0, 2.6),),
    "transport": ((0.3, 0.0, 3.6),),
    "trade_ship": ((0.4, 0.0, 4.0),),
    "galley": ((0.6, 0.0, 3.4),),
    "fire_ship": ((0.1, 0.0, 2.6),),
    "siege_ship": ((1.5, 0.0, 3.6),),
    "galleon": ((1.6, 0.6, 4.6), (0.0, 0.0, 5.6), (-2.6, 1.1, 4.0)),
    "steam_frigate": ((2.4, 0.0, 5.0), (-2.4, 0.0, 4.4)),
}
#: The oared ships' banks: oars a side, from x0 to x1 along her, out from half a beam of this.
SHIP_OARS = {"galley": (6, -2.0, 1.8, 0.75), "fire_ship": (4, -1.3, 0.9, 0.7)}


def ship_deck(name) -> float:
    """How high ship `name`'s deck stands over the water."""
    _, _, depth, draft, _ = SHIP_HULLS[name]
    return depth - draft


def oarlocks(name):
    """Ship `name`'s oarlocks, in pairs bow-ward from the stern: (x along her, side ±1, where the
    oar turns — local, bow +X), each where its oar crosses the gunwale."""
    if name not in SHIP_OARS:
        return []
    count, x0, x1, half = SHIP_OARS[name]
    deck = ship_deck(name)
    out = []
    for i in range(count):
        x = x0 + (x1 - x0) * i / max(1, count - 1)
        for side in (1, -1):
            # On the oar's line (28° down, its middle 0.55 out past the half beam) at the half beam.
            z = deck * 0.4 + 0.55 / math.cos(math.radians(28)) * math.sin(math.radians(28))
            out.append((x, side, (x, side * half, z)))
    return out


def to_world(p):
    """A point of a ship built along X (bow +X) where it ends up once turned to face -Y."""
    x, y, z = p
    return (y, -x, z)


def ship(b: Builder, length, beam, depth, draft, sheer=0.3, swatch="raw_wood"):
    """The hull and its deck: `depth` from keel to gunwale, `draft` of it under the water, moved
    along so its waterline is centred on the origin (the hull's plan runs to a keel short of its
    bow). Returns the deck's height above the water."""
    keel_end, bow = 0.38, 0.5  # hull(): where the keel ends and the stem rises, shares of length
    fore = keel_end + (bow - keel_end) * draft / (depth + sheer)
    hull(b, length, beam, depth, ((0.5 - fore) * length / 2, 0, -draft), swatch, sheer=sheer)
    deck = depth - draft
    b.box((length * 0.6, beam * 0.62, 0.06), (-length * 0.04, 0, deck + 0.02), "dark_timber")  # deck planks
    return deck


def wales(b: Builder, length, beam, depth, draft, top, height):
    """A painted band down each side of the waist, `top` above the water and `height` deep, on the
    hull's side there (it narrows to the keel): whose ship it is, seen from above at a slant."""
    centre = top - height / 2
    half = beam / 2 * (0.35 + 0.65 * (centre + draft) / depth)
    for side in (-1, 1):
        b.box((length * 0.55, 0.08, height), (-length * 0.06, side * (half + 0.02), centre), PLAYER)


def mast(b: Builder, x, foot, height, radius=0.08):
    b.cylinder(radius, height, (x, 0, foot + height / 2), "dark_timber", segments=5, top=radius * 0.7)


@dataclass(frozen=True)
class Rigging:
    """What a nation's ships fly over the common hulls: a pattern drawn over each sail in the
    player's colour and the flag at the masthead (design document: "ulusa göre yelken deseni ve
    sancak"). The pattern parts are a little thicker than the sail, so they show on both faces.

    `square(b, x, top, width, drop)`: over a square sail hung from a yard at `top`, its face at `x`;
    `lateen(b, a, f, foot, height)`: over a lateen sail from `a` (aft) to `f` along its foot at
    `foot`, its peak `height` above it; `flag(b, x, top, size)`: at the masthead `top` of the mast
    at `x`, `size` the common pennant's."""
    square: Callable = _nothing
    lateen: Callable = _nothing
    flag: Callable = lambda b, x, top, size: b.box((size[0], 0.04, size[1]), (x - size[0] / 2, 0, top - size[1] / 2), PLAYER)  # noqa: E731
    #: The atlas the ships sample: a nation's own swatches are only in its atlas.
    nation: str | None = None


#: Every nation's ships until it has its own rigging (`ships_nations.py`).
COMMON_RIGGING = Rigging()


def square_sail(b: Builder, x, top, width, drop, swatch=PLAYER, r: Rigging = COMMON_RIGGING):
    """A square sail across the ship hung from a yard at `top`, bellied a little forward; a sail in
    the player's colour carries the rigging's pattern."""
    b.box((0.12, width + 0.3, 0.1), (x, 0, top), "dark_timber")  # the yard
    b.box((0.08, width, drop), (x + 0.1, 0, top - drop / 2 - 0.05), swatch)
    if swatch == PLAYER:
        r.square(b, x + 0.1, top - 0.05, width, drop)


def lateen(b: Builder, x, foot, length, height, swatch=PLAYER, r: Rigging = COMMON_RIGGING):
    """A lateen sail along the ship: a triangle on a long slanted yard, its peak aft."""
    a, f = x - length * 0.55, x + length * 0.45
    b.prism([(a, foot), (f, foot + 0.2), (a + length * 0.12, foot + height)], 0.05, (0, 0, 0), swatch)
    rise = math.degrees(math.atan2(height - 0.2, length * 0.9))
    b.box((length * 1.15, 0.08, 0.08), ((a + f) / 2 + length * 0.05, 0, foot + height / 2 + 0.1), "dark_timber", rot=(0, -rise, 0))
    if swatch == PLAYER:
        r.lateen(b, a, f, foot, height)


def pennant(b: Builder, x, top, size=(0.7, 0.35), r: Rigging = COMMON_RIGGING):
    """The flag at a masthead, streaming aft: the player's pennant, or the nation's own."""
    r.flag(b, x, top, size)


def oars(b: Builder, name):
    """Ship `name`'s oars (SHIP_OARS): out from the gunwale and down into the water, each on its
    own bone (`oar.L.<i>` on the ship's left, +X once turned to face -Y), turning at its oarlock."""
    deck = ship_deck(name)
    for i, (x, side, pivot) in enumerate(oarlocks(name)):
        half = SHIP_OARS[name][3]
        with b.bone(f"oar.{'L' if side > 0 else 'R'}.{i // 2}"):
            b.box((0.07, 2.0, 0.07), (x, side * (half + 0.55), deck * 0.4), "raw_wood", rot=(-28 * side, 0, 0))


def barrel(b: Builder, at, swatch="raw_wood", r=0.22, h=0.5):
    b.cylinder(r, h, at, swatch, segments=6)


def rigged(b: Builder, i):
    """Mast `i` (SHIP_MASTS) and what it carries go with its bone."""
    return b.bone(f"mast.{i}")


def fishing_boat(b, r: Rigging = COMMON_RIGGING):
    # An open boat with a lateen sail and a net heaped in the stern; 3.6 m.
    with b.at(turn=-90):
        deck = ship(b, *SHIP_HULLS["fishing_boat"])
        with rigged(b, 0):
            mast(b, 0.35, deck, 2.6, 0.06)
            lateen(b, 0.4, deck + 0.5, 2.6, 2.1, r=r)
            pennant(b, 0.35, deck + 2.6, (0.45, 0.22), r=r)
        b.box((0.9, 0.8, 0.22), (-1.0, 0, deck + 0.12), "felt")  # the net
        b.box((0.4, 0.5, 0.2), (0.9, 0, deck + 0.1), "raw_wood")  # the catch basket
        for i, x in enumerate((-0.5, 0.0)):
            b.box((0.1, 0.9, 0.06), (x, 0, deck + 0.18 + 0.02 * i), "dark_timber")  # thwarts


def transport(b, r: Rigging = COMMON_RIGGING):
    # A broad, flat barge with a square sail, an awning over its hold amidships and a ramp
    # drawn up at the bow; 5.6 m.
    with b.at(turn=-90):
        deck = ship(b, *SHIP_HULLS["transport"])
        with rigged(b, 0):
            mast(b, 0.3, deck, 3.6, 0.09)
            square_sail(b, 0.3, deck + 3.4, 2.2, 1.9, r=r)
            pennant(b, 0.3, deck + 3.6, r=r)
        b.box((2.0, 1.7, 0.06), (-1.2, 0, deck + 1.3), PLAYER)  # the awning
        for x in (-2.1, -0.3):
            for y in (-0.8, 0.8):
                b.box((0.08, 0.08, 1.3), (x, y, deck + 0.65), "dark_timber")
        b.box((0.9, 1.5, 0.08), (2.35, 0, deck + 0.55), "raw_wood", rot=(0, -55, 0))  # the ramp
        for x, y in ((1.3, -0.6), (1.5, 0.5)):
            b.box((0.5, 0.5, 0.45), (x, y, deck + 0.25), "raw_wood")


def trade_ship(b, r: Rigging = COMMON_RIGGING):
    # A round-hulled merchant ship, high at both ends, one square sail, crates and barrels in her
    # waist and a raised deck aft; 5.4 m.
    with b.at(turn=-90):
        deck = ship(b, *SHIP_HULLS["trade_ship"])
        wales(b, 5.4, 2.3, 1.3, 0.45, deck - 0.05, 0.5)
        b.box((1.3, 1.9, 0.5), (-1.9, 0, deck + 0.25), "raw_wood")  # the stern deck
        b.box((1.3, 2.0, 0.08), (-1.9, 0, deck + 0.52), "dark_timber")
        b.box((1.34, 1.94, 0.2), (-1.9, 0, deck + 0.4), PLAYER)  # the stern deck's painted rail
        with rigged(b, 0):
            mast(b, 0.4, deck, 4.0, 0.1)
            square_sail(b, 0.4, deck + 3.7, 2.4, 2.1, r=r)
            b.box((0.1, 2.4, 0.4), (0.52, 0, deck + 2.4), "felt")  # a band across her sail
            pennant(b, 0.4, deck + 4.0, r=r)
        for x, y in ((0.9, -0.5), (1.3, 0.45), (-0.4, 0.5)):
            b.box((0.55, 0.55, 0.5), (x, y, deck + 0.25), "raw_wood")
        for x, y in ((-0.5, -0.5), (1.7, -0.3)):
            barrel(b, (x, y, deck + 0.25))
        b.box((0.35, 0.35, 0.3), (-0.4, 0.5, deck + 0.65), "gold_trim")  # a chest of the trade's gold


def galley(b, r: Rigging = COMMON_RIGGING):
    # A long, low war galley: a bronze ram at her bow, six oars a side, a lateen sail and an awning
    # over her stern; 7 m.
    with b.at(turn=-90):
        deck = ship(b, *SHIP_HULLS["galley"])
        b.cylinder(0.1, 0.9, (3.55, 0, -0.16), "gold_trim", rot=(0, 90, 0), segments=5, top=0.03)  # the ram, under the water
        oars(b, "galley")
        with rigged(b, 0):
            mast(b, 0.6, deck, 3.4, 0.07)
            lateen(b, 0.7, deck + 0.8, 3.8, 2.6, r=r)
            pennant(b, 0.6, deck + 3.4, r=r)
        b.box((1.2, 1.3, 0.05), (-2.6, 0, deck + 1.1), PLAYER)  # the stern awning
        for y in (-0.55, 0.55):
            b.box((0.06, 0.06, 1.1), (-3.1, y, deck + 0.55), "dark_timber")
            b.box((0.06, 0.06, 1.1), (-2.1, y, deck + 0.55), "dark_timber")
        b.box((0.9, 0.1, 0.5), (-3.4, 0.6, deck - 0.1), "dark_timber", rot=(0, 30, 0))  # the steering oar


def fire_ship(b, r: Rigging = COMMON_RIGGING):
    # A small, quick galley with a bronze siphon at her bow, a brazier and pots of fire on her
    # deck; 4.8 m.
    with b.at(turn=-90):
        deck = ship(b, *SHIP_HULLS["fire_ship"])
        oars(b, "fire_ship")
        b.box((0.6, 0.7, 0.55), (1.7, 0, deck + 0.28), PLAYER)  # the siphon's platform
        b.cylinder(0.11, 1.4, (2.3, 0, deck + 0.75), "gold_trim", rot=(0, 75, 0), segments=6, top=0.08)  # the siphon
        b.ball(0.12, (2.95, 0, deck + 0.95), "iron")  # its mouth
        b.cylinder(0.28, 0.35, (0.9, 0, deck + 0.18), "iron", segments=6, top=0.36)  # the brazier
        b.ball(0.24, (0.9, 0, deck + 0.45), "gold_trim")  # its fire
        for x, y in ((-0.4, -0.4), (-0.4, 0.4), (-0.9, 0.0)):
            barrel(b, (x, y, deck + 0.2), "dark_timber", 0.18, 0.4)  # pots of pitch
        with rigged(b, 0):
            mast(b, 0.1, deck, 2.6, 0.06)
            lateen(b, 0.1, deck + 0.7, 3.0, 2.2, r=r)
            pennant(b, 0.1, deck + 2.6, (0.5, 0.25), r=r)


def siege_ship(b, r: Rigging = COMMON_RIGGING):
    # A broad, heavy ship carrying a throwing engine on her deck, stones beside it, a mast and a
    # square sail forward; 6.4 m.
    with b.at(turn=-90):
        deck = ship(b, *SHIP_HULLS["siege_ship"])
        wales(b, 6.4, 2.5, 1.0, 0.38, deck - 0.05, 0.5)
        # The engine: a frame, an arm cocked back over the stern, a sling cup.
        b.box((1.4, 1.5, 0.25), (-1.2, 0, deck + 0.13), "dark_timber")
        for y in (-0.6, 0.6):
            b.box((0.25, 0.2, 1.3), (-1.2, y, deck + 0.85), "dark_timber")
        b.cylinder(0.1, 1.4, (-1.2, 0, deck + 1.45), "iron", rot=(90, 0, 0), segments=5)  # the axle
        b.box((2.6, 0.2, 0.2), (-1.9, 0, deck + 1.0), "raw_wood", rot=(0, -22, 0))  # the arm
        b.box((0.45, 0.45, 0.2), (-3.0, 0, deck + 0.55), "felt")  # the cup
        for x, y in ((0.0, -0.6), (0.3, -0.25), (0.1, 0.55)):
            b.ball(0.24, (x, y, deck + 0.24), "grey_ashlar")  # stones
        with rigged(b, 0):
            mast(b, 1.5, deck, 3.6, 0.09)
            square_sail(b, 1.5, deck + 3.4, 2.2, 1.8, r=r)
            pennant(b, 1.5, deck + 3.6, r=r)


def galleon(b, r: Rigging = COMMON_RIGGING):
    # The great sailing warship: a high forecastle and a higher sterncastle, three masts, square
    # sails, and a row of gunports down each side; 8 m.
    with b.at(turn=-90):
        deck = ship(b, *SHIP_HULLS["galleon"])
        wales(b, 8.0, 2.8, 1.6, 0.55, deck - 0.35, 0.7)
        b.box((2.0, 2.4, 1.0), (-2.6, 0, deck + 0.5), "raw_wood")  # the sterncastle
        b.box((2.1, 2.5, 0.1), (-2.6, 0, deck + 1.05), "dark_timber")
        b.box((2.06, 2.46, 0.3), (-2.6, 0, deck + 0.82), PLAYER)  # the sterncastle's painted band
        b.box((1.4, 1.8, 0.6), (2.5, 0, deck + 0.55), "raw_wood")  # the forecastle
        b.box((1.5, 1.9, 0.1), (2.5, 0, deck + 0.9), "dark_timber")
        b.box((1.8, 0.1, 0.1), (4.4, 0, deck + 0.9), "dark_timber", rot=(0, -20, 0))  # the bowsprit
        for x in (-1.4, -0.4, 0.6, 1.6):
            for side in (-1, 1):
                k = 0.95 if abs(x) < 1.0 else 0.88
                b.box((0.3, 0.06, 0.24), (x, side * k * 1.4, deck - 0.3), "iron")  # gunports
        for i, ((x, top, h), w) in enumerate(zip(SHIP_MASTS["galleon"], (2.0, 2.4, 1.4))):
            with rigged(b, i):
                mast(b, x, deck + top, h, 0.1)
                square_sail(b, x, deck + top + h * 0.9, w, h * 0.42, r=r)
                square_sail(b, x, deck + top + h * 0.45, w * 1.15, h * 0.3, "felt", r=r)
                if i == 1:
                    pennant(b, 0.0, deck + 5.6, (1.0, 0.45), r=r)
        b.box((0.08, 0.06, 0.06), (-3.6, 0, deck + 1.1), "gold_trim")
        b.box((0.06, 1.8, 0.18), (-3.65, 0, deck + 0.6), "gold_trim")  # the stern's gilded rail


def steam_frigate(b, r: Rigging = COMMON_RIGGING):
    # The Industrial Age's warship: a long black hull with a band of gunports, a tall funnel
    # amidships between two masts that still carry sail, and a paddle wheel in a box painted in the
    # owner's colour on each side; 9 m.
    with b.at(turn=-90):
        deck = ship(b, *SHIP_HULLS["steam_frigate"], swatch="dark_timber")
        wales(b, 9.0, 2.8, 1.5, 0.6, deck - 0.3, 0.6)
        for x in (-3.0, -2.0, 2.0, 3.0):
            for side in (-1, 1):
                b.box((0.3, 0.06, 0.22), (x, side * 1.28, deck - 0.3), "iron")  # gunports
        for side in (-1, 1):
            b.cylinder(0.95, 0.4, (0, side * 1.58, 0.55), PLAYER, rot=(90, 0, 0), segments=8)  # paddle boxes
        b.cylinder(0.34, 2.6, (0, 0, deck + 1.3), "iron", segments=8)  # the funnel
        b.cylinder(0.36, 0.2, (0, 0, deck + 2.5), PLAYER, segments=8, caps=False)  # its painted band
        b.box((1.6, 2.0, 0.5), (-3.2, 0, deck + 0.25), "raw_wood")  # the quarterdeck house
        b.box((1.6, 0.1, 0.1), (4.9, 0, deck + 0.7), "dark_timber", rot=(0, -20, 0))  # the bowsprit
        for i, ((x, top, h), w) in enumerate(zip(SHIP_MASTS["steam_frigate"], (2.0, 1.7))):
            with rigged(b, i):
                mast(b, x, deck + top, h, 0.1)
                square_sail(b, x, deck + top + h * 0.88, w, h * 0.38, r=r)
                if i == 0:
                    pennant(b, x, deck + top + h, (1.0, 0.45), r=r)

UNITS = {
    "villager": villager,
    "scout": scout,
    "militia": militia,
    "standard_bearer": standard_bearer,
    "swordsman": swordsman,
    "archer": archer,
    "light_cavalry": light_cavalry,
    "caravan": caravan,
    "heavy_cavalry": heavy_cavalry,
    "ram": ram,
    "mangonel": mangonel,
    "priest": priest,
    "cannon": cannon,
    "spearman": spearman,
    "pikeman": pikeman,
    "long_swordsman": long_swordsman,
    "crossbowman": crossbowman,
    "cavalry_company": cavalry_company,
    "halberdier": halberdier,
    "guard": guard,
    "heavy_crossbowman": heavy_crossbowman,
    "elite_light_cavalry": elite_light_cavalry,
    "armoured_cavalry": armoured_cavalry,
    "ox_cart": ox_cart,
    "horse_wagon": horse_wagon,
    "rifleman": rifleman,
    "dragoon": dragoon,
    "field_gun": field_gun,
    "steam_locomotive": steam_locomotive,
}

#: The ships: units afloat, checked as ships (export_glb.py: they float, their keel under z = 0).
SHIPS = {
    "fishing_boat": fishing_boat,
    "transport": transport,
    "trade_ship": trade_ship,
    "galley": galley,
    "fire_ship": fire_ship,
    "siege_ship": siege_ship,
    "galleon": galleon,
    "steam_frigate": steam_frigate,
}


def build_unit(name: str, d: Dress = COMMON):
    """Unit `name` in dress `d`, sampling its nation's atlas (the shared one in the common dress)."""
    builder = Builder(d.nation)
    if d is COMMON:
        UNITS[name](builder)
    else:
        UNITS[name](builder, d)
    return builder.to_object(name)


def build_ship(name: str, r: Rigging = COMMON_RIGGING):
    """Ship `name` flying rigging `r`, sampling its nation's atlas (the shared one in the common
    rigging)."""
    builder = Builder(r.nation)
    with builder.bone("hull"):
        SHIPS[name](builder, r)
    return builder.to_object(name)


#: The units that take a dress: the ones whose people a nation clothes.
DRESSED = ("villager", "scout", "militia", "spearman", "pikeman", "swordsman", "long_swordsman",
           "archer", "crossbowman", "light_cavalry", "cavalry_company", "standard_bearer",
           "halberdier", "guard", "heavy_crossbowman", "elite_light_cavalry", "rifleman", "dragoon",
           "heavy_cavalry", "armoured_cavalry", "priest")


# --- the four tribal-age buildings (design document, section 4: "Kabile" look) ---------------------
# A building stands on its footprint's centre, its door facing -Y. Player colour is in its flags and
# awnings (design document, section 10).

def gable_roof(b: Builder, width, depth, eave, ridge, swatch, y=0.0):
    """Two roof planes meeting in a ridge along Y, from eave height to ridge height."""
    rise = ridge - eave
    half = width / 2
    slope = math.hypot(half, rise)
    angle = math.degrees(math.atan2(rise, half))
    for side in (-1, 1):
        # A positive turn about Y lowers a plank's +X end: the left plank (side -1) turns positive so
        # its inner end rises to the ridge, the right one negative.
        b.box((slope + 0.2, depth, 0.18), (side * half / 2, y, eave + rise / 2), swatch, rot=(0, side * angle, 0))


def banner(b: Builder, at, height=4.0, size=(0.8, 0.5)):
    b.cylinder(0.05, height, (at[0], at[1], height / 2), "raw_wood")
    b.box((size[0], 0.04, size[1]), (at[0] + size[0] / 2, at[1], height - size[1] / 2), PLAYER)


def town_center(b):
    # A long timber hall around a fire, on a footprint of 10 x 10 m.
    b.box((9.6, 9.6, 0.3), (0, 0, 0.15), "dark_timber")  # a timber deck
    b.box((7.2, 5.0, 2.6), (0, 0.6, 1.6), "raw_wood")
    gable_roof(b, 7.8, 5.6, 2.9, 5.2, "thatch", y=0.6)
    b.box((1.4, 0.2, 1.9), (0, -1.95, 1.25), "dark_timber")  # door
    b.box((0.8, 0.8, 0.9), (0, 1.8, 5.3), "cut_stone")  # smoke hole, on the ridge
    for x in (-3.2, 3.2):
        b.box((0.3, 0.3, 3.2), (x, -2.2, 1.6), "dark_timber")  # porch posts
    b.box((7.6, 1.4, 0.15), (0, -2.6, 3.1), PLAYER)  # awning over the porch
    b.cylinder(0.9, 0.35, (-3.0, -3.8, 0.35), "cut_stone", segments=8)  # fire pit
    banner(b, (3.5, -4.2), 5.0, (1.2, 0.8))  # inside the deck, so the hall stays centred on its footprint


def house(b):
    # A thatched hut, 4 x 4 m.
    b.box((3.2, 3.2, 2.0), (0, 0, 1.0), "plaster")
    b.cylinder(2.6, 2.0, (0, 0, 3.0), "thatch", top=0.0, segments=4, rot=(0, 0, 45))
    b.box((0.9, 0.15, 1.5), (0, -1.62, 0.75), "dark_timber")
    b.box((0.5, 0.04, 0.35), (1.4, -1.65, 2.1), PLAYER)  # a hanging cloth


def barracks(b):
    # A tent inside a stake palisade, 8 x 8 m.
    for i in range(20):
        a = i / 20 * 2 * math.pi
        if abs(math.sin(a) + 1) < 0.2:  # leave a gate on the south side
            continue
        b.cylinder(0.14, 2.2, (3.6 * math.cos(a), 3.6 * math.sin(a), 1.1), "raw_wood", segments=5)
    for x in (-1.15, 1.15):  # gateposts framing the gap, which also centre the palisade on its footprint
        b.box((0.3, 0.3, 2.8), (x, -3.6, 1.4), "dark_timber")
    b.cylinder(2.4, 3.2, (0, 0.4, 1.6), "felt", top=0.15, segments=8)
    b.cylinder(2.45, 0.5, (0, 0.4, 0.9), PLAYER, top=2.3, segments=8)  # a painted band
    b.box((1.8, 0.12, 1.2), (2.0, -1.6, 0.9), "raw_wood")  # weapon rack
    for x in (1.4, 1.9, 2.4):
        b.cylinder(0.03, 2.0, (x, -1.7, 1.0), "steel")
    banner(b, (-2.6, -2.6), 4.2)


def lumber_camp(b):
    # An open lean-to and log piles, 6 x 6 m.
    for x in (-2.0, 2.0):
        b.box((0.25, 0.25, 2.8), (x, 1.2, 1.4), "dark_timber")
        b.box((0.25, 0.25, 1.8), (x, -0.8, 0.9), "dark_timber")
    b.box((4.8, 2.6, 0.15), (0, 0.2, 2.35), "thatch", rot=(-22, 0, 0))
    for i, (x, z) in enumerate(((-1.2, 0.3), (-0.6, 0.3), (0.0, 0.3), (-0.9, 0.8), (-0.3, 0.8))):
        b.cylinder(0.28, 2.4, (x, 0.6, z), "raw_wood", rot=(90, 0, 0), segments=6)
    b.cylinder(0.45, 0.6, (1.6, -1.3, 0.3), "raw_wood", segments=8)  # chopping block
    b.box((2.0, 0.08, 0.8), (0, 1.35, 2.0), PLAYER)  # a cloth on the back wall


def mining_camp(b):
    # A timber shed over ore carts and a sluice, 6 x 6 m.
    # Shifted so its bounds centre on the footprint (the tailings stick out in front).
    with b.at((0, 0.32, 0)):
        for x in (-2.0, 2.0):
            for y in (-1.2, 1.4):
                b.box((0.25, 0.25, 2.6), (x, y, 1.3), "dark_timber")
        gable_roof(b, 4.8, 3.4, 2.5, 3.6, "thatch", y=0.1)
        b.box((4.2, 0.2, 1.6), (0, 1.5, 0.8), "raw_wood")  # back wall
        for x in (-1.0, 0.6):  # ore carts, heaped with gold
            b.box((1.0, 1.4, 0.6), (x, 0.0, 0.55), "raw_wood")
            b.box((0.8, 1.1, 0.25), (x, 0.0, 0.95), "gold_trim")
            for y in (-0.5, 0.5):
                wheel(b, 0.25, (x - 0.55, y, 0.25), "iron")
        b.box((1.2, 0.5, 0.5), (-1.6, -2.2, 0.25), "cut_stone")  # a heap of tailings
        b.box((2.0, 0.08, 0.8), (0, 1.62, 2.0), PLAYER)  # a cloth on the back wall
        banner(b, (-2.4, -1.9), 4.0)  # in front of the roof, where the camera sees it


def mill(b):
    # A timber mill house with a millstone and grain sacks by the door, 6 x 6 m.
    # Shifted so its bounds centre on the footprint (millstone and sacks stand in front).
    with b.at((0.16, 0.30, 0)):
        b.box((4.0, 3.6, 2.4), (0, 0.4, 1.2), "raw_wood")
        gable_roof(b, 4.6, 4.2, 2.6, 4.2, "thatch", y=0.4)
        b.box((1.0, 0.15, 1.6), (0, -1.45, 0.8), "dark_timber")  # door
        b.cylinder(0.9, 0.35, (-1.9, -2.2, 0.175), "cut_stone", segments=10)  # millstone
        b.cylinder(0.12, 0.2, (-1.9, -2.2, 0.45), "dark_timber", segments=6)
        for (x, y) in ((1.4, -2.0), (1.9, -2.3), (1.6, -2.6)):
            b.ball(0.38, (x, y, 0.36), "felt")  # sacks
        b.cylinder(0.08, 4.6, (-1.9, 2.2, 2.3), "raw_wood", segments=5)  # banner pole, its flag facing the camera
        b.box((0.9, 0.04, 0.6), (-1.43, 2.2, 4.3), PLAYER)


def farm(b):
    # A tilled plot in a low wattle fence, 6 x 6 m; the crop is the field's own model.
    b.box((5.8, 5.8, 0.06), (0, 0, 0.03), "dark_timber")
    for side in (-1, 1):
        b.box((5.8, 0.12, 0.35), (0, side * 2.85, 0.175), "raw_wood")
        b.box((0.12, 5.8, 0.35), (side * 2.85, 0, 0.175), "raw_wood")
    b.box((0.5, 0.06, 0.3), (2.5, -2.92, 0.5), PLAYER)  # a cloth tied to the fence


def granary(b):
    # A timber store raised on stone piers against damp and rats, a ladder to its door, 6 x 6 m.
    with b.at((0, 0.3, 0)):
        for x in (-1.8, 0.0, 1.8):
            for y in (-1.6, 1.6):
                b.box((0.45, 0.45, 0.9), (x, y, 0.45), "cut_stone")
        b.box((4.4, 4.0, 0.2), (0, 0, 1.0), "dark_timber")
        b.box((4.2, 3.8, 2.0), (0, 0, 2.1), "raw_wood")
        gable_roof(b, 4.8, 4.4, 3.1, 4.6, "thatch")
        b.box((0.9, 0.1, 1.4), (0, -1.92, 1.85), "dark_timber")  # door
        for z in (0.3, 0.7):
            b.box((0.9, 0.06, 0.06), (0, -2.35, z), "raw_wood")  # ladder rungs
        for x in (-0.42, 0.42):
            b.box((0.06, 0.06, 1.1), (x, -2.3, 0.55), "raw_wood", rot=(-20, 0, 0))
        for (x, y) in ((1.7, -2.5), (2.1, -2.0)):
            b.ball(0.35, (x, y, 0.35), "felt")  # sacks
        banner(b, (-2.5, -2.2), 4.5)


def wooden_fence(b):
    # One 2 m piece of stake fence: a cluster of sharpened stakes filling the cell, the same from
    # every side — buildings are not turned, so a piece must join its neighbours whichever way the
    # line runs.
    for i, (x, y) in enumerate(((-0.7, -0.7), (0.0, -0.75), (0.7, -0.7), (-0.75, 0.0), (0.0, 0.0), (0.75, 0.0), (-0.7, 0.7), (0.0, 0.75), (0.7, 0.7))):
        h = 1.3 + 0.15 * (i % 3)
        b.cylinder(0.32, h, (x, y, h / 2), "raw_wood", segments=6)  # thick enough to touch: a barrier
        b.cylinder(0.32, 0.35, (x, y, h + 0.175), "raw_wood", segments=6, top=0.0)
    b.box((0.4, 0.04, 0.3), (0.0, -0.93, 1.0), PLAYER)  # a painted tag on the stake facing the camera


def watch_tower(b):
    # A timber lookout on four legs, a railed platform at 4 m, one cell.
    for x in (-0.7, 0.7):
        for y in (-0.7, 0.7):
            b.box((0.22, 0.22, 4.2), (x, y, 2.1), "dark_timber")
    b.box((1.9, 1.9, 0.2), (0, 0, 4.2), "raw_wood")
    for side in (-1, 1):
        b.box((1.9, 0.1, 0.6), (0, side * 0.9, 4.6), "raw_wood")
        b.box((0.1, 1.9, 0.6), (side * 0.9, 0, 4.6), "raw_wood")
    b.cylinder(1.3, 1.0, (0, 0, 5.4), "thatch", top=0.0, segments=4, rot=(0, 0, 45))
    b.box((0.6, 0.04, 0.4), (0, -0.96, 4.6), PLAYER)


def arrow_tower(b):
    # A taller timber tower with a closed fighting gallery and arrow slits, one cell.
    b.box((1.8, 1.8, 0.5), (0, 0, 0.25), "cut_stone")
    b.box((1.5, 1.5, 4.6), (0, 0, 2.8), "raw_wood")
    for z in (1.4, 3.0):
        b.box((1.56, 1.56, 0.14), (0, 0, z), "dark_timber")
    b.box((2.0, 2.0, 1.1), (0, 0, 5.6), "dark_timber")  # the gallery, overhanging
    for x in (-0.5, 0.0, 0.5):
        b.box((0.12, 0.04, 0.5), (x, -1.02, 5.6), "iron")  # arrow slits
    b.cylinder(1.6, 1.4, (0, 0, 6.85), "roof_tile", top=0.0, segments=4, rot=(0, 0, 45))
    b.box((0.8, 0.04, 0.5), (0, -1.03, 4.4), PLAYER)


def wooden_wall(b):
    # One 2 m piece of palisade: a ring of tall sharpened logs filling the cell, the same from
    # every side (buildings are not turned), a walkway inside.
    for i, (x, y) in enumerate(((-0.7, -0.7), (0.0, -0.75), (0.7, -0.7), (-0.75, 0.0), (0.75, 0.0), (-0.7, 0.7), (0.0, 0.75), (0.7, 0.7))):
        h = 2.8 + 0.2 * (i % 2)
        b.cylinder(0.34, h, (x, y, h / 2), "raw_wood", segments=6)
        b.cylinder(0.34, 0.4, (x, y, h + 0.2), "raw_wood", segments=6, top=0.0)
    b.box((1.2, 1.2, 0.2), (0, 0, 2.2), "dark_timber")  # walkway
    b.box((0.5, 0.04, 0.5), (0.0, -1.1, 2.0), PLAYER)


def wooden_gate(b):
    # A palisade gate, one cell: two tall gateposts joined by a lintel, the plank doors between,
    # a banner over it. The same from every side, so it sits in a wall running either way.
    for x in (-0.8, 0.8):
        for y in (-0.8, 0.8):
            b.cylinder(0.26, 3.6, (x, y, 1.8), "dark_timber", segments=6)
    for y in (-0.8, 0.8):
        b.box((1.9, 0.3, 0.3), (0, y, 3.3), "dark_timber")
    for x in (-0.8, 0.8):
        b.box((0.3, 1.9, 0.3), (x, 0, 3.3), "dark_timber")
    b.box((1.3, 1.3, 0.12), (0, 0, 2.4), "raw_wood")  # the planked roof of the gateway
    b.box((0.9, 0.04, 0.7), (0, -0.98, 2.7), PLAYER)


def archery_range(b):
    # An open timber shed with targets in front, 8 x 8 m; shifted so its bounds centre.
    with b.at((-0.19, -0.37, 0)):
        b.box((6.4, 3.0, 2.4), (0, 1.6, 1.2), "raw_wood")
        gable_roof(b, 7.0, 3.6, 2.5, 3.8, "thatch", y=1.6)
        for x in (-2.4, 0.0, 2.4):
            b.cylinder(0.5, 0.12, (x, -2.6, 1.2), "felt", rot=(90, 0, 0), segments=10)  # targets
            b.cylinder(0.25, 0.14, (x, -2.6, 1.2), "berry", rot=(90, 0, 0), segments=8)
            b.box((0.12, 0.12, 1.6), (x, -2.5, 0.8), "dark_timber")
        b.box((1.6, 0.6, 1.2), (-2.6, 0.0, 0.6), "dark_timber")  # bow rack
        banner(b, (3.2, -0.6), 4.5)


def stable(b):
    # A long stable with stalls open to the front and a hay rick, 8 x 8 m.
    with b.at((0, 0.2, 0)):
        b.box((6.8, 3.4, 2.6), (0, 1.2, 1.3), "raw_wood")
        gable_roof(b, 7.4, 4.0, 2.7, 4.2, "thatch", y=1.2)
        for x in (-2.2, 0.0, 2.2):
            b.box((1.6, 0.1, 1.8), (x, -0.52, 0.9), "dark_timber")  # stall openings
        b.cylinder(1.0, 1.6, (2.6, -2.6, 0.8), "thatch", top=0.7, segments=8)  # hay
        for x in (-3.2, -1.2):
            b.box((0.1, 2.4, 1.0), (x, -2.4, 0.5), "dark_timber")  # paddock rails
        banner(b, (-3.4, -0.2), 4.5)


def blacksmith(b):
    # A stone forge with a smoking chimney, an anvil under a lean-to, 6 x 6 m.
    b.box((4.0, 3.4, 2.4), (0, 0.6, 1.2), "cut_stone")
    gable_roof(b, 4.6, 4.0, 2.5, 3.8, "roof_tile", y=0.6)
    b.box((0.8, 0.8, 2.4), (1.4, 1.4, 3.8), "grey_ashlar")  # chimney
    b.box((2.4, 1.6, 0.1), (-0.6, -1.9, 2.0), "thatch", rot=(-15, 0, 0))  # lean-to roof
    for x in (-1.7, 0.5):
        b.box((0.14, 0.14, 2.0), (x, -2.6, 1.0), "dark_timber")
    b.box((0.7, 0.35, 0.3), (-0.6, -2.0, 0.75), "iron")  # anvil
    b.box((0.4, 0.4, 0.6), (-0.6, -2.0, 0.3), "dark_timber")
    b.box((0.7, 0.04, 0.5), (1.2, -1.15, 1.7), PLAYER)


def market(b):
    # Stalls under awnings in the owner's colour around a well, 8 x 8 m; shifted so its bounds centre.
    with b.at((0, -0.35, 0)):
        for (x, y) in ((-2.4, -2.0), (0.0, -2.4), (2.4, -2.0), (-2.6, 1.8), (2.6, 1.8)):
            b.box((1.8, 0.9, 0.9), (x, y, 0.45), "raw_wood")
            for dx in (-0.8, 0.8):
                b.cylinder(0.05, 2.0, (x + dx, y + 0.35, 1.0), "dark_timber", segments=4)
            b.box((2.0, 1.2, 0.08), (x, y, 2.0), PLAYER, rot=(-8, 0, 0))
            b.box((1.4, 0.5, 0.25), (x, y - 0.1, 1.0), "gold_trim")
        b.box((3.0, 2.4, 2.4), (0, 2.2, 1.2), "plaster")  # the counting house
        gable_roof(b, 3.6, 3.0, 2.5, 3.5, "roof_tile", y=2.2)
        b.cylinder(0.6, 0.6, (0, -0.2, 0.3), "cut_stone", segments=8)


# --- the kingdom age (design document, section 3): a stone footing under every building, painted
# timbers, shingle or tile roofs, banners -----------------------------------------------------------

def house_kingdom(b):
    # The hut grown into a cottage on a stone footing, 4 x 4 m.
    b.box((3.6, 3.6, 0.6), (0, 0, 0.3), "cut_stone")
    b.box((3.2, 3.2, 2.0), (0, 0, 1.6), "plaster")
    for x in (-1.55, 1.55):
        b.box((0.16, 3.25, 2.0), (x, 0, 1.6), "dark_timber")  # painted corner posts
    b.box((3.25, 0.16, 0.16), (0, -1.6, 2.5), "dark_timber")
    b.cylinder(2.7, 1.7, (0, 0, 3.45), "roof_tile", top=0.0, segments=4, rot=(0, 0, 45))
    b.box((0.9, 0.15, 1.5), (0, -1.62, 1.35), "dark_timber")
    b.box((0.7, 0.04, 0.5), (1.1, -1.66, 2.1), PLAYER)  # a painted shield over the window


def town_center_kingdom(b):
    # The timber hall on a stone platform, its roof tiled, banners on both sides; 10 x 10 m.
    b.box((9.6, 9.6, 0.6), (0, 0, 0.3), "cut_stone")
    b.box((7.2, 5.0, 2.8), (0, 0.6, 2.0), "plaster")
    for x in (-3.5, -1.2, 1.2, 3.5):
        b.box((0.22, 5.05, 2.8), (x, 0.6, 2.0), "dark_timber")
    gable_roof(b, 7.8, 5.6, 3.4, 5.9, "roof_tile", y=0.6)
    b.box((1.4, 0.2, 2.0), (0, -1.95, 1.6), "dark_timber")  # door
    b.box((1.2, 1.2, 1.4), (2.0, 2.0, 6.2), "cut_stone")  # a stone chimney through the roof
    for x in (-3.2, 3.2):
        b.box((0.3, 0.3, 3.4), (x, -2.2, 2.3), "dark_timber")
    b.box((7.6, 1.4, 0.15), (0, -2.6, 3.8), PLAYER)
    banner(b, (3.6, -4.2), 6.0, (1.3, 0.9))
    banner(b, (-4.4, -4.2), 6.0, (1.3, 0.9))


# --- the empire age (design document, section 3: stone): ashlar walls, tiled and leaded roofs ------

def crenellate(b: Builder, length, at, z, along_x=True, swatch="grey_ashlar", step=0.8):
    """A row of merlons `length` long centred on `at`, their feet at height `z`."""
    n = max(2, int(length / step))
    for i in range(n):
        o = -length / 2 + (i + 0.5) * length / n
        loc = (at[0] + o, at[1], z + 0.25) if along_x else (at[0], at[1] + o, z + 0.25)
        b.box((0.4, 0.5, 0.5) if along_x else (0.5, 0.4, 0.5), loc, swatch)


def castle(b):
    # A square keep in a curtain wall with four corner towers and a gatehouse, 14 x 14 m.
    half = 5.6
    for side in (-1, 1):
        b.box((11.2, 1.0, 4.0), (0, side * half, 2.0), "cut_stone")  # curtain walls
        b.box((1.0, 11.2, 4.0), (side * half, 0, 2.0), "cut_stone")
        crenellate(b, 9.6, (0, side * half), 4.0)
        crenellate(b, 9.6, (side * half, 0), 4.0, along_x=False)
    for x in (-half, half):
        for y in (-half, half):
            b.cylinder(1.2, 6.0, (x, y, 3.0), "grey_ashlar", segments=8)
            b.cylinder(1.35, 1.6, (x, y, 6.8), "roof_tile", top=0.0, segments=8)
    b.box((5.6, 5.6, 7.5), (0, 0.8, 3.75), "grey_ashlar")  # the keep
    crenellate(b, 5.2, (0, 0.8 - 2.6), 7.5)
    crenellate(b, 5.2, (0, 0.8 + 2.6), 7.5)
    crenellate(b, 5.2, (-2.6, 0.8), 7.5, along_x=False)
    crenellate(b, 5.2, (2.6, 0.8), 7.5, along_x=False)
    b.box((3.4, 1.8, 5.0), (0, -half, 2.5), "grey_ashlar")  # the gatehouse
    b.box((1.8, 0.2, 2.6), (0, -half - 0.92, 1.3), "dark_timber")  # its gate
    for x in (-1.2, 1.2):
        b.box((1.2, 0.04, 2.0), (x * 1.9, -half - 0.52, 2.6), PLAYER)  # banners hung on the wall
    banner(b, (0, 0.8), 10.5, (1.6, 1.0))


def university(b):
    # A stone hall with a tiled roof, a domed tower and a cloister front, 8 x 8 m; shifted so its
    # bounds centre.
    with b.at((0, -0.6, 0)):
        _university(b)


def _university(b):
    b.box((7.0, 4.6, 3.6), (0, 1.0, 1.8), "plaster")
    b.box((7.2, 4.8, 0.4), (0, 1.0, 0.2), "cut_stone")
    gable_roof(b, 7.6, 5.2, 3.6, 5.4, "roof_tile", y=1.0)
    for x in (-2.6, -1.3, 0.0, 1.3, 2.6):
        b.cylinder(0.18, 2.4, (x, -1.8, 1.2), "cut_stone", segments=6)  # the cloister's columns
    b.box((7.0, 1.2, 0.3), (0, -1.8, 2.55), "cut_stone")
    b.box((1.8, 1.8, 6.4), (2.6, 2.4, 3.2), "cut_stone")  # the tower
    b.dome(1.0, (2.6, 2.4, 6.4), "lead_dome", segments=8, rings=3)
    b.box((1.6, 0.04, 1.0), (-1.6, -1.25, 3.0), PLAYER)


def temple(b):
    # A stone sanctuary under a dome, a porch of columns in front, 8 x 8 m.
    b.box((7.4, 7.4, 0.5), (0, 0, 0.25), "cut_stone")
    b.box((5.6, 5.0, 3.8), (0, 0.8, 2.4), "whitewash")
    b.cylinder(2.2, 0.6, (0, 0.8, 4.6), "cut_stone", segments=10)  # the drum
    b.dome(2.1, (0, 0.8, 4.9), "lead_dome", segments=10, rings=4)
    for x in (-2.2, -0.75, 0.75, 2.2):
        b.cylinder(0.2, 3.0, (x, -2.6, 2.0), "whitewash", segments=6)
    b.box((5.6, 1.4, 0.4), (0, -2.4, 3.7), "cut_stone")
    b.box((1.2, 0.2, 2.2), (0, -1.75, 1.6), "dark_timber")
    b.box((1.4, 0.04, 0.9), (0, -3.12, 3.0), PLAYER)


def kulliye(b):
    # The Ottoman temple: a domed hall with a slender minaret and a portico of small domes, 8 x 8 m.
    b.box((7.4, 7.4, 0.5), (0, 0, 0.25), "cut_stone")
    b.box((5.4, 4.6, 3.6), (0, 1.0, 2.3), "whitewash")
    b.cylinder(2.1, 0.5, (0, 1.0, 4.35), "whitewash", segments=10)
    b.dome(2.0, (0, 1.0, 4.6), "lead_dome", segments=10, rings=4)
    for x in (-1.8, 0.0, 1.8):
        b.dome(0.8, (x, -2.2, 3.0), "lead_dome", segments=8, rings=2)
        b.box((1.7, 1.7, 2.8), (x, -2.2, 1.6), "whitewash")
    b.cylinder(0.4, 8.5, (3.2, 3.0, 4.25), "whitewash", segments=8)  # the minaret
    b.cylinder(0.55, 0.3, (3.2, 3.0, 6.5), "cut_stone", segments=8)  # its balcony
    b.cylinder(0.42, 1.6, (3.2, 3.0, 9.3), "lead_dome", top=0.0, segments=8)
    b.box((1.2, 0.04, 0.8), (0, -3.07, 2.2), PLAYER)


def wonder(b):
    # Everyone's wonder until each nation has its own (section 6): a monument on a stepped
    # platform, a great lead dome on a gilded band over a square hall, four corner towers and a
    # tall portal, 16 x 16 m.
    b.box((15.6, 15.6, 0.6), (0, 0, 0.3), "cut_stone")  # the platform, in two steps
    b.box((13.6, 13.6, 0.6), (0, 0, 0.9), "grey_ashlar")
    b.box((10.0, 10.0, 6.0), (0, 0.4, 4.2), "whitewash")  # the hall
    b.box((10.4, 10.4, 0.4), (0, 0.4, 7.3), "cut_stone")  # its cornice
    b.cylinder(4.0, 1.6, (0, 0.4, 8.3), "whitewash", segments=12)  # the drum
    # The gilded band round the dome's foot, in segments: a capped ring would show gold through a
    # damaged dome's holes. What they show is the dark inside (or the drum's top, if that is gone).
    for k in range(12):
        a = math.radians(15 + 30 * k)
        b.box((2.2, 0.15, 0.25), (4.05 * math.cos(a), 0.4 + 4.05 * math.sin(a), 9.1), "gold_trim", rot=(0, 0, math.degrees(a) + 90))
    b.cylinder(3.85, 0.04, (0, 0.4, 9.25), "dark_timber", segments=12)
    b.dome(3.9, (0, 0.4, 9.2), "lead_dome", segments=12, rings=5, lantern=0.5)
    b.cylinder(0.5, 0.8, (0, 0.4, 13.4), "gold_trim", segments=8)  # the lantern
    b.cylinder(0.12, 1.6, (0, 0.4, 14.6), "gold_trim", segments=6)  # its finial
    for x in (-5.8, 5.8):
        for y in (-5.4, 6.2):
            b.cylinder(0.9, 9.0, (x, y, 5.7), "grey_ashlar", segments=8)  # corner towers
            b.cylinder(1.05, 0.4, (x, y, 10.4), "cut_stone", segments=8)
            b.cylinder(0.95, 2.6, (x, y, 11.9), "lead_dome", top=0.0, segments=8)
    b.box((3.6, 1.6, 7.6), (0, -4.6, 5.0), "cut_stone")  # the portal, standing proud of the hall
    b.box((2.0, 0.2, 4.2), (0, -5.45, 3.3), "dark_timber")  # its doors
    b.box((3.8, 0.1, 0.3), (0, -5.45, 7.6), "gold_trim")
    for x in (-3.2, 3.2):
        b.box((1.4, 0.04, 3.0), (x, -4.84, 4.8), PLAYER)  # banners either side of it
    banner(b, (0, -4.6), 11.0, (1.6, 1.0))


def foundry(b):
    # A brick casting hall with two furnace chimneys and a cannon on its carriage outside, 8 x 8 m.
    b.box((7.0, 4.6, 3.4), (0, 1.2, 1.7), "brick")
    gable_roof(b, 7.6, 5.2, 3.4, 4.8, "lead_dome", y=1.2)  # a leaded roof over the brick
    for x in (-2.4, 2.4):
        b.cylinder(0.6, 6.4, (x, 2.6, 3.2), "brick", segments=8)  # furnace chimneys
        b.cylinder(0.7, 0.3, (x, 2.6, 6.5), "iron", segments=8)
    b.box((2.0, 0.2, 2.4), (0, -1.12, 1.2), "dark_timber")  # the casting door
    # A cast cannon on its carriage before the door, its muzzle toward the camera.
    b.box((1.0, 2.2, 0.5), (-2.2, -2.2, 0.75), "dark_timber")
    for x in (-2.75, -1.65):
        b.cylinder(0.55, 0.16, (x, -2.0, 0.55), "dark_timber", rot=(0, 90, 0), segments=8)
    b.cylinder(0.38, 2.8, (-2.2, -2.4, 1.25), "iron", rot=(90, 0, 0), segments=8, top=0.28)
    b.box((1.6, 0.04, 1.0), (1.8, -1.13, 2.6), PLAYER)


def stone_wall(b):
    # One 2 m piece of curtain wall: a square of ashlar filling the cell, crenellated on every side
    # (buildings are not turned), a band in the owner's colour.
    b.box((2.0, 2.0, 3.6), (0, 0, 1.8), "grey_ashlar")
    for side in (-1, 1):
        for o in (-0.6, 0.6):
            b.box((0.5, 0.4, 0.5), (o, side * 0.8, 3.85), "grey_ashlar")
            b.box((0.4, 0.5, 0.5), (side * 0.8, o, 3.85), "grey_ashlar")
    b.box((2.04, 2.04, 0.25), (0, 0, 3.1), PLAYER)


def stone_gate(b):
    # A stone gatehouse in one cell: two piers, an arch of ashlar over the timber gate, a banner.
    for x in (-0.75, 0.75):
        b.box((0.5, 2.0, 4.2), (x, 0, 2.1), "grey_ashlar")
    b.box((2.0, 2.0, 1.2), (0, 0, 3.6), "grey_ashlar")
    for side in (-1, 1):
        b.box((1.0, 0.12, 2.8), (0, side * 0.7, 1.4), "dark_timber")  # the doors, both faces
        b.box((0.4, 0.5, 0.5), (side * 0.6, 0, 4.45), "grey_ashlar")
    b.box((1.0, 0.04, 0.8), (0, -1.02, 3.6), PLAYER)


def stone_tower(b):
    # The arrow tower in stone: a battered round tower, crenellated, a conical roof, one cell.
    b.cylinder(1.0, 0.8, (0, 0, 0.4), "cut_stone", segments=8, top=0.92)
    b.cylinder(0.9, 5.8, (0, 0, 3.7), "grey_ashlar", segments=8, top=0.85)
    b.cylinder(1.0, 0.9, (0, 0, 7.05), "grey_ashlar", segments=8)  # the gallery
    for i in range(8):
        a = (i + 0.5) / 8 * 2 * math.pi
        b.box((0.32, 0.32, 0.4), (0.85 * math.cos(a), 0.85 * math.sin(a), 7.7), "grey_ashlar")
    b.cylinder(0.75, 1.6, (0, 0, 8.3), "roof_tile", top=0.0, segments=8)
    for z in (3.0, 5.0):
        b.box((0.12, 0.04, 0.5), (0, -0.92, z), "iron")  # arrow slits
    b.box((0.8, 0.04, 0.6), (0, -0.95, 6.0), PLAYER)


# --- the sea buildings: on the shore, their land half to -X, their water half to +X (the coast map's
# sea lies east). Their lowest point is the water's surface: piles stand on it, as walls on the ground.

def piles(b: Builder, x0, x1, y0, y1, deck=0.9, step=1.6, swatch="dark_timber"):
    """A plank deck at `deck` m over the water, on a grid of piles."""
    b.box((x1 - x0, y1 - y0, 0.18), ((x0 + x1) / 2, (y0 + y1) / 2, deck), "raw_wood")
    nx, ny = max(1, round((x1 - x0) / step)), max(1, round((y1 - y0) / step))
    for i in range(nx + 1):
        for j in range(ny + 1):
            x, y = x0 + 0.15 + (x1 - x0 - 0.3) * i / nx, y0 + 0.15 + (y1 - y0 - 0.3) * j / ny
            b.cylinder(0.13, deck, (x, y, deck / 2), swatch, segments=5)


#: A hull's plan, stern (0) to bow (1): where along its length, and its half-beam's share there.
HULL_STATIONS = ((0.0, 0.62), (0.15, 0.9), (0.4, 1.0), (0.65, 0.86), (0.85, 0.48))


def hull(b: Builder, length, beam, depth, at, swatch, sheer=0.25):
    """A ship's hull along X, its bow to +X: a pointed plan narrowing to a keel below, its gunwale
    `depth` up at the waist and `sheer` higher at the bow, its bottom on `at`."""
    x0, y0, z0 = at
    xs = [x0 + (t - 0.5) * length for t, _ in HULL_STATIONS]
    half = [k * beam / 2 for _, k in HULL_STATIONS]
    rise = [sheer * abs(t - 0.4) / 0.6 for t, _ in HULL_STATIONS]
    bow = (x0 + length / 2, y0, z0 + depth + sheer)
    top = [(x, y0 - w, z0 + depth + r) for x, w, r in zip(xs, half, rise)] + [bow]
    top += [(x, y0 + w, z0 + depth + r) for x, w, r in reversed(list(zip(xs, half, rise)))]
    keel = 0.35
    bottom = [(x, y0 - w * keel, z0) for x, w in zip(xs, half)] + [(x0 + length * 0.38, y0, z0)]
    bottom += [(x, y0 + w * keel, z0) for x, w in reversed(list(zip(xs, half)))]
    m = len(top)
    faces = [tuple(range(m)), tuple(range(2 * m - 1, m - 1, -1))]
    faces += [(m + i, m + (i + 1) % m, (i + 1) % m, i) for i in range(m)]
    b.mesh(top + bottom, faces, swatch)


def boat(b: Builder, length, at, swatch="raw_wood"):
    """A small open boat along X, its bow to +X, its keel on the water."""
    x, y = at
    hull(b, length, length * 0.38, 0.5, (x, y, 0.0), swatch, sheer=0.2)
    b.box((0.2, length * 0.3, 0.1), (x, y, 0.45), "dark_timber")  # a thwart
    b.cylinder(0.06, 2.4, (x - length * 0.15, y, 1.2), "dark_timber", segments=4)  # a mast
    b.box((0.2, 0.2, 1.5), (x - length * 0.15, y, 1.9), "felt", rot=(0, 90, 0))  # its sail, furled on the yard


def building_hull(b: Builder, length, at, planks="raw_wood", ribs="dark_timber"):
    """A ship on the stocks: its hull planked to the waist, bare ribs standing over it on to the
    bow, a stem post; along X, its bow to +X."""
    x, y, z = at
    beam = length * 0.3
    hull(b, length, beam, beam * 0.45, at, planks)
    for t in (0.5, 0.62, 0.74):
        k = next(k for s, k in reversed(HULL_STATIONS) if s <= t)
        for side in (-1, 1):
            b.box((0.16, 0.16, 0.9), (x + (t - 0.5) * length, y + side * k * beam / 2, z + beam * 0.45 + 0.35), ribs)
    b.box((0.25, 0.25, 1.4), (x + length * 0.47, y, z + beam * 0.45 + 0.6), ribs, rot=(0, 14, 0))  # the stem


def harbour(b):
    # A timber storehouse on the shore, its deck on piles out over the water, a pier and a boat;
    # 8 x 8 m, its land half to -X.
    b.box((3.8, 7.6, 0.3), (-2.0, 0, 0.15), "cut_stone")  # the quay
    b.box((3.2, 4.6, 2.4), (-2.2, 0.6, 1.5), "raw_wood")  # the storehouse
    with b.at((-2.2, 0, 0)):
        gable_roof(b, 3.8, 5.2, 2.7, 4.3, "thatch", y=0.6)
    b.box((1.2, 0.15, 1.6), (-2.2, -1.72, 1.1), "dark_timber")  # its door
    piles(b, 0.0, 4.0, -1.0, 3.8)
    piles(b, 0.0, 4.0, -3.8, -3.0, deck=0.7)  # a jetty, the boat moored between
    for (x, y) in ((-3.2, -2.6), (-2.6, -3.1), (-3.4, -3.3)):
        b.cylinder(0.32, 0.8, (x, y, 0.7), "raw_wood", segments=8)  # barrels
    b.box((0.9, 0.9, 0.8), (1.0, 2.6, 1.4), "raw_wood")  # crates on the deck
    b.box((0.7, 0.7, 0.6), (1.8, 2.8, 1.3), "dark_timber")
    for (x, y) in ((3.7, 3.5), (3.7, -0.9), (3.7, -3.5)):
        b.cylinder(0.12, 1.5, (x, y, 0.75), "dark_timber", segments=5)  # mooring posts
    boat(b, 3.0, (2.3, -2.0))
    b.box((1.1, 0.5, 0.25), (1.0, 0.2, 1.12), "felt")  # a net drying on the deck
    banner(b, (-3.7, -3.6), 5.0, (1.0, 0.7))


def dockyard(b):
    # A slipway running down into the water with a hull on its stocks, a crane, a shed and timber;
    # 10 x 10 m, its land half to -X.
    b.box((4.6, 9.6, 0.3), (-2.6, 0, 0.15), "cut_stone")
    b.box((4.2, 3.4, 2.6), (-2.7, 2.9, 1.6), "raw_wood")  # the shed
    with b.at((-2.7, 0, 0)):
        gable_roof(b, 4.6, 3.8, 2.9, 4.4, "roof_tile", y=2.9)
    b.box((1.4, 0.15, 1.8), (-2.7, 1.15, 1.2), "dark_timber")
    for z in (0.4, 0.8, 1.2):
        b.box((3.4, 1.0, 0.36), (-2.8, -3.8, z), "raw_wood")  # a timber stack
    # The slipway: from the quay down into the water, a hull on its stocks along X.
    b.box((9.0, 2.6, 0.2), (0.5, -0.4, 0.36), "dark_timber", rot=(0, 3, 0))
    piles(b, 0.0, 5.0, 2.0, 5.0, deck=0.9)
    piles(b, 0.0, 5.0, -5.0, -2.6, deck=0.9)
    # The hull on its stocks, its bow out over the water: the stern half planked, the bow half bare
    # ribs on the keel.
    keel_y, keel_z = -0.4, 0.5
    building_hull(b, 7.6, (0.4, keel_y, keel_z))
    for x in (-2.2, 0.4):
        b.box((0.2, 2.8, 0.2), (x, keel_y, 0.55), "dark_timber")  # the stocks
    # A crane: a mast, a jib out over the hull, a rope.
    b.box((0.4, 0.4, 7.0), (-1.4, 1.8, 3.5), "dark_timber")
    b.box((4.6, 0.3, 0.3), (0.6, 1.8, 6.6), "dark_timber", rot=(0, -8, 0))
    b.cylinder(0.04, 4.0, (2.6, 1.8, 4.5), "felt", segments=4)
    b.box((0.5, 0.5, 0.4), (2.6, 1.8, 2.4), "iron")
    for i in range(4):
        b.cylinder(0.22, 3.6, (2.4, 3.0 + i * 0.46, 1.12), "raw_wood", rot=(0, 90, 0), segments=6)  # logs
    for (x, y) in ((1.0, -3.6), (1.7, -4.2), (3.2, -3.4)):
        b.cylinder(0.32, 0.8, (x, y, 1.4), "raw_wood", segments=8)  # barrels of pitch
    b.box((1.0, 0.9, 0.7), (2.4, -4.2, 1.35), "dark_timber")
    banner(b, (-4.6, -1.8), 5.5, (1.2, 0.8))


def coastal_tower(b):
    # A stone tower on a rock plinth at the water's edge, a brazier on its top; 4 x 4 m.
    b.box((4.0, 4.0, 0.8), (0, 0, 0.4), "cut_stone")
    b.cylinder(1.6, 1.0, (0.2, 0, 1.3), "grey_ashlar", segments=8, top=1.45)
    b.cylinder(1.35, 6.4, (0.2, 0, 5.0), "grey_ashlar", segments=8, top=1.2)
    b.cylinder(1.5, 0.8, (0.2, 0, 8.6), "grey_ashlar", segments=8)  # the gallery
    for i in range(8):
        a = (i + 0.5) / 8 * 2 * math.pi
        b.box((0.36, 0.36, 0.45), (0.2 + 1.32 * math.cos(a), 1.32 * math.sin(a), 9.2), "grey_ashlar")
    b.cylinder(0.5, 0.5, (0.2, 0, 9.3), "iron", segments=6, top=0.7)  # the brazier
    b.ball(0.45, (0.2, 0, 9.8), "gold_trim")  # its fire
    for z in (3.4, 5.6):
        b.box((0.14, 0.04, 0.6), (0.2, -1.31, z), "iron")  # arrow slits toward the land
        b.box((0.04, 0.14, 0.6), (1.51, 0, z), "iron")  # and toward the sea
    b.box((0.9, 0.04, 0.7), (0.2, -1.38, 7.4), PLAYER)
    for (x, y) in ((1.6, 1.6), (1.7, -1.5), (-1.5, 1.7)):
        b.ball(0.45, (x, y, 0.45), "cut_stone")  # rocks round the plinth


def station(b):
    # The end of a rail line: a timber station house with a tiled roof, a stone platform along its
    # front under a canopy in the owner's colour, a loading crane and goods waiting; 6 x 6 m.
    b.box((5.6, 2.0, 0.5), (0, -1.8, 0.25), "cut_stone")  # the platform
    b.box((5.0, 2.6, 2.6), (0, 1.2, 1.3), "raw_wood")  # the station house
    gable_roof(b, 5.6, 3.2, 2.6, 3.9, "roof_tile", y=1.2)
    b.box((1.0, 0.1, 1.7), (-1.2, -0.12, 1.35), "dark_timber")  # its doors
    b.box((1.6, 0.1, 1.7), (1.0, -0.12, 1.35), "dark_timber")
    b.box((5.4, 1.9, 0.1), (0, -1.75, 2.6), PLAYER, rot=(-6, 0, 0))  # the canopy
    for x in (-2.5, -0.8, 0.8, 2.5):
        b.box((0.14, 0.14, 2.2), (x, -2.55, 1.5), "dark_timber")
    # A crane at the platform's end: a post, a jib out over where the wagons stand.
    b.box((0.25, 0.25, 3.2), (2.6, -1.9, 1.6), "dark_timber")
    b.box((0.18, 1.0, 0.18), (2.6, -2.35, 3.1), "dark_timber")
    b.cylinder(0.03, 1.0, (2.6, -2.75, 2.6), "felt", segments=4)
    b.box((0.4, 0.4, 0.3), (2.6, -2.75, 2.0), "raw_wood")
    for x, y in ((-2.2, -1.5), (-1.7, -1.9)):
        b.box((0.6, 0.6, 0.5), (x, y, 0.75), "raw_wood")  # crates
    for x in (0.0, 0.5):
        b.cylinder(0.25, 0.55, (x, -1.4, 0.78), "raw_wood", segments=6)  # barrels
    b.ball(0.3, (1.4, -1.5, 0.75), "felt")  # sacks
    banner(b, (-2.6, 2.6), 5.0)


# --- the Industrial Age's (design document, section 4, "Sanayi Çağı binaları") -------------------

def factory(b):
    # A brick works under a sawtooth roof, a tall stack with an iron crown at the back corner, wide
    # doors with the owner's sign over them, goods in the yard; 8 x 8 m. The roof's glazed faces
    # look to the camera (south), not north as a mill's would: turned away they left it a flat grey
    # slab from above.
    b.box((7.2, 5.4, 3.4), (0, 0.9, 1.7), "brick")
    for i in range(3):  # the sawtooth: each tooth's steep glazed face to the front (-Y)
        y = -1.4 + i * 1.8
        b.prism([(-0.9, 0.0), (0.9, 0.0), (-0.9, 1.2)], 7.4, (0, y + 0.3, 3.4), "lead_dome", turn=90)
        b.box((7.2, 0.06, 1.1), (0, y - 0.63, 3.95), "iron")  # its glazing
    b.cylinder(0.6, 9.0, (2.7, 2.9, 4.5), "brick", segments=8, top=0.42)  # the stack
    b.cylinder(0.5, 0.35, (2.7, 2.9, 9.1), "iron", segments=8)  # its crown
    b.box((2.4, 0.12, 2.5), (-1.3, -1.85, 1.25), "dark_timber")  # the doors
    b.box((2.8, 0.08, 0.7), (-1.3, -1.9, 2.85), PLAYER)  # the sign over them
    for x in (1.0, 2.6):
        b.box((0.9, 0.06, 1.1), (x, -1.86, 1.9), "iron")  # windows
    for x, y in ((-3.1, -2.9), (-2.4, -3.3), (2.9, -3.0)):
        b.box((0.65, 0.65, 0.6), (x, y, 0.3), "raw_wood")  # crates
    for x in (0.6, 1.2):
        b.cylinder(0.26, 0.6, (x, -3.1, 0.3), "iron", segments=6)  # drums
    banner(b, (-3.4, 3.4), 6.0)


def telegraph_tower(b):
    # A tall timber tower on a 2 x 2 m footing: four posts leaning in, braced, a lookout cabin at
    # the top in the owner's colour, a mast with its signal arms and the wires' insulators; 9 m.
    for x in (-0.8, 0.8):
        for y in (-0.8, 0.8):
            b.box((0.16, 0.16, 6.2), (x * 0.82, y * 0.82, 3.1), "dark_timber", rot=(y * 3.5, -x * 3.5, 0))  # posts, leaning in
    for z in (1.6, 3.4, 5.0):
        for side in (-1, 1):
            b.box((1.6, 0.08, 0.1), (0, side * 0.72, z), "raw_wood")  # braces
            b.box((0.08, 1.6, 0.1), (side * 0.72, 0, z), "raw_wood")
    b.box((1.9, 1.9, 0.14), (0, 0, 6.1), "raw_wood")  # the platform
    b.box((1.3, 1.3, 1.2), (0, 0, 6.77), PLAYER)  # the cabin
    gable_roof(b, 1.6, 1.6, 7.37, 7.9, "roof_tile")
    b.cylinder(0.06, 2.2, (0, 0, 8.6), "dark_timber", segments=5)  # the mast
    b.box((1.6, 0.08, 0.12), (0, 0, 9.2), "dark_timber", rot=(0, 25, 0))  # signal arms
    b.box((0.08, 0.08, 0.5), (-0.7, 0, 9.4), "dark_timber")
    for x in (-0.5, 0.5):
        b.ball(0.07, (x, 0, 8.55), "whitewash")  # insulators
    b.box((0.9, 0.06, 0.5), (0.45, 0, 9.55), PLAYER)  # pennant


def star_fort(b):
    # A low bastioned fort, 14 x 14 m: stone-faced earthen walls with grass on their tops, a
    # diamond bastion at each corner with a gun looking out, a gate in the front wall, a barracks
    # and a powder house inside, the owner's flag over it.
    half = 4.4
    for side in (-1, 1):
        b.box((8.8, 1.2, 2.2), (0, side * half, 1.1), "cut_stone")  # curtains
        b.box((1.2, 8.8, 2.2), (side * half, 0, 1.1), "cut_stone")
        b.box((8.8, 1.0, 0.12), (0, side * half, 2.26), "leaf_dark")  # their grassed tops
        b.box((1.0, 8.8, 0.12), (side * half, 0, 2.26), "leaf_dark")
    for x in (-half, half):
        for y in (-half, half):
            b.box((3.5, 3.5, 2.4), (x, y, 1.2), "cut_stone", rot=(0, 0, 45))  # bastions
            b.box((3.1, 3.1, 0.12), (x, y, 2.46), "leaf_dark", rot=(0, 0, 45))
            out = math.atan2(y, x)
            b.cylinder(0.16, 1.4, (x + 0.9 * math.cos(out), y + 0.9 * math.sin(out), 2.75), "iron", rot=(0, 80, math.degrees(out)), segments=6)  # its gun
    b.box((2.0, 1.4, 2.6), (0, -half, 1.3), "grey_ashlar")  # the gatehouse
    b.box((1.2, 0.1, 1.8), (0, -half - 0.72, 0.9), "dark_timber")  # its gate
    b.box((1.8, 0.05, 0.5), (0, -half - 0.73, 2.2), PLAYER)  # the owner's board over it
    b.box((4.0, 2.2, 2.0), (0, 1.4, 1.0), "plaster")  # the barracks
    gable_roof(b, 4.4, 2.6, 2.0, 2.9, "roof_tile", y=1.4)
    b.box((1.4, 1.4, 1.4), (-1.6, -1.6, 0.7), "cut_stone")  # the powder house
    b.cylinder(1.0, 0.6, (-1.6, -1.6, 1.7), "lead_dome", segments=4, top=0.0)
    banner(b, (1.8, -1.4), 7.0, (1.4, 0.8))


BUILDINGS = {
    "town_center": town_center,
    "station": station,
    "house": house,
    "barracks": barracks,
    "lumber_camp": lumber_camp,
    "mining_camp": mining_camp,
    "mill": mill,
    "farm": farm,
    "granary": granary,
    "wooden_fence": wooden_fence,
    "watch_tower": watch_tower,
    "arrow_tower": arrow_tower,
    "wooden_wall": wooden_wall,
    "wooden_gate": wooden_gate,
    "archery_range": archery_range,
    "stable": stable,
    "blacksmith": blacksmith,
    "market": market,
    "house_kingdom": house_kingdom,
    "town_center_kingdom": town_center_kingdom,
    "castle": castle,
    "university": university,
    "temple": temple,
    "kulliye": kulliye,
    "foundry": foundry,
    "wonder": wonder,
    "stone_wall": stone_wall,
    "stone_gate": stone_gate,
    "stone_tower": stone_tower,
    "harbour": harbour,
    "dockyard": dockyard,
    "coastal_tower": coastal_tower,
    "factory": factory,
    "telegraph_tower": telegraph_tower,
    "star_fort": star_fort,
}


# --- resource nodes ---------------------------------------------------------------------------------

def tree(b):
    b.cylinder(0.3, 2.4, (0, 0, 1.2), "dark_timber", segments=6)
    b.cylinder(1.9, 2.6, (0, 0, 3.4), "leaf_dark", top=0.9, segments=7)
    b.cylinder(1.4, 2.4, (0, 0, 5.2), "leaf", top=0.0, segments=7)


def berry_bush(b):
    for (x, y, r) in ((0, -0.2, 0.8), (0.55, 0.2, 0.6), (-0.55, 0.2, 0.55)):
        b.ball(r, (x, y, r), "leaf")  # resting on the ground, not sunk into it
    for (x, y, z) in ((0.3, -0.6, 0.9), (-0.4, -0.4, 0.7), (0.7, -0.2, 0.6), (0.0, -0.7, 0.4), (-0.7, 0.1, 0.9)):
        b.ball(0.12, (x, y, z), "berry")


def deer(b):
    # A deer at 1.3x scale, lighter than a horse.
    b.box((0.4, 1.3, 0.55), (0, 0, 1.25), "deer_coat")
    for x in (-0.13, 0.13):
        for y in (-0.48, 0.5):
            b.box((0.09, 0.09, 1.0), (x, y, 0.5), "deer_coat")
    b.box((0.2, 0.25, 0.65), (0, -0.7, 1.65), "deer_coat", rot=(30, 0, 0))
    b.box((0.18, 0.42, 0.2), (0, -0.95, 1.95), "deer_coat")
    for x in (-0.1, 0.1):
        b.box((0.04, 0.04, 0.5), (x, -0.85, 2.3), "dark_timber", rot=(-15, x * 200, 0))  # antlers


def gold_mine(b):
    # A grey rock outcrop, about 3 m across, studded with gold on the side the camera sees. Each
    # boulder rests on the ground; their contact points centre on the origin.
    for (x, y, r) in ((0.0, 0.55, 1.3), (-0.9, -0.05, 0.9), (0.9, 0.05, 0.8), (0.0, -0.55, 0.7)):
        b.ball(r, (x, y, r), "grey_ashlar")
    # Big enough to read as gold, not grey rock, from the game camera.
    for (x, y, z, r) in ((0.2, -1.15, 0.9, 0.4), (-0.9, -0.8, 1.1, 0.36), (0.95, -0.6, 1.0, 0.34), (-0.2, -0.45, 2.1, 0.38), (0.5, 0.1, 2.35, 0.3), (-1.55, -0.3, 1.0, 0.3), (0.0, 0.8, 2.5, 0.32)):
        b.ball(r, (x, y, z), "gold_trim")


def _fish_school(b, spots, foam):
    """Fish backs breaking the water — silver, long and flat, each turned its own way — and
    patches of foam round them, all lying on the surface (z = 0)."""
    for (x, y, turn) in spots:
        with b.at((x, y, 0), turn, (0.22, 0.6, 0.12)):
            b.ball(1.0, (0, 0, 1.0), "steel")
        with b.at((x, y, 0), turn):
            b.prism([(-0.02, 0.2), (0.02, 0.2), (0.0, 0.42)], 0.25, (0, 0.05, 0), "iron")  # a dorsal fin
    for (x, y, r) in foam:
        b.cylinder(r, 0.03, (x, y, 0.015), "whitewash", segments=7)


def fish_shallows(b):
    # A school in the shallows, some 3 m across.
    _fish_school(
        b,
        ((0.0, 0.0, 20), (0.8, 0.5, -35), (-0.7, 0.6, 70), (-0.5, -0.8, 10), (0.7, -0.6, 110)),
        ((0.3, 0.9, 0.35), (-1.1, -0.2, 0.3), (1.1, -0.1, 0.25), (0.0, -1.2, 0.3)),
    )


def fish_shoal(b):
    # A great shoal out in the deep water, some 4 m across, the sea churning white over it.
    _fish_school(
        b,
        ((0.0, 0.0, 15), (1.0, 0.6, -30), (-0.9, 0.8, 60), (-0.6, -1.0, 5), (0.9, -0.8, 100), (1.6, -0.1, 45), (-1.6, -0.2, -60), (0.2, 1.5, 80), (0.3, -1.6, -20)),
        ((0.5, 0.6, 0.45), (-1.2, 0.1, 0.4), (1.3, 0.9, 0.35), (-0.4, -1.4, 0.4), (1.2, -1.3, 0.3), (-1.4, 1.3, 0.3), (0.0, 1.9, 0.3)),
    )


def farm_field(b):
    # Rows of ripe grain on a farm: five low ridges across the plot.
    for k in range(5):
        y = -2.0 + k * 1.0
        b.box((5.0, 0.55, 0.56), (0, y, 0.28), "thatch")
        b.box((5.0, 0.3, 0.12), (0, y, 0.56), "gold_trim")  # the ears, catching the light


# --- what an ox cart carries, set on its bed by the view -------------------------------------------

def cargo_wood(b):
    for i, (x, z) in enumerate(((-0.3, 0.16), (0.0, 0.16), (0.3, 0.16), (-0.15, 0.42), (0.15, 0.42))):
        b.cylinder(0.15, 1.2, (x, 0, z), "raw_wood", rot=(90, 0, 0), segments=6)


def cargo_food(b):
    for (x, y, z) in ((-0.3, -0.3, 0.22), (0.3, -0.3, 0.22), (-0.3, 0.3, 0.22), (0.3, 0.3, 0.22), (0.0, 0.0, 0.55)):
        b.ball(0.24, (x, y, z), "felt")


def cargo_gold(b):
    b.box((0.9, 0.6, 0.45), (0, 0, 0.225), "dark_timber")  # a chest
    b.box((0.94, 0.64, 0.08), (0, 0, 0.47), "iron")
    b.box((0.7, 0.4, 0.12), (0, 0, 0.57), "gold_trim")


PROPS = {
    "tree": tree,
    "berry_bush": berry_bush,
    "deer": deer,
    "gold_mine": gold_mine,
    "farm_field": farm_field,
    "fish_shallows": fish_shallows,
    "fish_shoal": fish_shoal,
    "cargo_wood": cargo_wood,
    "cargo_food": cargo_food,
    "cargo_gold": cargo_gold,
}


def kind_of(name: str) -> str:
    """The acceptance budget a blockout is checked against: unit, building or prop."""
    import damage

    name = damage.damaged(name)[0]
    if name in UNITS:
        return "unit"
    if name in SHIPS:
        return "ship"
    if name in BUILDINGS:
        return "building"
    if name in PROPS:
        return "prop"
    raise SystemExit(f"blockout.py: no blockout named '{name}'")


#: The buildings with damaged states (damage.py): all but the flat farm and the knee-high fence.
DAMAGED = tuple(n for n in BUILDINGS if n not in ("farm", "wooden_fence"))
#: Of a blockout's height, the share above which its faces are its upper ones.
UPPER = 0.45


def build(name: str):
    """Any blockout by name: a unit, a building or a prop, or a building's damaged state
    (`castle_damaged2`)."""
    import damage

    base, level = damage.damaged(name)
    builder = Builder()
    if base in SHIPS:
        with builder.bone("hull"):  # everything not on a mast or an oar (rigs.ship)
            SHIPS[base](builder)
    else:
        {**UNITS, **BUILDINGS, **PROPS}[base](builder)
    if level:
        top = max(v.co.z for v in builder.bm.verts)
        damage.ruin(builder, level, top * UPPER)
    obj = builder.to_object(name)
    if level:
        damage.recentre(obj)
    return obj
