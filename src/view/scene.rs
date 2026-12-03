use gizmo::prelude::*;

use super::camera::RtsCamera;
use crate::data::Palette;
use crate::sim::map::MapSpec;

/// The terrain swatch the flat test map is painted with.
const GROUND_SWATCH: &str = "grass";

/// The static scene around a match: ground, sea, sun and camera.
pub fn spawn_scene(world: &mut World, map: &MapSpec, palette: &Palette, camera: &RtsCamera) {
    let half = map.half_extent();
    let ground = match palette.terrain.iter().find(|s| s.name == GROUND_SWATCH) {
        Some(swatch) => super::albedo(swatch.colour),
        None => {
            tracing::warn!(swatch = GROUND_SWATCH, "terrain swatch missing from palette.ron; ground drawn grey");
            Vec4::new(0.2, 0.2, 0.2, 1.0)
        }
    };
    world.spawn_bundle((
        Transform::new(Vec3::new(0.0, -0.1, 0.0)).with_scale(Vec3::new(half, 0.1, half)),
        GlobalTransform::default(),
        MeshSource("standard_cube".into()),
        MaterialDesc::new().with_pbr(ground, 0.95, 0.0),
        MeshRenderer::new(),
    ));
    super::water::spawn(world, map, palette);
    // A warm afternoon sun.
    world.spawn_bundle((
        Transform::new(Vec3::ZERO).with_rotation(Quat::from_rotation_y(0.6) * Quat::from_rotation_x(-0.95)),
        GlobalTransform::default(),
        DirectionalLight::new(Vec3::new(1.0, 0.93, 0.82), 3.0, LightRole::Sun),
    ));
    world.spawn_bundle(CameraBundle {
        position: camera.eye(),
        fov: super::camera::FOV_DEG.to_radians(),
        far: 600.0,
        primary: true,
        ..Default::default()
    });
    camera.apply(world);
}
