"""Icons drawn from the models (roadmap phase 7, "Son simge seti"): a unit or a building as its own
model shows it, seen from the front and a little to the left and above, as the painted set's
icons stand, warmly lit from the top left with a cool light behind for its edge, on nothing.

    blender --background --factory-startup --python tools/blender/icons.py -- <out_dir> <name> [name ...]

Renders `<out_dir>/<name>.png` (512 px, transparent) for each name from its model:
`assets/models/blockout/<name>.glb` if there is one, else the first nation's that has it, else the
few built for their icons alone (`icon_props.py`) — the player colour in the blue the painted icons
wear. `tools/ui/model_icons.py` then crops them, edges
them and writes them to `assets/ui/icons/` at 128 and 64 px.
"""

import math
import re
import sys
from pathlib import Path

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).parent))
import icon_props  # noqa: E402
import sov  # noqa: E402

SIZE = 512
#: Where the eye stands: turned from straight ahead, raised above the horizon, degrees.
TURN = {"unit": 28.0, "building": 38.0}
RAISE = {"unit": 10.0, "building": 26.0}
MOUNTED_TURN = 64.0
#: A soldier on foot is shown from this share of its height up — the waist up, as the painted icons
#: show one.
UNIT_FROM = 0.45
#: Brighter than the game's ground light: an icon is read on dark wood.
EXPOSURE = 0.45
#: The ink line round every edge the eye sees (Freestyle), pixels at the render's size.
LINE = 2.6
INK = "#1E140C"
#: The blue the painted icons' player colour is.
PLAYER_BLUE = "#2B55B5"
#: The lights: a warm key from the top left, a soft fill, a cool rim from behind.
KEY = ((-50.0, 0.0, -35.0), "#FFE2B8", 5.0)
FILL = ((55.0, 0.0, 70.0), "#C9D6FF", 0.9)
RIM = ((-125.0, 0.0, 160.0), "#B8D4FF", 3.5)


def model_path(name: str) -> Path | None:
    models = sov.REPO / "assets/models"
    shared = models / "blockout" / f"{name}.glb"
    if shared.exists():
        return shared
    for folder in sorted(p for p in models.iterdir() if p.is_dir()):
        own = folder / f"{name}.glb"
        if own.exists():
            return own
    return None


def kind_of(name: str) -> str:
    text = (sov.REPO / "data/buildings.ron").read_text()
    return "building" if f'id: "{name}"' in text else "unit"


def building_field(name: str, field: str) -> bool:
    """Whether building `name`'s entry in buildings.ron says `field: true`."""
    text = (sov.REPO / "data/buildings.ron").read_text()
    m = re.search(r'id: "' + name + r'",(.*?)\n    \),', text, re.S)
    return bool(m) and re.search(r"\n\s*" + field + r": true", m.group(1)) is not None


def import_at(path: Path, x: float):
    """`path`'s model imported, moved `x` metres along the X axis."""
    before = set(bpy.context.scene.objects)
    bpy.ops.import_scene.gltf(filepath=str(path))
    for o in set(bpy.context.scene.objects) - before:
        if o.parent is None:
            o.location.x += x


def sun(scene, rotation, colour, strength, name):
    data = bpy.data.lights.new(name, "SUN")
    data.color = sov.srgb_hex_to_linear(colour)
    data.energy = strength
    data.angle = math.radians(8.0)
    light = bpy.data.objects.new(name, data)
    light.rotation_euler = tuple(math.radians(a) for a in rotation)
    scene.collection.objects.link(light)
    return light


def render(name: str, out: Path):
    scene = sov.reset_scene()
    path = model_path(name)
    if path is not None:
        bpy.ops.import_scene.gltf(filepath=str(path))
        # A wall's piece alone reads as a tower: a run of three; a gate between two of its wall's.
        wall = model_path(name.replace("_gate", "_wall")) if building_field(name, "gate") else None
        if building_field(name, "line"):
            for x in (-2.0, 2.0):
                import_at(path, x)
        elif wall is not None:
            for x in (-2.0, 2.0):
                import_at(wall, x)
    elif name in icon_props.PROPS:
        # Drawn without a model in the game: built here for its icon.
        import nodes

        nodes.make_prop(name, icon_props.PROPS[name])
        path = sov.REPO / "tools/blender/icon_props.py"
    else:
        print(f"{name}: no model; left out")
        return False
    # (the importer's bone shapes are meshes too, but hidden: only what is seen is framed)
    meshes = [o for o in scene.objects if o.type == "MESH" and o.visible_get()]
    if not meshes:
        print(f"{name}: the model has no mesh; left out")
        return False
    # The player colour as the painted icons wear it.
    for mat in bpy.data.materials:
        if mat.name.startswith(sov.PLAYER_MATERIAL) and mat.use_nodes:
            bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if bsdf is not None:
                bsdf.inputs["Base Color"].default_value = (*sov.srgb_hex_to_linear(PLAYER_BLUE), 1.0)
    # (an animated unit stands at its rest pose)
    for o in scene.objects:
        if o.animation_data:
            o.animation_data.action = None
    bpy.context.view_layer.update()
    corners = [o.matrix_world @ Vector(c) for o in meshes for c in o.bound_box]
    lo = Vector([min(c[i] for c in corners) for i in range(3)])
    hi = Vector([max(c[i] for c in corners) for i in range(3)])
    centre = (lo + hi) / 2

    # The eye: in front (the model's -Y is its front, as the game's north is +Y), turned and raised;
    # a rider from the side, as the painted ones are, where its horse shows.
    kind = kind_of(name)
    mounted = any(o.type == "ARMATURE" and o.name.startswith((sov.MOUNTED_RIG, sov.HORSE_RIG)) for o in scene.objects)
    turn, rise = math.radians(MOUNTED_TURN if mounted else TURN[kind]), math.radians(RAISE[kind])
    if name in icon_props.VIEWS:
        turn, rise = (math.radians(a) for a in icon_props.VIEWS[name])
    towards = Vector((math.sin(-turn) * math.cos(rise), -math.cos(turn) * math.cos(rise), math.sin(rise)))
    cam_data = bpy.data.cameras.new("icon")
    cam_data.type = "ORTHO"
    cam = bpy.data.objects.new("icon", cam_data)
    scene.collection.objects.link(cam)
    distance = (hi - lo).length * 3
    cam.location = centre + towards * distance
    cam.rotation_euler = (-towards).to_track_quat("-Z", "Y").to_euler()
    bpy.context.view_layer.update()
    # Framed to the model: its corners' widest reach across the view, a little to spare.
    view = cam.matrix_world.inverted()
    # A soldier on foot (the human rig's) from the waist up; a rider, a ship, an engine whole.
    on_foot = any(o.type == "ARMATURE" and o.name.startswith(sov.HUMAN_RIG) for o in scene.objects)
    shown = corners
    if on_foot:
        cut = lo.z + (hi.z - lo.z) * UNIT_FROM
        shown = [Vector((c.x, c.y, max(c.z, cut))) for c in corners]
    xs = [(view @ c).x for c in shown]
    ys = [(view @ c).y for c in shown]
    cam_data.ortho_scale = max(max(xs) - min(xs), max(ys) - min(ys)) * 1.08
    cam_data.shift_x = (max(xs) + min(xs)) / 2 / cam_data.ortho_scale
    cam_data.shift_y = (max(ys) + min(ys)) / 2 / cam_data.ortho_scale
    if on_foot:
        # The frame's foot at the cut, whatever its width: what is below it is left out.
        cam_data.shift_y = (min(ys) + cam_data.ortho_scale / 2) / cam_data.ortho_scale
    cam_data.clip_end = distance * 3
    scene.camera = cam

    for (rotation, colour, strength), light in zip((KEY, FILL, RIM), ("key", "fill", "rim")):
        sun(scene, rotation, colour, strength, light)
    world = bpy.data.worlds.new("sky")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs["Color"].default_value = (*sov.srgb_hex_to_linear("#5A5048"), 1.0)
    world.node_tree.nodes["Background"].inputs["Strength"].default_value = 0.6
    scene.world = world

    scene.render.engine = "BLENDER_EEVEE"
    scene.render.film_transparent = True
    scene.render.resolution_x = scene.render.resolution_y = SIZE
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.look = "None"
    scene.view_settings.exposure = EXPOSURE
    eevee = scene.eevee
    for attr, value in (("taa_render_samples", 64), ("use_gtao", True), ("gtao_distance", 1.5), ("use_shadows", True), ("use_soft_shadows", True)):
        if hasattr(eevee, attr):
            setattr(eevee, attr, value)
    # Inked, so the few faces of a low model read as drawn rather than as boxes.
    scene.render.use_freestyle = True
    scene.render.line_thickness_mode = "ABSOLUTE"
    scene.render.line_thickness = LINE
    lineset = bpy.context.view_layer.freestyle_settings.linesets[0] if bpy.context.view_layer.freestyle_settings.linesets else bpy.context.view_layer.freestyle_settings.linesets.new("ink")
    lineset.select_by_visibility = True
    lineset.select_by_edge_types = True
    lineset.select_silhouette = True
    lineset.select_border = True
    lineset.select_crease = True
    if lineset.linestyle is None:
        lineset.linestyle = bpy.data.linestyles.new("ink")
    lineset.linestyle.color = sov.srgb_hex_to_linear(INK)
    lineset.linestyle.thickness = LINE
    scene.render.filepath = str(out)
    bpy.ops.render.render(write_still=True)
    print(f"{name}: {path.relative_to(sov.REPO)} → {out}")
    return True


def main():
    args = sov.args()
    if len(args) < 2:
        raise SystemExit("usage: icons.py -- <out_dir> <name> [name ...]")
    out = Path(args[0]) if Path(args[0]).is_absolute() else sov.REPO / args[0]
    out.mkdir(parents=True, exist_ok=True)
    failed = [n for n in args[1:] if not render(n, out / f"{n}.png")]
    if failed:
        print(f"left out: {', '.join(failed)}")


if __name__ == "__main__":
    main()
