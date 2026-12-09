//! `preview <model.glb>`: a model in the engine, as the game will show it — the game's camera at
//! phone height, the palette's ground and sun — beside a 2.3 m reference box (a villager's height).
//! Logs the model's measured size and how far its lowest point is from the ground at `info`.
//!
//! The last step of the asset pipeline (tools/blender/export_glb.py checks the file; this checks
//! that the engine draws it at the right size, on its pivot, in the atlas's colours).
//!
//! `preview <model.glb> --clip <name>` plays one of a rigged model's clips, looping: that the
//! engine moves the skin by its skeleton as Blender did.

use gizmo::core::input::Input;
use gizmo::prelude::*;
use gizmo::simple::{sync_transforms, SimpleAppExt, SimpleSceneState};
use sovereignty::sim::map::MapSpec;
use sovereignty::view::camera::RtsCamera;

/// The reference box stands this far to the model's left, metres.
const REFERENCE_OFFSET: f32 = -2.0;
const REFERENCE_HEIGHT: f32 = 2.3;
/// The phone's opening height (design document, section 10).
const PHONE_HEIGHT: f32 = 26.0;

fn main() {
    gizmo::core::logger::install_console_subscriber();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(model) = args.first().cloned() else {
        eprintln!("usage: preview <model.glb> [--clip <name>]");
        std::process::exit(2);
    };
    let clip = args
        .iter()
        .position(|a| a == "--clip")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let data = match sovereignty::app::load_data() {
        Ok(data) => data,
        Err(e) => {
            eprintln!("preview: {e}");
            std::process::exit(1);
        }
    };
    let result = App::<SimpleSceneState>::new("Sovereignty — model preview", 1280, 720)
        .with_simple_scene(move |scene, _state| {
            let mut camera = RtsCamera::new(Vec2::ZERO, 20.0);
            camera.height = PHONE_HEIGHT;
            sovereignty::view::spawn_scene(
                scene.world,
                &MapSpec {
                    size: 40.0,
                    sea: None,
                    river: None,
                    islands: None,
                    regions: std::borrow::Cow::Borrowed(&[]),
                    hills: std::borrow::Cow::Borrowed(&[]),
                    template: None,
                },
                &data.get().palette,
                &camera,
            );
            scene.world.insert_resource(camera);

            scene.world.spawn_bundle((
                Transform::new(Vec3::new(REFERENCE_OFFSET, REFERENCE_HEIGHT / 2.0, 0.0))
                    .with_scale(Vec3::new(0.15, REFERENCE_HEIGHT / 2.0, 0.15)),
                GlobalTransform::default(),
                MeshSource("standard_cube".into()),
                MaterialDesc::new().with_unlit(Vec4::new(0.9, 0.1, 0.9, 1.0)),
                MeshRenderer::new(),
            ));

            let loaded = SpawnCommands::new(scene.world, scene.renderer)
                .spawn_gltf(Vec3::ZERO, &model, false)
                .map(|b| b.id());
            match loaded {
                Ok(root) => match world_bounds(scene.world, root) {
                    Some((lo, hi)) => tracing::info!(
                        model = %model,
                        size_x = hi.x - lo.x,
                        height = hi.y - lo.y,
                        size_z = hi.z - lo.z,
                        lowest = lo.y,
                        "model loaded"
                    ),
                    None => tracing::error!(model = %model, "model has no meshes"),
                },
                Err(e) => tracing::error!(model = %model, "cannot load: {e:?}"),
            }
            if let Some(clip) = &clip {
                play(scene.world, clip);
            }
        })
        .replace_update(frame)
        .run();
    if let Err(e) = result {
        eprintln!("preview: {e}");
        std::process::exit(1);
    }
}

fn frame(world: &mut World, _state: &mut SimpleSceneState, dt: f32, input: &Input) {
    let window = world
        .get_resource::<WindowInfo>()
        .map_or(Vec2::new(1280.0, 720.0), |w| Vec2::new(w.width, w.height));
    if let Some(mut camera) = world.remove_resource::<RtsCamera>() {
        camera.update(input, window, dt, true, 1.0);
        camera.apply(world);
        world.insert_resource(camera);
    }
    sync_transforms(world);
}

/// Plays `clip`, looping, on every animation player in the scene; an error when none has it.
fn play(world: &mut World, clip: &str) {
    let mut found = false;
    for mut player in world
        .query_mut::<&mut gizmo::renderer::components::AnimationPlayer>()
        .iter_mut()
    {
        found |= player.play_animation_by_name(clip, 0.0, true);
    }
    if found {
        tracing::info!(clip, "playing");
    } else {
        tracing::error!(clip, "no animation player has this clip");
    }
}

/// The world-space box around every mesh under `root`.
fn world_bounds(world: &World, root: Entity) -> Option<(Vec3, Vec3)> {
    let meshes = world.query::<&Mesh>();
    let transforms = world.query::<&Transform>();
    let children = world.query::<&gizmo::core::component::Children>();
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    let mut stack = vec![(root, Mat4::IDENTITY)];
    while let Some((entity, parent)) = stack.pop() {
        let matrix = parent
            * transforms
                .get(entity)
                .map_or(Mat4::IDENTITY, |t| t.local_matrix);
        if let Some(mesh) = meshes.get(entity) {
            let (a, b) = (Vec3::from(mesh.bounds.min), Vec3::from(mesh.bounds.max));
            for corner in [
                a,
                b,
                Vec3::new(a.x, a.y, b.z),
                Vec3::new(a.x, b.y, a.z),
                Vec3::new(b.x, a.y, a.z),
                Vec3::new(a.x, b.y, b.z),
                Vec3::new(b.x, a.y, b.z),
                Vec3::new(b.x, b.y, a.z),
            ] {
                let p = matrix.transform_point3(corner);
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        if let Some(kids) = children.get(entity) {
            stack.extend(kids.0.iter().map(|&k| (k, matrix)));
        }
    }
    lo.is_finite().then_some((lo, hi))
}
