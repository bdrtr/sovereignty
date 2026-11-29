"""The template every model starts from: assets/source/template.blend.

    blender --background --factory-startup --python tools/blender/template.py

It holds:
  * metric units, 1 unit = 1 m, and a viewport grid of 2 m cells (the game's grid);
  * `game_camera_phone` (26 m) and `game_camera_pc` (30 m): the game's exact view, read from
    src/view/camera.rs — look through them before calling a model finished;
  * a `reference` collection, never exported: a villager blockout (2.3 m), the footprints of a house
    (4 x 4), a town center (10 x 10) and a castle (14 x 14), and a warm afternoon sun;
  * an empty `model` collection: what export_glb.py exports;
  * the two materials a model may use: `atlas` (the shared palette atlas) and `player_colour`.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bmesh  # noqa: E402
import bpy  # noqa: E402

import blockout  # noqa: E402
import sov  # noqa: E402

OUT = sov.REPO / "assets/source/template.blend"


def footprint(name, size, collection):
    """A wire rectangle on the ground: where a building of that size stands."""
    bm = bmesh.new()
    w, d = size[0] / 2, size[1] / 2
    verts = [bm.verts.new(v) for v in ((-w, -d, 0.02), (w, -d, 0.02), (w, d, 0.02), (-w, d, 0.02))]
    for i in range(4):
        bm.edges.new((verts[i], verts[(i + 1) % 4]))
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    collection.objects.link(obj)
    return obj


def main():
    scene = sov.reset_scene()
    reference = bpy.data.collections.new("reference")
    model = bpy.data.collections.new("model")
    scene.collection.children.link(reference)
    scene.collection.children.link(model)

    villager = blockout.build_unit("villager")
    villager.name = "ref_villager_2.3m"
    scene.collection.objects.unlink(villager)
    reference.objects.link(villager)
    villager.location = (-3.0, 0, 0)
    villager.hide_select = True

    for name, size, x in (("house", sov.SCALE["house"], 6), ("town_center", sov.SCALE["town_center"], 18), ("castle", sov.SCALE["castle"], 34)):
        fp = footprint(f"ref_footprint_{name}_{size[0]:g}x{size[1]:g}", size, reference)
        fp.location = (x, 0, 0)
        fp.hide_select = True

    sun_data = bpy.data.lights.new("sun", "SUN")
    sun_data.energy = 3.0
    sun_data.color = (1.0, 0.93, 0.82)
    sun = bpy.data.objects.new("sun", sun_data)
    sun.rotation_euler = (math.radians(50), 0, math.radians(35))
    reference.objects.link(sun)

    for name, height in (("game_camera_phone", sov.CAMERA_MOBILE_HEIGHT), ("game_camera_pc", sov.CAMERA_START_HEIGHT)):
        cam = sov.game_camera(scene, height=height, name=name)
        scene.collection.objects.unlink(cam)
        reference.objects.link(cam)
    scene.camera = bpy.data.objects["game_camera_phone"]

    # Materials exist even before a model uses them, so the artist picks them, never makes new ones.
    blockout.atlas_material().use_fake_user = True
    blockout.player_material().use_fake_user = True

    reference.hide_render = False
    # The viewport grid in 2 m cells, in every 3D view the file opens with.
    for screen in bpy.data.screens:
        for area in screen.areas:
            for space in area.spaces:
                if space.type == "VIEW_3D":
                    space.overlay.grid_scale = sov.GRID
                    space.overlay.grid_subdivisions = 1
                    space.clip_end = 1000.0
    scene.render.resolution_x, scene.render.resolution_y = 1920, 1080
    sov.save(OUT)


if __name__ == "__main__":
    main()
