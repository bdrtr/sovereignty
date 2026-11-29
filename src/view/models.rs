//! Objects drawn as their models: `<kind>.glb` from the models directory, in place of the
//! placeholder shapes — units skinned and animated (tools/blender/animations.py), buildings and
//! resource nodes still.
//!
//! A view gets a model child — a `GltfModel` the engine builds on its next drawn frame — when
//! [`Models`] has a file for its kind. A unit's or a building's takes its owner's colour on the part
//! named `player_colour` (the material the art pipeline leaves white for that). A unit's, each
//! frame, also turns toward where the unit is going — or, standing, toward what it works or fights —
//! and plays the clip the simulation's state calls for: working → `chop`, `gather` or `build`; fighting → `attack`; moving → `walk`; else `idle`. A
//! dead unit plays `death` once and lies as it ends. A building going up rises with its view's
//! root, as the box did.
//!
//! Without [`Models`] (the headless test, a tool) everything stays a box.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use gizmo::core::component::Children;
use gizmo::core::hierarchy::HierarchyExt;
use gizmo::physics::components::Velocity;
use gizmo::prelude::*;
use gizmo::renderer::components::{AnimationPlayer, Material};
use gizmo::renderer::gltf_model::GltfModel;

use crate::data::Resource;
use crate::sim::{Combat, SimIndex, SimResource, Task, Worker};

/// The material a model leaves for its owner's colour (sov.PLAYER_MATERIAL in tools/blender).
const PLAYER_MATERIAL: &str = "player_colour";
/// Faster than this, metres a second, a unit walks rather than stands.
const WALKING: f32 = 0.3;
/// How fast a model turns toward where it is going, radians a second.
const TURN_RATE: f32 = 8.0;
/// Seconds a clip takes to blend into the next.
const BLEND: f32 = 0.15;

/// Which kinds — of unit, building, resource node — have a model, and where the files are (a
/// resource; the windowed game's).
pub struct Models {
    dir: PathBuf,
    kinds: BTreeSet<String>,
}

impl Models {
    /// The models in `dir`: one `<kind>.glb` per kind that has one.
    pub fn load(dir: &Path) -> Self {
        let kinds: BTreeSet<String> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                let kind = name.strip_suffix(".glb")?;
                (!kind.ends_with("_lod1")).then(|| kind.to_string())
            })
            .collect();
        tracing::info!(dir = %dir.display(), models = kinds.len(), "models found");
        Self { dir: dir.to_path_buf(), kinds }
    }

    fn path(&self, kind: &str) -> Option<String> {
        self.kinds.contains(kind).then(|| self.dir.join(format!("{kind}.glb")).to_string_lossy().into_owned())
    }
}

/// A view's model (on the view's root): the model's root entity and what has been done to it.
#[derive(Clone, Copy, Debug)]
pub(super) struct ModelBody {
    body: Entity,
    /// The owner's colour, for the `player_colour` part (a resource node has none).
    owner: Option<Vec4>,
    tinted: bool,
    /// A unit's: it turns and plays clips.
    animated: bool,
    /// Which way the model faces, radians about Y from +Z.
    heading: f32,
    clip: Option<&'static str>,
}
gizmo::core::impl_component!(ModelBody);

/// Gives `root` the model of `kind` if there is one — `animated` for a unit — false when there is
/// not, and the placeholder is drawn instead.
pub(super) fn attach(world: &mut World, root: Entity, kind: &str, owner: Option<Vec4>, animated: bool) -> bool {
    let Some(path) = world.get_resource::<Models>().and_then(|m| m.path(kind)) else { return false };
    let body = world.spawn_bundle((Transform::new(Vec3::ZERO), GlobalTransform::default(), GltfModel::new(path)));
    if animated {
        world.add_component(body, AnimationPlayer::default());
    }
    world.add_child(root, body);
    world.add_component(root, ModelBody { body, owner, tinted: owner.is_none(), animated, heading: 0.0, clip: None });
    true
}

/// Every model this frame: facing, colour, clip. `dt` in seconds. Corpses are the views without
/// a simulation object (`sim` is `None`).
pub(super) fn update(world: &mut World, dt: f32) {
    let views: Vec<(Entity, ModelBody, Option<Entity>)> = {
        let sims = world.query::<&super::SimView>();
        world.query::<(Entity, &ModelBody)>().iter().map(|(e, m)| (e, *m, sims.get(e).map(|v| v.sim))).collect()
    };
    for (root, mut model, sim) in views {
        if world.live(model.body).is_none() || (model.tinted && !model.animated) {
            continue;
        }
        if !model.tinted {
            model.tinted = model.owner.is_some_and(|owner| tint(world, model.body, owner));
        }
        if !model.animated {
            if let Some(mut m) = world.query_mut::<&mut ModelBody>().get_mut(root) {
                *m = model;
            }
            continue;
        }
        let velocity = sim.and_then(|s| world.query::<&Velocity>().get(s).map(|v| v.linear)).unwrap_or(Vec3::ZERO);
        let moving = Vec2::new(velocity.x, velocity.z).length() > WALKING;
        let at = world.query::<&Transform>().get(root).map(|t| t.position);
        let facing = if moving {
            Some(velocity.x.atan2(velocity.z))
        } else {
            sim.and_then(|s| work_of(world, s)).zip(at).map(|(goal, at)| (goal.x - at.x).atan2(goal.z - at.z))
        };
        if let Some(want) = facing {
            let turn = wrap(want - model.heading);
            model.heading = wrap(model.heading + turn.clamp(-TURN_RATE * dt, TURN_RATE * dt));
            if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(model.body) {
                t.rotation = Quat::from_rotation_y(model.heading);
            }
        }
        let wanted = match sim {
            Some(sim) => clip_for(world, sim, moving),
            None => "death",
        };
        if model.clip != Some(wanted) && play(world, model.body, wanted) {
            model.clip = Some(wanted);
        }
        if let Some(mut m) = world.query_mut::<&mut ModelBody>().get_mut(root) {
            *m = model;
        }
    }
}

/// Where a standing unit's work is: the node it gathers, the site it builds, what it fights.
fn work_of(world: &World, sim: Entity) -> Option<Vec3> {
    let target = match world.query::<&Worker>().get(sim).map(|w| w.task.clone()) {
        Some(Task::Gathering(node)) | Some(Task::ToNode(node)) => Some(node),
        Some(Task::Build(site)) => Some(site),
        _ => world.query::<&Combat>().get(sim).and_then(|c| c.target),
    }?;
    let entity = world.get_resource::<SimIndex>()?.entity(target)?;
    world.query::<&Transform>().get(entity).map(|t| t.position)
}

/// The clip a living unit's state calls for.
fn clip_for(world: &World, sim: Entity, moving: bool) -> &'static str {
    if moving {
        return "walk";
    }
    if let Some(worker) = world.query::<&Worker>().get(sim) {
        return match worker.task {
            Task::Gathering(node) => match resource_of(world, node) {
                Some(Resource::Wood) => "chop",
                _ => "gather",
            },
            Task::Build(_) => "build",
            _ => "idle",
        };
    }
    if world.query::<&Combat>().get(sim).is_some_and(|c| c.target.is_some()) {
        return "attack";
    }
    "idle"
}

fn resource_of(world: &World, node: crate::sim::SimId) -> Option<Resource> {
    let entity = world.get_resource::<SimIndex>()?.entity(node)?;
    world.query::<&SimResource>().get(entity).map(|r| r.resource)
}

/// Plays `clip` on the model: looping, but for `death`. False while the model is not built yet
/// (no clips) or has no such clip — then it is tried again next frame.
fn play(world: &mut World, body: Entity, clip: &'static str) -> bool {
    let mut players = world.query_mut::<&mut AnimationPlayer>();
    let Some(mut player) = players.get_mut(body) else { return false };
    if !player.animations.iter().any(|a| a.name == clip) {
        return false;
    }
    player.play_animation_by_name(clip, BLEND, clip != "death")
}

/// Colours the model's `player_colour` part; false until the model is built and has one.
fn tint(world: &mut World, body: Entity, owner: Vec4) -> bool {
    let parts: Vec<Entity> = {
        let children = world.query::<&Children>();
        let names = world.query::<&EntityName>();
        let mut found = Vec::new();
        let mut stack = vec![body];
        while let Some(e) = stack.pop() {
            if names.get(e).is_some_and(|n| n.0 == PLAYER_MATERIAL) {
                found.push(e);
            }
            if let Some(c) = children.get(e) {
                stack.extend(c.0.iter().copied());
            }
        }
        found
    };
    let mut tinted = false;
    for part in parts {
        if let Some(mut m) = world.query_mut::<&mut Material>().get_mut(part) {
            m.albedo = owner;
            tinted = true;
        }
    }
    tinted
}

/// An angle in -π..π.
fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
