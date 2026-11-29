"""A blockout taken through the whole pipeline: built in a copy of the template, given an LOD 1,
saved, then checked and exported by export_glb.py like any model.

    blender --background --factory-startup --python tools/blender/test_model.py -- [unit]

`unit` is a name from blockout.UNITS (default `villager`). Writes
assets/source/test/<unit>_blockout.blend and assets/models/test/<unit>_blockout.glb (+ _lod1.glb);
`cargo run --release --bin preview -- assets/models/test/<unit>_blockout.glb` then shows it in the
engine beside a 2.3 m reference box.
"""

import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402

import blockout  # noqa: E402
import sov  # noqa: E402
import template  # noqa: E402

#: Share of LOD 0's triangles LOD 1 keeps.
LOD1_RATIO = 0.45


def main():
    unit = (sov.args() or ["villager"])[0]
    source = sov.REPO / f"assets/source/test/{unit}_blockout.blend"
    glb = sov.REPO / f"assets/models/test/{unit}_blockout.glb"
    bpy.ops.wm.open_mainfile(filepath=str(template.OUT))
    model = bpy.data.collections["model"]
    obj = blockout.build_unit(unit)
    bpy.context.scene.collection.objects.unlink(obj)
    model.objects.link(obj)

    lod = obj.copy()
    lod.data = obj.data.copy()
    lod.name = f"{obj.name}_lod1"
    model.objects.link(lod)
    decimate = lod.modifiers.new("lod1", "DECIMATE")
    decimate.ratio = LOD1_RATIO
    bpy.context.view_layer.objects.active = lod
    bpy.ops.object.modifier_apply(modifier=decimate.name)
    lod.location.x = 0.0

    sov.save(source)
    blender = bpy.app.binary_path
    result = subprocess.run(
        [blender, "--background", str(source), "--python", str(Path(__file__).parent / "export_glb.py"), "--",
         "--kind", "unit", "--out", str(glb)],
        capture_output=True, text=True,
    )
    print("\n".join(line for line in result.stdout.splitlines() if line.startswith(("  [", "acceptance", "exported", "check"))))
    if result.returncode != 0:
        raise SystemExit("test_model.py: the acceptance check failed")


if __name__ == "__main__":
    main()
