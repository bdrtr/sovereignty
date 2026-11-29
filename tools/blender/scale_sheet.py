"""The scale sheet: docs/art/scale-sheet.png, a side view of the reference sizes on the 2 m grid.

    blender --background --factory-startup --python tools/blender/scale_sheet.py

Footprints are the design document's (section 10). Building heights are not specified there; the
volumes are drawn at an illustrative height and labelled as such.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402

import blockout  # noqa: E402
import sov  # noqa: E402

OUT = sov.REPO / "docs/art/scale-sheet.png"
#: Illustrative heights, metres: a house, a town center and a castle at about 60% of real scale.
VOLUMES = (("house", 4.0, 6.0), ("town center", 7.0, 18.0), ("castle", 10.0, 36.0))


def label(text, x, z, size=0.7):
    curve = bpy.data.curves.new(text, "FONT")
    curve.body = text
    curve.size = size
    curve.align_x = "CENTER"
    obj = bpy.data.objects.new(text, curve)
    obj.location = (x, -2, z)
    obj.rotation_euler = (1.5708, 0, 0)  # stand the text up, facing -Y
    obj.color = (0, 0, 0, 1)
    bpy.context.scene.collection.objects.link(obj)


def block(name, size, x, colour):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(x, 0, size[2] / 2))
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = size
    obj.color = (*colour, 1)


def main():
    scene = sov.reset_scene()
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "FLAT"
    scene.display.shading.color_type = "OBJECT"
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x, scene.render.resolution_y = 2400, 900
    world = bpy.data.worlds.new("paper")
    world.color = (1, 1, 1)
    scene.world = world

    # The 2 m grid as thin posts and a ground line.
    for i in range(-6, 45, int(sov.GRID)):
        block(f"grid_{i}", (0.03, 0.03, 12.0), i, (0.85, 0.85, 0.85))
    block("ground", (52.0, 0.5, 0.05), 19.0, (0.3, 0.3, 0.3))

    for name, x in (("villager", -4.0), ("light_cavalry", -0.5)):
        obj = blockout.build_unit(name)
        obj.location = (x, 0, 0)
        obj.rotation_euler = (0, 0, 1.5708 if name == "light_cavalry" else 0)
        obj.color = (0.15, 0.25, 0.75, 1)
    label("villager 2.3 m", -4.0, -1.2, 0.5)
    label("cavalry", -0.5, -1.2, 0.5)

    for (name, height, x), key in zip(VOLUMES, ("house", "town_center", "castle")):
        w, d = sov.SCALE[key]
        block(name, (w, d, height), x, (0.72, 0.62, 0.48))
        label(f"{name} {w:g} x {d:g} m", x, -1.2)
    label("2 m grid  ·  building heights illustrative, footprints exact", 19.0, 11.0, 0.6)

    cam_data = bpy.data.cameras.new("side")
    cam_data.type = "ORTHO"
    cam_data.ortho_scale = 54.0
    cam = bpy.data.objects.new("side", cam_data)
    cam.location = (19.0, -60.0, 5.0)
    cam.rotation_euler = (1.5708, 0, 0)
    scene.collection.objects.link(cam)
    scene.camera = cam
    scene.render.filepath = str(OUT)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.render.render(write_still=True)
    print(f"rendered {OUT.relative_to(sov.REPO)}")


if __name__ == "__main__":
    main()
