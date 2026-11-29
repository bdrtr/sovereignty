"""Villager animations v0, on the shared human skeleton (rigs.py): idle, walk, chop, gather, build.

    blender --background --factory-startup --python tools/blender/animations.py -- [out.png]

Run as a script it renders a filmstrip — a row per clip, six poses across it — to
docs/art/villager-animations.png, for looking at. `build_models.py` uses `skin` and `animate` to
put the clips into villager.glb.

A clip is data: for each bone, keys of (frame, (x, y, z)) rotations in degrees in the bone's own
space, and for the hips a height offset in metres. Bones point along their own Y, so a turn about X
swings a limb forward or back. Clips loop: the last key repeats the first. The blockout is rigid
parts (a leg turns whole at the hip), so these are the motions the grey box can show: swinging,
bending, bobbing. 24 frames a second.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402

import blockout  # noqa: E402
import rigs  # noqa: E402
import sov  # noqa: E402

FPS = 24

#: Swings a thigh or an arm forward (toward -Y, where the figure faces) for a positive angle.
FORWARD = -1.0


def swing(*keys):
    """Keys of a forward swing about X: (frame, degrees forward)."""
    return [(f, (FORWARD * a, 0.0, 0.0)) for f, a in keys]


def bend(*keys):
    """Keys of a forward bend of the spine about X: (frame, degrees forward)."""
    return [(f, (-FORWARD * a, 0.0, 0.0)) for f, a in keys]


#: name -> (frames, {bone: keys}, hips height keys [(frame, metres)])
CLIPS = {
    # Standing, breathing: a slight rise of the chest.
    "idle": (48, {"spine": bend((0, 0), (24, -2), (48, 0)), "upper_arm.L": swing((0, 0), (24, 2), (48, 0)),
                  "upper_arm.R": swing((0, 0), (24, 2), (48, 0))}, []),
    # One stride of each leg; arms against the legs; the body dips as each foot lands.
    "walk": (24, {
        "thigh.L": swing((0, 25), (12, -25), (24, 25)),
        "thigh.R": swing((0, -25), (12, 25), (24, -25)),
        "upper_arm.L": swing((0, -20), (12, 20), (24, -20)),
        "upper_arm.R": swing((0, 20), (12, -20), (24, 20)),
    }, [(0, 0.0), (6, -0.05), (12, 0.0), (18, -0.05), (24, 0.0)]),
    # The axe goes up over the head and comes down into the trunk; the body leans into the blow.
    "chop": (24, {
        "upper_arm.R": swing((0, 30), (9, 165), (12, 170), (16, 40), (20, 30), (24, 30)),
        "upper_arm.L": swing((0, 30), (9, 120), (12, 125), (16, 45), (24, 30)),
        "spine": bend((0, 5), (9, -8), (16, 15), (24, 5)),
    }, []),
    # Bent over a bush, picking with one hand and then the other.
    "gather": (32, {
        "spine": bend((0, 35), (16, 40), (32, 35)),
        "upper_arm.L": swing((0, 60), (8, 85), (16, 60), (32, 60)),
        "upper_arm.R": swing((0, 60), (16, 60), (24, 85), (32, 60)),
    }, [(0, -0.06), (16, -0.08), (32, -0.06)]),
    # Crouched over the work, hammering with the right arm while the left holds the piece.
    "build": (16, {
        "spine": bend((0, 18), (16, 18)),
        "upper_arm.R": swing((0, 110), (6, 35), (8, 30), (16, 110)),
        "upper_arm.L": swing((0, 55), (16, 55)),
    }, [(0, -0.08), (16, -0.08)]),
}


def skin(mesh, rig):
    """Binds `mesh` to `rig`: parented, with an Armature modifier on the mesh's vertex groups."""
    mesh.parent = rig
    mod = mesh.modifiers.new("skeleton", "ARMATURE")
    mod.object = rig
    mod.use_vertex_groups = True


def unbound_vertices(mesh) -> int:
    """Vertices in no group of a deforming bone: they would stay behind when the body moves."""
    deform = {b.name for b in mesh.parent.data.bones if b.use_deform} if mesh.parent else set()
    names = {g.index: g.name for g in mesh.vertex_groups}
    return sum(1 for v in mesh.data.vertices if not any(names.get(g.group) in deform and g.weight > 0 for g in v.groups))


def animate(rig) -> list:
    """Writes every clip as an action of `rig`, each stashed on its own NLA track (so the glTF
    exporter writes them all). Returns the actions."""
    rig.animation_data_create()
    actions = []
    for name, (frames, bones, hips) in CLIPS.items():
        action = bpy.data.actions.new(name)
        action.use_fake_user = True
        rig.animation_data.action = action
        for pb in rig.pose.bones:
            pb.rotation_mode = "XYZ"
            pb.rotation_euler = (0, 0, 0)
            pb.location = (0, 0, 0)
        for bone, keys in bones.items():
            pb = rig.pose.bones[bone]
            for frame, rot in keys:
                pb.rotation_euler = [math.radians(a) for a in rot]
                pb.keyframe_insert("rotation_euler", frame=frame)
        for frame, dz in hips:
            pb = rig.pose.bones["hips"]
            pb.location = (0, dz, 0)  # the hips bone points up: its Y is the world's Z
            pb.keyframe_insert("location", frame=frame)
        action.frame_range = (0, frames)
        track = rig.animation_data.nla_tracks.new()
        track.name = name
        strip = track.strips.new(name, 0, action)
        track.mute = True
        actions.append((action, strip))
        rig.animation_data.action = None
    # Back to the rest pose: keying left the last clip's values on the bones, and the model is
    # measured (and saved) at rest.
    for pb in rig.pose.bones:
        pb.rotation_euler = (0, 0, 0)
        pb.location = (0, 0, 0)
    return [a for a, _ in actions]


def villager_on_rig(location=(0, 0, 0)):
    """A skinned villager blockout on its own copy of the human skeleton, at `location`."""
    mesh = blockout.build("villager")
    rig = rigs.armature(f"{sov.HUMAN_RIG}", rigs.HUMAN, 0.0)
    skin(mesh, rig)
    rig.location = location
    return mesh, rig


def pose_at(rig, source, action, frame):
    """Gives `rig` the pose `source` has at `frame` of `action`, as a still pose: Blender plays the
    action on `source` (its own interpolation) and the bone values are copied over."""
    source.animation_data.action = action
    source.animation_data.action_slot = action.slots[0]
    scene = bpy.context.scene
    scene.frame_set(int(frame), subframe=frame - int(frame))
    for pb in source.pose.bones:
        target = rig.pose.bones[pb.name]
        target.rotation_mode = pb.rotation_mode
        target.rotation_euler = pb.rotation_euler.copy()
        target.location = pb.location.copy()
    source.animation_data.action = None


def filmstrip(out: Path, columns=6):
    scene = sov.reset_scene()
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x, scene.render.resolution_y = 1800, 1500
    scene.view_settings.view_transform = "Standard"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    world = bpy.data.worlds.new("bg")
    world.color = sov.srgb_hex_to_linear(sov.palette()["grass"])
    scene.world = world

    # One skeleton carries the actions; every copy in the sheet holds a pose of one of them.
    _, source = villager_on_rig((0, 0, -100))
    actions = {a.name: a for a in animate(source)}
    # Seen from the side, poses run along +Y (to the right of the picture) and clips down the page.
    gap_y, gap_z = 2.6, 3.2
    for r, (name, (frames, _, _)) in enumerate(CLIPS.items()):
        z = (len(CLIPS) - 1 - r) * gap_z
        label = bpy.data.curves.new(f"label_{name}", "FONT")
        label.body = name
        label.size = 0.45
        ink = bpy.data.materials.get("label_ink") or bpy.data.materials.new("label_ink")
        ink.diffuse_color = (0.02, 0.02, 0.02, 1.0)
        label.materials.append(ink)
        label.size = 0.6
        text = bpy.data.objects.new(f"label_{name}", label)
        text.location = (0, -2.6, z + 1.0)
        text.rotation_euler = (math.radians(90), 0, math.radians(90))  # facing +X, the camera
        scene.collection.objects.link(text)
        for c in range(columns):
            mesh, rig = villager_on_rig((0, c * gap_y, z))
            mesh.name, rig.name = f"{name}_{c}", f"{name}_{c}_rig"
            pose_at(rig, source, actions[name], frames * c / columns)
    bpy.data.materials[sov.PLAYER_MATERIAL].diffuse_color = (*sov.srgb_hex_to_linear(sov.palette()["Blue"]), 1)

    cam_data = bpy.data.cameras.new("side")
    cam_data.type = "ORTHO"
    cam_data.ortho_scale = 21.0
    cam = bpy.data.objects.new("side", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam
    # From the figure's left, a little in front and above: the figure faces the left of the picture,
    # so a forward swing or bend reads as one.
    centre = Vector((0, (columns - 1) * gap_y / 2 - 1.0, (len(CLIPS) - 1) * gap_z / 2 + 1.1))
    direction = Vector((1.0, -0.3, 0.12)).normalized()
    cam.location = centre + direction * 30
    cam.rotation_euler = (-direction).to_track_quat("-Z", "Y").to_euler()
    scene.render.filepath = str(out)
    bpy.ops.render.render(write_still=True)
    print(f"rendered {out}")


def main():
    args = sov.args()
    out = Path(args[0]) if args else sov.REPO / "docs/art/villager-animations.png"
    filmstrip(out if out.is_absolute() else sov.REPO / out)


if __name__ == "__main__":
    main()
