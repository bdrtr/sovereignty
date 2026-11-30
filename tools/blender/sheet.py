"""Renders blockouts side by side through the game camera, in atlas colours (player colour blue).

    blender --background --factory-startup --python tools/blender/sheet.py -- <out.png> <name> [name ...]

For looking at a set of models together, as the player will see them.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402
from bpy_extras.object_utils import world_to_camera_view  # noqa: E402
from mathutils import Vector  # noqa: E402

import blockout  # noqa: E402
import sov  # noqa: E402

#: Space left between neighbours, metres.
GAP = 2.0
#: Models per row.
PER_ROW = 4


def main():
    args = sov.args()
    if len(args) < 2:
        raise SystemExit("usage: sheet.py -- <out.png> <name> [name ...]")
    out = Path(args[0]) if Path(args[0]).is_absolute() else sov.REPO / args[0]
    scene = sov.reset_scene()
    render_sheet(scene, [blockout.build(name) for name in args[1:]], out)


def render_sheet(scene, objs, out: Path, per_row: int = PER_ROW):
    """Lays `objs` out in rows of `per_row` and renders them through the game camera to `out`."""
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x, scene.render.resolution_y = 1920, 1080
    scene.view_settings.view_transform = "Standard"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    world = bpy.data.worlds.new("ground")
    world.color = sov.srgb_hex_to_linear(sov.palette()["grass"])
    scene.world = world

    # Rows of at most per_row, each as deep as its deepest model, the whole set centred.
    rows = [objs[i:i + per_row] for i in range(0, len(objs), per_row)]

    def size(o):
        xs, ys = [c[0] for c in o.bound_box], [c[1] for c in o.bound_box]
        return max(xs) - min(xs), max(ys) - min(ys)

    widths = [sum(size(o)[0] for o in row) + GAP * (len(row) - 1) for row in rows]
    depths = [max(size(o)[1] for o in row) for row in rows]
    y = (sum(depths) + GAP * (len(rows) - 1)) / 2
    for row, width, depth in zip(rows, widths, depths):
        x = -width / 2
        y -= depth / 2
        for o in row:
            w = size(o)[0]
            o.location = Vector((x + w / 2, y, 0))
            x += w + GAP
        y -= depth / 2 + GAP
    bpy.data.materials[sov.PLAYER_MATERIAL].diffuse_color = (*sov.srgb_hex_to_linear(sov.palette()["Blue"]), 1)
    # The game camera's angle, raised until every model's every corner is in frame (past the game's
    # own height range if it must: this is a contact sheet, not a game view).
    bpy.context.view_layer.update()  # the new locations into matrix_world before reading it
    corners = [o.matrix_world @ Vector(c) for o in objs for c in o.bound_box]
    height = sov.CAMERA_MIN_HEIGHT
    while True:
        cam = sov.game_camera(scene, focus=(0, 0, 0), height=height)
        bpy.context.view_layer.update()
        if all(0.03 <= v.x <= 0.97 and 0.03 <= v.y <= 0.97 for v in (world_to_camera_view(scene, cam, c) for c in corners)) or height > 500:
            break
        bpy.data.objects.remove(cam)
        height *= 1.1
    out.parent.mkdir(parents=True, exist_ok=True)
    scene.render.filepath = str(out)
    bpy.ops.render.render(write_still=True)
    print(f"rendered {out}")


if __name__ == "__main__":
    main()
