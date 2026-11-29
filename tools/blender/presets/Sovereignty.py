# glTF export preset for Sovereignty models: the same settings export_glb.py uses.
# Install: copy to ~/.config/blender/<version>/scripts/presets/operator/export_scene.gltf/
# The preset only sets the exporter; the acceptance checks run only through export_glb.py.
import bpy
op = bpy.context.active_operator

op.export_format = 'GLB'
op.use_selection = True
op.export_apply = True
op.export_yup = True
op.export_texcoords = True
op.export_normals = True
op.export_materials = 'EXPORT'
op.export_image_format = 'AUTO'
op.export_cameras = False
op.export_lights = False
op.export_animations = False
