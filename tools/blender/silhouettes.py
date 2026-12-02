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


#: Units in a row, rows on a page, and the rows' spacing, metres: what the game camera holds at
#: 26 m. More units than a page takes go on further pages (`silhouettes-26m-2.png` …).
PER_ROW = 6
ROWS = 3
ROW_SPACING = 5.8


def pages() -> list[list[str]]:
    names = list(blockout.UNITS)
    return [names[i:i + PER_ROW * ROWS] for i in range(0, len(names), PER_ROW * ROWS)]


def layout(scene, names):
    rows = [names[i:i + PER_ROW] for i in range(0, len(names), PER_ROW)]
    for r, row in enumerate(rows):
        y = (len(rows) - 1) / 2 * ROW_SPACING - r * ROW_SPACING + 0.6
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
    OUT.mkdir(parents=True, exist_ok=True)
    for k, names in enumerate(pages()):
        for obj in list(scene.collection.objects):
            if obj.type in ("MESH", "FONT"):
                bpy.data.objects.remove(obj)
        layout(scene, names)
        page = "" if k == 0 else f"-{k + 1}"
        world.color = (1, 1, 1)
        render(scene, OUT / f"silhouettes-26m{page}.png", sov.CAMERA_MOBILE_HEIGHT, colour=False)
        render(scene, OUT / f"silhouettes-45m{page}.png", sov.CAMERA_MAX_HEIGHT, colour=False)
        blue = sov.srgb_hex_to_linear(sov.palette()["Blue"])
        bpy.data.materials[sov.PLAYER_MATERIAL].diffuse_color = (*blue, 1)
        world.color = (0.55, 0.6, 0.45)
        render(scene, OUT / f"blockouts-colour{page}.png", sov.CAMERA_MOBILE_HEIGHT, colour=True)
        for name in names:
            print(f"  {name:20} {sov.triangles(bpy.data.objects[name]):4} triangles")


if __name__ == "__main__":
    main()
