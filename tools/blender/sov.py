"""Shared rules for Sovereignty's Blender scripts.

Imported by every script in this folder. Run a script with:

    blender --background --factory-startup --python tools/blender/<script>.py -- [args]

The camera is read from the game's own source (src/view/camera.rs) so the template's view and the
game's view cannot drift apart. Budgets and scales are the design document's (sections 10 and 4).
"""

import math
import re
import sys
from pathlib import Path

import bpy

REPO = Path(__file__).resolve().parents[2]

# --- the game's camera, from src/view/camera.rs -------------------------------------------------

def _rust_const(name: str) -> float:
    source = (REPO / "src/view/camera.rs").read_text()
    match = re.search(rf"pub const {name}: f32 = ([0-9.]+);", source)
    if not match:
        raise SystemExit(f"sov.py: {name} not found in src/view/camera.rs; update the pattern")
    return float(match.group(1))


CAMERA_TILT_DEG = _rust_const("TILT_DEG")
CAMERA_FOV_DEG = _rust_const("FOV_DEG")
CAMERA_MIN_HEIGHT = _rust_const("MIN_HEIGHT")
CAMERA_MAX_HEIGHT = _rust_const("MAX_HEIGHT")
CAMERA_START_HEIGHT = _rust_const("START_HEIGHT")
#: Phones open at this height; the template frames it as the common case.
CAMERA_MOBILE_HEIGHT = 26.0

# --- the world's grid and scale (design document, sections 4 and 10) -----------------------------

GRID = 2.0
#: Reference heights and footprints, metres. Units are 1.3x real scale; buildings ~60%.
SCALE = {
    "villager_height": 2.3,
    "house": (4.0, 4.0),
    "town_center": (10.0, 10.0),
    "castle": (14.0, 14.0),
}

# --- the model acceptance checklist (design document, section 10) --------------------------------

BUDGET = {
    "unit": {"tris": 800, "lod_tris": 300},
    "ship": {"tris": 800, "lod_tris": 300},
    "building": {"tris": 3000, "lod_tris": 1000},
    "prop": {"tris": 1500, "lod_tris": 500},
}
#: The one material every model shares, sampling its nation's 1024 px palette atlas.
ATLAS_MATERIAL = "atlas"
#: The material slot the engine tints with the owner's colour (banners, shields, cloaks, caparisons).
PLAYER_MATERIAL = "player_colour"
ALLOWED_MATERIALS = {ATLAS_MATERIAL, PLAYER_MATERIAL}
#: The shared skeletons' armature object names.
HUMAN_RIG = "rig_human"
HORSE_RIG = "rig_horse"
MOUNTED_RIG = "rig_mounted"
#: How far a seated rider is raised from standing: its hips on the saddle (blockout.rider, rigs.MOUNTED).
RIDER_LIFT = 0.95


def args() -> list[str]:
    """Arguments after Blender's own `--`."""
    return sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []


def reset_scene() -> bpy.types.Scene:
    """An empty scene in metres, 1 unit = 1 m."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0
    scene.unit_settings.length_unit = "METERS"
    return scene


def game_camera(scene: bpy.types.Scene, focus=(0.0, 0.0, 0.0), height=CAMERA_MOBILE_HEIGHT, name="game_camera"):
    """A camera framed exactly as the game's: north up, tilted down, the focus at the centre.

    The game is Y-up with north at -Z; Blender is Z-up with north at +Y. The game's eye sits
    `height / tan(tilt)` south of the focus, i.e. at -Y here.
    """
    data = bpy.data.cameras.new(name)
    data.lens_unit = "FOV"
    data.sensor_fit = "VERTICAL"
    data.angle_y = math.radians(CAMERA_FOV_DEG)
    data.clip_end = 1000.0
    cam = bpy.data.objects.new(name, data)
    scene.collection.objects.link(cam)
    back = height / math.tan(math.radians(CAMERA_TILT_DEG))
    cam.location = (focus[0], focus[1] - back, focus[2] + height)
    cam.rotation_euler = (math.radians(90.0 - CAMERA_TILT_DEG), 0.0, 0.0)
    scene.camera = cam
    return cam


def material(name: str, rgb, roughness=0.8):
    """A flat Principled material (sRGB hex or linear tuple)."""
    if isinstance(rgb, str):
        rgb = srgb_hex_to_linear(rgb)
    mat = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
    bsdf.inputs["Roughness"].default_value = roughness
    mat.diffuse_color = (*rgb, 1.0)
    return mat


def srgb_hex_to_linear(hex_colour: str):
    def lin(c):
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

    h = hex_colour.lstrip("#")
    return tuple(lin(int(h[i:i + 2], 16) / 255.0) for i in (0, 2, 4))


def palette() -> dict:
    """The swatches in data/palette.ron, by name (players by their name too)."""
    text = (REPO / "data/palette.ron").read_text()
    return {name: colour for name, colour in re.findall(r'name: "([^"]+)", colour: "(#[0-9A-Fa-f]{6})"', text)}


def triangles(obj: bpy.types.Object) -> int:
    """Triangles after modifiers, as the game will draw them."""
    depsgraph = bpy.context.evaluated_depsgraph_get()
    mesh = obj.evaluated_get(depsgraph).to_mesh()
    count = sum(len(p.vertices) - 2 for p in mesh.polygons)
    obj.evaluated_get(depsgraph).to_mesh_clear()
    return count


def save(path: Path):
    path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(path), compress=True)
    print(f"saved {path.relative_to(REPO)}")
