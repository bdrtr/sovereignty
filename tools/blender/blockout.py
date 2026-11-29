"""Blockouts of the 13 common units: primitive shapes at game scale, for silhouette tests and as
the starting volume of every real model.

Blender is Z-up; a unit stands on the origin facing -Y (south, toward the game camera), so its
left is +X and its right -X, as the rigs' .L/.R bones (rigs.py): weapons in the right hand (-X),
shields and bows in the left (+X). Every part is either a palette swatch (UVs at that swatch's
atlas cell) or the player-colour slot.

    from blockout import build_unit, UNITS
    obj = build_unit("militia")
"""

import math
import sys
from pathlib import Path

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

    def __init__(self):
        self.bm = bmesh.new()
        self.uv = self.bm.loops.layers.uv.new("UVMap")
        self.cells = {name: i for i, name in enumerate(atlas.swatch_names())}

    def _finish(self, verts, swatch):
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
        verts = bmesh.ops.create_cube(self.bm, size=1.0, matrix=self._matrix(loc, rot, size))["verts"]
        self._finish(verts, swatch)

    def cylinder(self, radius, depth, loc, swatch, rot=(0, 0, 0), segments=6, top=None):
        """A prism or a frustum (`top` radius); `depth` along its local Z."""
        verts = bmesh.ops.create_cone(
            self.bm, cap_ends=True, segments=segments, radius1=radius, radius2=radius if top is None else top,
            depth=depth, matrix=self._matrix(loc, rot),
        )["verts"]
        self._finish(verts, swatch)

    def ball(self, radius, loc, swatch):
        verts = bmesh.ops.create_icosphere(self.bm, subdivisions=1, radius=radius, matrix=self._matrix(loc, (0, 0, 0)))["verts"]
        self._finish(verts, swatch)

    def to_object(self, name):
        mesh = bpy.data.meshes.new(name)
        self.bm.normal_update()
        self.bm.to_mesh(mesh)
        self.bm.free()
        mesh.materials.append(atlas_material())
        mesh.materials.append(player_material())
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.scene.collection.objects.link(obj)
        return obj


def atlas_material():
    mat = bpy.data.materials.get(sov.ATLAS_MATERIAL)
    if mat:
        return mat
    mat = bpy.data.materials.new(sov.ATLAS_MATERIAL)
    mat.use_nodes = True
    nodes = mat.node_tree.nodes
    tex = nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(str(atlas.OUT), check_existing=True)
    tex.interpolation = "Closest"
    bsdf = nodes.get("Principled BSDF")
    bsdf.inputs["Roughness"].default_value = 0.85
    mat.node_tree.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    return mat


def player_material():
    """White here; the game tints it with the owner's colour."""
    return bpy.data.materials.get(sov.PLAYER_MATERIAL) or sov.material(sov.PLAYER_MATERIAL, (1.0, 1.0, 1.0), roughness=0.7)


# --- bodies ---------------------------------------------------------------------------------------

def human(b: Builder, tunic=PLAYER, legs="dark_timber", head="skin", z=0.0, seated=False):
    """A 2.3 m figure (1.3x real scale), joints as rigs.HUMAN. Seated riders lose their legs."""
    if not seated:
        for x in (-0.11, 0.11):
            b.box((0.16, 0.16, 1.0), (x, 0, z + 0.5), legs)
    b.box((0.46, 0.26, 0.8), (0, 0, z + 1.4), tunic)
    for x in (-0.31, 0.31):
        b.box((0.12, 0.12, 0.72), (x, 0, z + 1.4), tunic)
    b.ball(0.19, (0, 0, z + 2.09), head)  # crown at 2.28 m


def horse(b: Builder, coat="horse_bay"):
    """A horse at 1.3x scale: withers about 1.95 m."""
    b.box((0.62, 1.1, 0.5), (0, 0.1, 1.7), PLAYER)  # blanket over the back and flanks
    b.box((0.55, 1.9, 0.75), (0, 0.05, 1.55), coat)
    for x in (-0.18, 0.18):
        for y in (-0.68, 0.72):
            b.box((0.14, 0.14, 1.2), (x, y, 0.6), coat)
    b.box((0.3, 0.35, 0.9), (0, -0.98, 2.0), coat, rot=(35, 0, 0))
    b.box((0.25, 0.6, 0.28), (0, -1.38, 2.32), coat)
    b.box((0.1, 0.12, 0.7), (0, 1.05, 1.45), "dark_timber", rot=(25, 0, 0))


def rider(b: Builder, tunic=PLAYER, helmet=None):
    human(b, tunic=tunic, z=0.95, seated=True)
    for x in (-0.3, 0.3):
        b.box((0.15, 0.4, 0.15), (x, -0.15, 2.0), "dark_timber")
        b.box((0.15, 0.15, 0.6), (x, -0.3, 1.75), "dark_timber")
    if helmet:
        b.cylinder(0.22, 0.3, (0, 0, 3.15), helmet, top=0.05)


def wheel(b: Builder, radius, loc, swatch="raw_wood"):
    b.cylinder(radius, 0.12, loc, swatch, rot=(0, 90, 0), segments=8)


# --- the 13 common units --------------------------------------------------------------------------

def villager(b):
    human(b, tunic=PLAYER, legs="plaster")
    b.cylinder(0.24, 0.25, (0, 0, 2.2), PLAYER, top=0.06)  # hood
    b.box((0.48, 0.28, 0.12), (0, 0, 1.0), "dark_timber")  # belt
    b.box((0.05, 0.05, 1.0), (-0.38, 0.05, 1.35), "raw_wood", rot=(0, -20, 0))  # axe haft
    b.box((0.05, 0.28, 0.2), (-0.55, 0.05, 1.8), "steel")  # axe head


def scout(b):
    horse(b, coat="horse_grey")
    rider(b, tunic=PLAYER)
    b.box((0.5, 0.06, 0.8), (0, 0.22, 2.4), PLAYER)  # cloak
    b.cylinder(0.06, 0.35, (-0.35, -0.1, 2.5), "gold_trim", rot=(90, 0, 0), top=0.02)  # horn


def militia(b):
    human(b)
    b.cylinder(0.03, 3.2, (-0.38, -0.05, 1.7), "raw_wood")
    b.cylinder(0.07, 0.3, (-0.38, -0.05, 3.45), "steel", top=0.0)


def standard_bearer(b):
    human(b)
    b.cylinder(0.035, 3.8, (-0.38, 0, 1.9), "raw_wood")
    b.box((0.9, 0.04, 0.6), (-0.85, 0, 3.4), PLAYER)


def swordsman(b):
    human(b, tunic=PLAYER, legs="iron")
    b.cylinder(0.22, 0.32, (0, 0, 2.2), "steel", top=0.08)  # helmet
    b.box((0.08, 0.75, 0.95), (0.42, -0.05, 1.3), PLAYER)  # shield, a broad plate on the left arm
    b.box((0.07, 0.03, 0.95), (-0.42, -0.1, 1.45), "steel", rot=(15, 0, 0))  # sword


def archer(b):
    human(b, tunic=PLAYER)
    b.cylinder(0.23, 0.28, (0, 0, 2.2), "felt", top=0.05)  # hood
    for i in range(5):  # bow: five staves on an arc bulging forward of the left hand
        a = math.radians(-60 + i * 30)
        b.box((0.07, 0.07, 0.5), (0.45, -0.25 - 0.35 * math.cos(a), 1.45 + 0.95 * math.sin(a)), "raw_wood", rot=(-math.degrees(a), 0, 0))
    b.cylinder(0.1, 0.7, (0.12, 0.2, 1.55), "dark_timber", rot=(-15, 0, 0))  # quiver


def light_cavalry(b):
    horse(b)
    rider(b, helmet="steel")
    b.box((0.7, 0.9, 0.08), (0, 0.05, 1.95), PLAYER)  # saddle cloth
    b.cylinder(0.03, 2.4, (-0.38, -0.6, 2.6), "raw_wood", rot=(30, 0, 0))


def caravan(b):
    horse(b, coat="horse_grey")
    for x in (-0.45, 0.45):
        b.box((0.35, 0.7, 0.55), (x, 0.1, 1.6), "raw_wood")  # crates
    b.box((0.7, 0.9, 0.35), (0, 0.1, 2.1), PLAYER)  # covered bundle


def heavy_cavalry(b):
    horse(b)
    b.box((0.8, 2.1, 0.95), (0, 0.05, 1.35), PLAYER)  # caparison
    rider(b, tunic="steel", helmet="steel")
    b.box((0.07, 0.5, 0.7), (0.4, -0.1, 2.5), PLAYER)  # shield
    b.cylinder(0.045, 3.6, (-0.38, -1.3, 2.45), "raw_wood", rot=(80, 0, 0))  # lance


def ram(b):
    for x in (-0.85, 0.85):
        for y in (-1.1, 1.1):
            wheel(b, 0.4, (x, y, 0.4))
    b.box((1.6, 3.0, 0.15), (0, 0, 0.75), "raw_wood")
    for x in (-0.6, 0.6):  # roof, two pitched planks
        b.box((1.1, 3.2, 0.1), (x * 0.75, 0, 1.6), PLAYER, rot=(0, -40 if x < 0 else 40, 0))  # painted hides
    b.cylinder(0.2, 3.6, (0, -0.6, 1.1), "dark_timber", rot=(90, 0, 0), segments=8)  # the log
    b.box((0.45, 0.2, 0.45), (0, -2.45, 1.1), "iron")  # its head
    b.box((0.08, 0.6, 0.5), (0, 1.55, 1.9), PLAYER)  # pennant


def mangonel(b):
    for x in (-0.8, 0.8):
        for y in (-0.9, 0.9):
            wheel(b, 0.38, (x, y, 0.38))
    b.box((1.4, 2.4, 0.2), (0, 0, 0.6), PLAYER)  # painted frame
    b.box((1.5, 0.08, 0.9), (0, -1.25, 1.1), PLAYER)  # mantlet
    for x in (-0.5, 0.5):
        b.box((0.15, 0.15, 1.3), (x, -0.2, 1.3), "raw_wood")
    # The throwing arm leaves the uprights' top at (y, z) = (-0.2, 1.9), back and up at 35 degrees.
    dy, dz = math.cos(math.radians(35)), math.sin(math.radians(35))
    b.box((0.14, 3.2, 0.14), (0, -0.2 + 1.6 * dy, 1.9 + 1.6 * dz), "dark_timber", rot=(35, 0, 0))  # arm
    b.box((0.45, 0.45, 0.3), (0, -0.2 + 3.2 * dy, 1.9 + 3.2 * dz), "iron")  # bucket
    b.box((0.5, 0.06, 0.4), (0.7, -1.0, 1.0), PLAYER)


def priest(b):
    b.cylinder(0.5, 1.5, (0, 0, 0.75), PLAYER, top=0.25, segments=8)  # robe
    b.box((0.46, 0.26, 0.65), (0, 0, 1.5), PLAYER)
    b.box((0.16, 0.06, 0.9), (0, -0.14, 1.35), "gold_trim")  # stole
    b.ball(0.19, (0, 0, 2.09), "skin")
    b.cylinder(0.03, 2.7, (-0.38, -0.05, 1.35), "raw_wood")
    b.ball(0.12, (-0.38, -0.05, 2.8), "gold_trim")


def cannon(b):
    for x in (-0.55, 0.55):
        wheel(b, 0.55, (x, 0.1, 0.55))
    b.box((0.5, 1.8, 0.3), (0, 0.6, 0.5), PLAYER, rot=(-12, 0, 0))  # painted trail
    b.box((1.0, 0.5, 0.35), (0, -0.1, 0.75), PLAYER)  # carriage cheeks
    b.cylinder(0.2, 2.2, (0, -0.4, 0.95), "iron", rot=(80, 0, 0), segments=8, top=0.15)
    b.box((0.06, 0.5, 0.35), (0.62, 0.1, 1.2), PLAYER)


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
}


def build_unit(name: str):
    builder = Builder()
    UNITS[name](builder)
    return builder.to_object(name)
