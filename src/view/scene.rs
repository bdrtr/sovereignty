use gizmo::prelude::*;

use super::camera::RtsCamera;
use crate::sim::map::MapSpec;

/// Ground colour: low saturation, so units and buildings read over it (design document, section 10).
const GROUND: Vec4 = Vec4::new(0.42, 0.45, 0.33, 1.0);

/// The static scene around a match: ground, sun and camera.
pub fn spawn_scene(world: &mut World, map: &MapSpec, camera: &RtsCamera) {
    let half = map.half_extent();
    world.spawn_bundle((
        Transform::new(Vec3::new(0.0, -0.1, 0.0)).with_scale(Vec3::new(half, 0.1, half)),
        GlobalTransform::default(),
        MeshSource("standard_cube".into()),
        MaterialDesc::new().with_pbr(GROUND, 0.95, 0.0),
        MeshRenderer::new(),
    ));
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
