"""The silhouette test (design document, section 10): every common unit must be told apart by its
black shape alone, seen through the game camera.

    blender --background --factory-startup --python tools/blender/silhouettes.py

Writes, under docs/art/:
  silhouettes-26m.png   black on white, the default phone height
  silhouettes-45m.png   black on white, fully zoomed out
  blockouts-colour.png  the same blockouts in atlas colours, player colour blue
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402

import blockout  # noqa: E402
import sov  # noqa: E402

OUT = sov.REPO / "docs/art"
#: Spacing between units in a row, metres.
SPACING = 4.6
#: Units turn this far from facing the camera: mostly side-on, where most of a shape is.
TURN_DEG = 55.0


def layout(scene):
    names = list(blockout.UNITS)
    rows = [names[:7], names[7:]]
    for r, row in enumerate(rows):
        y = 2.6 - r * 6.0
        for i, name in enumerate(row):
            obj = blockout.build_unit(name)
            obj.location = ((i - (len(row) - 1) / 2) * SPACING, y, 0)
            obj.rotation_euler = (0, 0, math.radians(TURN_DEG))
            label = bpy.data.curves.new(f"{name}_label", "FONT")
            label.body = name.replace("_", " ")
            label.size = 0.55
            label.align_x = "CENTER"
            text = bpy.data.objects.new(f"{name}_label", label)
            text.location = (obj.location.x, y - 2.0, 0.01)
            scene.collection.objects.link(text)


def render(scene, path, height, colour):
    sov.game_camera(scene, focus=(0, -0.4, 0), height=height, name=f"cam_{height}")
    shading = scene.display.shading
    shading.light = "STUDIO" if colour else "FLAT"
    shading.color_type = "TEXTURE" if colour else "SINGLE"
    shading.single_color = (0, 0, 0)
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    print(f"rendered {path.relative_to(sov.REPO)}")


def main():
    scene = sov.reset_scene()
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x, scene.render.resolution_y = 1920, 1080
    scene.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("white")
    world.color = (1, 1, 1)
    scene.world = world
    layout(scene)
    OUT.mkdir(parents=True, exist_ok=True)
    render(scene, OUT / "silhouettes-26m.png", sov.CAMERA_MOBILE_HEIGHT, colour=False)
    render(scene, OUT / "silhouettes-45m.png", sov.CAMERA_MAX_HEIGHT, colour=False)
    blue = sov.srgb_hex_to_linear(sov.palette()["Blue"])
    bpy.data.materials[sov.PLAYER_MATERIAL].diffuse_color = (*blue, 1)
    world.color = (0.55, 0.6, 0.45)
    render(scene, OUT / "blockouts-colour.png", sov.CAMERA_MOBILE_HEIGHT, colour=True)
    for name in blockout.UNITS:
        print(f"  {name:16} {sov.triangles(bpy.data.objects[name]):4} triangles")


if __name__ == "__main__":
    main()
