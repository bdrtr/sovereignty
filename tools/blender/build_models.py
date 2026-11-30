"""Builds the grey-box models: each blockout through the whole pipeline — built in a copy of the
template, given an LOD 1, saved, checked and exported by export_glb.py like any model.

    blender --background --factory-startup --python tools/blender/build_models.py -- [name ...]

With no names, builds phase 1's set (five units, four buildings, three resource nodes). Writes
assets/source/blockout/<name>.blend and assets/models/blockout/<name>.glb (+ _lod1.glb). A
building's blockout must also fit the footprint data/buildings.ron gives it. Exits 1 if any model
fails.
"""

import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402

import animations  # noqa: E402
import blockout  # noqa: E402
import rigs  # noqa: E402
import sov  # noqa: E402
import template  # noqa: E402

PHASE1 = [
    "villager", "scout", "militia", "archer", "light_cavalry",
    "town_center", "house", "barracks", "lumber_camp",
    "tree", "berry_bush", "deer",
]
#: The units skinned to a shared skeleton and given their clips: animations.UNITS (the others are
#: grey boxes without a skeleton until their animations come).
ANIMATED = animations.UNITS
#: Share of LOD 0's triangles LOD 1 keeps.
LOD1_RATIO = 0.45
#: How far a building may reach past its footprint, metres (roof eaves and flags overhang a little).
FOOTPRINT_SLACK = 0.3


def footprints() -> dict:
    """`id -> (x, z)` metres from data/buildings.ron."""
    text = (sov.REPO / "data/buildings.ron").read_text()
    out = {}
    for block in text.split("id: ")[1:]:
        name = block.split('"')[1]
        m = re.search(r"footprint: \(([0-9.]+), ([0-9.]+)\)", block.split("),\n    (")[0])
        if m:
            out[name] = (float(m.group(1)), float(m.group(2)))
    return out


#: The ages a building may have its own model for: `house_kingdom` is the house's kingdom-age model
#: (src/view/models.rs picks it by its owner's age).
AGE_SUFFIXES = ("_kingdom", "_empire", "_sovereignty", "_industrial")


def base_kind(name: str) -> str:
    """The data id a model is of: `house` for `house_kingdom` and `house_kingdom_damaged2`."""
    for level in (1, 2):
        if name.endswith(f"_damaged{level}"):
            name = name[: -len(f"_damaged{level}")]
    for suffix in AGE_SUFFIXES:
        if name.endswith(suffix):
            return name[: -len(suffix)]
    return name


def fits_footprint(obj, size) -> str | None:
    """Why a building's blockout overruns its footprint, or None."""
    corners = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
    width = max(c.x for c in corners) - min(c.x for c in corners)
    depth = max(c.y for c in corners) - min(c.y for c in corners)
    if width > size[0] + FOOTPRINT_SLACK or depth > size[1] + FOOTPRINT_SLACK:
        return f"{width:.1f} x {depth:.1f} m overruns its {size[0]:g} x {size[1]:g} m footprint"
    return None


def build_one(name: str, prints: dict, make=None, folder: str = "blockout", kind: str | None = None) -> bool:
    """Builds, checks and exports model `name`: a blockout by default, or what `make(name)` builds
    (a nation's building from its kit), into `assets/{source,models}/<folder>/`."""
    kind = kind or blockout.kind_of(name)
    source = sov.REPO / f"assets/source/{folder}/{name}.blend"
    glb = sov.REPO / f"assets/models/{folder}/{name}.glb"
    bpy.ops.wm.open_mainfile(filepath=str(template.OUT))
    model = bpy.data.collections["model"]
    obj = (make or blockout.build)(name)
    bpy.context.scene.collection.objects.unlink(obj)
    model.objects.link(obj)

    if kind == "building":
        if base_kind(name) not in prints:
            print(f"  [FAIL] {name}: no footprint in data/buildings.ron")
            return False
        problem = fits_footprint(obj, prints[base_kind(name)])
        print(f"  [{'FAIL' if problem else 'ok'}] {name}: fits its footprint{' — ' + problem if problem else ''}")
        if problem:
            return False

    lod = obj.copy()
    lod.data = obj.data.copy()
    lod.name = f"{obj.name}_lod1"
    model.objects.link(lod)
    decimate = lod.modifiers.new("lod1", "DECIMATE")
    decimate.ratio = LOD1_RATIO
    bpy.context.view_layer.objects.active = lod
    bpy.ops.object.modifier_apply(modifier=decimate.name)

    # An animated unit is skinned to its shared skeleton (its parts name their bones,
    # blockout.Builder.bone) and given its clips.
    skeleton = ANIMATED[name][0] if name in ANIMATED else "none"
    if skeleton != "none":
        rig_name, bones = rigs.RIGS[skeleton]
        rig = rigs.armature(rig_name, bones, 0.0)
        bpy.context.scene.collection.objects.unlink(rig)
        model.objects.link(rig)
        animations.skin(obj, rig)
        animations.skin(lod, rig)
        clips = animations.animate(rig, ANIMATED[name][1])
        print(f"  [ok] {name}: skinned to {rig.name}, clips {', '.join(c.name for c in clips)}")

    sov.save(source)
    result = subprocess.run(
        [bpy.app.binary_path, "--background", str(source), "--python", str(Path(__file__).parent / "export_glb.py"), "--",
         "--kind", kind, "--out", str(glb), "--rig", skeleton],
        capture_output=True, text=True,
    )
    for line in result.stdout.splitlines():
        if line.startswith(("  [", "acceptance", "exported")) or "failed" in line:
            print(line)
    return result.returncode == 0


def main():
    names = sov.args() or PHASE1
    prints = footprints()
    failed = [name for name in names if not build_one(name, prints)]
    print(f"built {len(names) - len(failed)} of {len(names)}" + (f"; failed: {', '.join(failed)}" if failed else ""))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
