//! Objects drawn as their models: `<kind>.glb` from the models directory, in place of the
//! placeholder shapes — units skinned and animated (tools/blender/animations.py), buildings and
//! resource nodes still.
//!
//! A view gets a model child — a `GltfModel` the engine builds on its next drawn frame — when
//! [`Models`] has a file for its kind. A building has one per age it changes in, `<kind>_<age>.glb`
//! (`house_kingdom.glb`): it is drawn as the latest one its owner's age has reached, and when the
//! owner advances it changes on the spot (design document, section 3) — its hit points are the
//! simulation's and stay as they were. A unit's or a building's takes its owner's colour on the part
//! named `player_colour` (the material the art pipeline leaves white for that). A unit's, each
//! frame, also turns toward where the unit is going — or, standing, toward what it works or fights —
//! and plays the clip the simulation's state calls for: working → `chop`, `gather` or `build`;
//! healing → `heal`; fighting → `attack`; moving → `walk`; else `idle`. A
//! dead unit plays `death` once and lies as it ends. A building going up rises with its view's
//! root, as the box did.
//!
//! Without [`Models`] (the headless test, a tool) everything stays a box.
//!
//! In a browser the models come after the game has opened: its page downloads them while the match
//! settings are shown ([`PacksComing`]), and they are looked for again once they are in.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;

use gizmo::core::component::Children;
use gizmo::core::hierarchy::HierarchyExt;
use gizmo::physics::components::Velocity;
use gizmo::prelude::*;
use gizmo::renderer::components::{AnimationPlayer, Material};
use gizmo::renderer::crowd::CrowdAnimation;
use gizmo::renderer::gltf_model::GltfModel;

use crate::data::{Age, Resource};
use crate::sim::animal::{Animal, Pose};
use crate::sim::{Combat, SimBuilding, SimId, SimIndex, SimResource, Task, Worker};

/// The material a model leaves for its owner's colour (sov.PLAYER_MATERIAL in tools/blender).
const PLAYER_MATERIAL: &str = "player_colour";
/// What a unit's model is drawn at, of its size as made (1.3× real, `docs/art/style-guide.md`),
/// against buildings at some 60% of real: people a little smaller than the buildings they stand
/// by (the owner's wish, 2026-12-09: "insanlar binalardan biraz daha küçük olmalı"). Ships and
/// rolling stock keep theirs: they fit the piers and the rails.
pub const UNIT_SCALE: f32 = 0.8;
/// The units drawn at their size as made.
const FULL_SIZE: [&str; 2] = ["ship", "rolling_stock"];

/// What `kind`'s model is drawn at ([`UNIT_SCALE`], or 1 for what keeps its size).
pub fn unit_scale(data: &crate::data::GameData, kind: &str) -> f32 {
    if data
        .unit(kind)
        .is_some_and(|d| d.tags.iter().any(|t| FULL_SIZE.contains(&t.as_str())))
    {
        1.0
    } else {
        UNIT_SCALE
    }
}

/// Faster than this, metres a second, a unit walks rather than stands.
const WALKING: f32 = 0.3;
/// How fast a model turns toward where it is going, radians a second.
const TURN_RATE: f32 = 8.0;
/// Seconds a clip takes to blend into the next.
const BLEND: f32 = 0.15;

/// Asset packs the host is still fetching, and how far along it is (a resource): a browser's page
/// downloads the models while the match settings are open, and the menu needs none of them. The
/// host keeps a clone and counts a pack down as it mounts it. Until all are in a match cannot
/// start (the settings' Start says how far the download is); then the game looks for the models
/// again ([`crate::app`]).
#[derive(Clone, Debug, Default)]
pub struct PacksComing(Arc<Coming>);

#[derive(Debug, Default)]
struct Coming {
    left: AtomicUsize,
    /// How much of them is downloaded, in thousandths.
    permille: AtomicU32,
}

impl PacksComing {
    /// `packs` packs on their way, none of them downloaded yet.
    pub fn new(packs: usize) -> Self {
        Self(Arc::new(Coming {
            left: AtomicUsize::new(packs),
            permille: AtomicU32::new(0),
        }))
    }

    /// One of them is mounted.
    pub fn arrived(&self) {
        let _ = self
            .0
            .left
            .try_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_sub(1));
    }

    /// How much of them is downloaded, 0 to 1.
    pub fn progress(&self, fraction: f32) {
        self.0.permille.store(
            (fraction.clamp(0.0, 1.0) * 1000.0) as u32,
            Ordering::Release,
        );
    }

    /// Whether any is still on its way.
    pub fn waiting(&self) -> bool {
        self.0.left.load(Ordering::Acquire) > 0
    }

    /// How much of them is downloaded, 0 to 1.
    pub fn fraction(&self) -> f32 {
        self.0.permille.load(Ordering::Acquire) as f32 / 1000.0
    }
}

/// Which kinds — of unit, building, resource node — have a model, and where the files are (a
/// resource; the windowed game's).
pub struct Models {
    dir: PathBuf,
    kinds: BTreeSet<String>,
}

impl Models {
    /// The models under `dir` (`assets/models`, on disk or in the mounted pack): the shared ones
    /// in `dir/blockout/`, one `<kind>.glb` per kind that has one, and each of `nations`' own in
    /// `dir/<nation>/` (`ottoman/house.glb`, kept as `ottoman/house`).
    pub fn load<'a>(dir: &Path, nations: impl IntoIterator<Item = &'a str>) -> Self {
        let in_dir = |d: &Path, prefix: &str| -> Vec<String> {
            gizmo::core::vfs::list(d)
                .into_iter()
                .filter_map(|name| {
                    let kind = name.strip_suffix(".glb")?;
                    (!kind.ends_with("_lod1")).then(|| format!("{prefix}{kind}"))
                })
                .collect()
        };
        let mut kinds: BTreeSet<String> = in_dir(&dir.join(SHARED), "").into_iter().collect();
        for name in nations.into_iter().filter(|n| *n != SHARED) {
            kinds.extend(in_dir(&dir.join(name), &format!("{name}/")));
        }
        tracing::info!(dir = %dir.display(), models = kinds.len(), "models found");
        Self {
            dir: dir.to_path_buf(),
            kinds,
        }
    }

    /// The model `kind` is drawn as for an owner of `nation` in `age`: the name it is kept under —
    /// the nation's own if it has one, else the shared — and the latest age up to `age` it has its
    /// own model for (`None`: its base model).
    fn style(&self, kind: &str, age: Age, nation: Option<&str>) -> (String, Option<Age>) {
        let base = nation
            .map(|n| format!("{n}/{kind}"))
            .filter(|k| self.kinds.contains(k))
            .unwrap_or_else(|| kind.to_string());
        let style = AGES
            .iter()
            .rev()
            .filter(|a| **a <= age)
            .find(|a| self.kinds.contains(&styled(&base, Some(**a))))
            .copied();
        (base, style)
    }

    /// The model of `kind` to draw for `seed` (a node's id): one of `kind_1` … `kind_n` when the
    /// kind has several, the same for a seed every time; else `kind`.
    fn variant(&self, kind: &str, seed: u32) -> String {
        let n = (1..)
            .take_while(|i| self.kinds.contains(&format!("{kind}_{i}")))
            .count() as u32;
        if n == 0 {
            kind.to_string()
        } else {
            format!("{kind}_{}", seed % n + 1)
        }
    }

    /// How damaged a model of `name` in `style` can be shown: `damage` (0 whole, 1 below 66% of
    /// its hit points, 2 below 33%) or the most below it that has a model.
    fn damage(&self, name: &str, style: Option<Age>, damage: u8) -> u8 {
        (1..=damage)
            .rev()
            .find(|d| self.kinds.contains(&damaged(&styled(name, style), *d)))
            .unwrap_or(0)
    }

    /// The file of the model kept as `name` in `style` and `damage` state, if there is one.
    fn path(&self, name: &str, style: Option<Age>, damage: u8) -> Option<String> {
        let name = damaged(&styled(name, style), damage);
        // A nation's are in its folder (`ottoman/house`); the shared ones in `blockout/`.
        let file = if name.contains('/') {
            format!("{name}.glb")
        } else {
            format!("{SHARED}/{name}.glb")
        };
        self.kinds
            .contains(&name)
            .then(|| self.dir.join(file).to_string_lossy().into_owned())
    }
}

/// The nation `player` plays, if the simulation says.
pub(super) fn nation_of(world: &World, player: crate::sim::PlayerId) -> Option<String> {
    world
        .get_resource::<crate::sim::Nations>()
        .and_then(|n| n.0.get(&player).cloned())
}

/// `house_damaged2`; the name itself when whole (`damage` 0).
fn damaged(name: &str, damage: u8) -> String {
    if damage == 0 {
        name.to_string()
    } else {
        format!("{name}_damaged{damage}")
    }
}

/// A building's damage state (design document, section 10): 0 above 66% of its hit points, 1
/// down to 33%, 2 below; 0 while it is going up (its hit points still rising).
pub(super) fn damage_of(world: &World, building: Entity) -> u8 {
    if world
        .query::<&crate::sim::Construction>()
        .get(building)
        .is_some()
    {
        return 0;
    }
    let share = world
        .query::<&crate::sim::Health>()
        .get(building)
        .map_or(1.0, |h| h.hp / h.max.max(1.0));
    if share > 0.66 {
        0
    } else if share > 0.33 {
        1
    } else {
        2
    }
}

/// The folder of the models every nation shares (the grey boxes until each nation has its own).
const SHARED: &str = "blockout";

/// The ages a building may have its own model for, in order (the first is its base model).
const AGES: [Age; 4] = [Age::Kingdom, Age::Empire, Age::Sovereignty, Age::Industrial];

/// `house`, `house_kingdom`.
fn styled(kind: &str, style: Option<Age>) -> String {
    match style {
        None => kind.to_string(),
        Some(age) => format!("{kind}_{}", format!("{age:?}").to_lowercase()),
    }
}

/// A view's model (on the view's root): the model's root entity and what has been done to it.
#[derive(Clone, Copy, Debug)]
pub(super) struct ModelBody {
    body: Entity,
    /// The owner's colour, for the `player_colour` part (a resource node has none).
    owner: Option<Vec4>,
    tinted: bool,
    moves: Moves,
    /// Which way the model faces, radians about Y from +Z.
    heading: f32,
    clip: Option<&'static str>,
    /// The age whose model it is (`None`: the base model).
    style: Option<Age>,
    /// Its damage state (0 whole).
    damage: u8,
}

impl ModelBody {
    /// Whether it is a unit's, which turns and plays clips.
    pub(super) fn plays(&self) -> bool {
        self.moves == Moves::Plays
    }

    /// The model's own root, under the view's.
    pub(super) fn body(&self) -> Entity {
        self.body
    }

    /// Which way it faces, radians about Y from +Z.
    pub(super) fn heading(&self) -> f32 {
        self.heading
    }

    /// The clip it plays.
    pub(super) fn clip(&self) -> Option<&'static str> {
        self.clip
    }
}

/// How a view's model moves: a building or a node not at all; a unit turns to face its way and
/// plays its clips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Moves {
    Still,
    Plays,
}

/// The kind a view's model is of: a building upgraded into another kind changes model.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ModelKind(String);

impl ModelKind {
    pub(super) fn name(&self) -> &str {
        &self.0
    }
}
gizmo::core::impl_component!(ModelKind);
gizmo::core::impl_component!(ModelBody);

/// What a model is chosen by: the kind; for a unit its owner's nation (its dress); for a building
/// its owner's age and nation and its damage state.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Look {
    pub kind: String,
    pub age: Age,
    pub nation: Option<String>,
    pub damage: u8,
    /// Which of a kind's several models (`tree_1` … `tree_3`): chosen by this, the node's id.
    pub variant: u32,
}

impl Look {
    /// A resource node's: its kind, and the id that picks one of the kind's models.
    pub fn plain(kind: &str, id: SimId) -> Self {
        Self {
            kind: kind.to_string(),
            age: Age::Tribal,
            nation: None,
            damage: 0,
            variant: id.0,
        }
    }

    /// A unit's: its kind in its owner's nation's dress, when the nation has one for it.
    pub fn unit(world: &World, u: &crate::sim::SimUnit) -> Self {
        Self {
            nation: nation_of(world, u.owner),
            ..Self::plain(&u.kind, u.id)
        }
    }

    /// Building `entity`'s (a simulation entity), as it stands now.
    pub fn building(world: &World, entity: Entity, b: &SimBuilding) -> Self {
        Self {
            kind: b.kind.clone(),
            age: crate::sim::age::of(world, b.owner),
            nation: nation_of(world, b.owner),
            damage: damage_of(world, entity),
            variant: 0,
        }
    }
}

/// The name of the model `look` is drawn with, without its damage: the nation's own
/// (`ottoman/factory`) or the shared one (`factory`), and the age it was built for when it is not
/// the base model (`ottoman/lumber_camp_industrial`); `None` without the models (headless).
pub(super) fn drawn(world: &World, look: &Look) -> Option<String> {
    let models = world.get_resource::<Models>()?;
    let kind = models.variant(&look.kind, look.variant);
    let (name, style) = models.style(&kind, look.age, look.nation.as_deref());
    Some(styled(&name, style))
}

/// Gives `root` the model `look` asks for if there is one, moving as `moves` says; false when
/// there is not, and the placeholder is drawn instead.
pub(super) fn attach(
    world: &mut World,
    root: Entity,
    look: &Look,
    owner: Option<Vec4>,
    moves: Moves,
) -> bool {
    let kind = look.kind.as_str();
    let Some((path, style, damage)) = world.get_resource::<Models>().and_then(|m| {
        let kind = m.variant(kind, look.variant);
        let (name, style) = m.style(&kind, look.age, look.nation.as_deref());
        let damage = m.damage(&name, style, look.damage);
        Some((m.path(&name, style, damage)?, style, damage))
    }) else {
        return false;
    };
    // A unit (of the models that play: an animal is as made) at its drawn size.
    let scale = match world.get_resource::<crate::data::GameData>() {
        Some(d) if moves == Moves::Plays && d.unit(kind).is_some() => unit_scale(&d, kind),
        _ => 1.0,
    };
    let body = world.spawn_bundle((
        Transform::new(Vec3::ZERO).with_scale(Vec3::splat(scale)),
        GlobalTransform::default(),
        GltfModel::new(path),
    ));
    if moves == Moves::Plays {
        world.add_component(body, AnimationPlayer::default());
        // An army is hundreds of a few kinds of unit playing a few clips: each drawn from its
        // model's clips baked once, all of a kind in one draw (Gizmo's crowd animation).
        world.add_component(body, CrowdAnimation);
    }
    world.add_child(root, body);
    world.add_component(
        root,
        ModelBody {
            body,
            owner,
            tinted: owner.is_none(),
            moves,
            heading: 0.0,
            clip: None,
            style,
            damage,
        },
    );
    world.add_component(root, ModelKind(kind.to_string()));
    true
}

/// Buildings whose owner has advanced into an age they have a model for change into it; a
/// building upgraded into another kind changes into that kind's.
pub(super) fn restyle(world: &mut World) {
    let Some(models) = world.remove_resource::<Models>() else {
        return;
    };
    // (root, its model, how it should look now).
    let changes: Vec<(Entity, ModelBody, Look)> = {
        let sims = world.query::<&super::SimView>();
        let buildings = world.query::<&SimBuilding>();
        let units = world.query::<&crate::sim::SimUnit>();
        let kinds = world.query::<&ModelKind>();
        world
            .query::<(Entity, &ModelBody)>()
            .iter()
            .filter_map(|(root, m)| {
                let sim = sims.get(root)?.sim;
                let same = |kind: &str| kinds.get(root).is_some_and(|k| k.0 == kind);
                if m.moves != Moves::Still {
                    // A unit upgraded along its line (a militia now a spearman).
                    let u = units.get(sim)?;
                    return (!same(&u.kind)).then(|| (root, *m, Look::unit(world, u)));
                }
                let b = buildings.get(sim)?;
                let look = Look::building(world, sim, b);
                let (name, style) = models.style(&b.kind, look.age, look.nation.as_deref());
                let damage = models.damage(&name, style, look.damage);
                (style != m.style || damage != m.damage || !same(&b.kind))
                    .then_some((root, *m, look))
            })
            .collect()
    };
    world.insert_resource(models);
    for (root, model, look) in changes {
        if let Some(e) = world.live(model.body) {
            world.despawn(e);
        }
        world.remove_component::<ModelBody>(root);
        world.remove_component::<ModelKind>(root);
        attach(world, root, &look, model.owner, model.moves);
        tracing::debug!(kind = %look.kind, age = ?look.age, damage = look.damage, "a view changed into its new model");
    }
}

/// Where a carrier's load sits on its model, model space metres: on the bed behind the ox or the
/// horse (tools/blender/blockout.py `ox_cart`, `horse_wagon`).
fn cargo_at(kind: &str) -> Vec3 {
    match kind {
        "horse_wagon" => Vec3::new(0.0, 1.02, -1.40),
        _ => Vec3::new(0.0, 1.01, -1.54),
    }
}

/// The load a carrier's model shows (a component on the view's root): which, and its entity.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cargo {
    resource: Resource,
    body: Entity,
}
gizmo::core::impl_component!(Cargo);

/// A carrier's load on its model: `cargo_food`, `cargo_wood` or `cargo_gold` set on its bed while
/// it carries that, taken off when it unloads.
pub(super) fn cargo(world: &mut World) {
    // (view root, its kind, what the cart carries, what its model shows, its model's body).
    type Cart = (
        Entity,
        String,
        Option<Resource>,
        Option<Cargo>,
        Option<Entity>,
    );
    let carts: Vec<Cart> = {
        let haulers = world.query::<(&crate::sim::Hauler, &crate::sim::SimUnit)>();
        let shown = world.query::<&Cargo>();
        let bodies = world.query::<&ModelBody>();
        world
            .query::<(Entity, &super::SimView)>()
            .iter()
            .filter_map(|(root, v)| {
                haulers
                    .get(v.sim)
                    .map(|(h, u)| (root, u.kind.clone(), h.load.map(|(r, _)| r)))
            })
            .map(|(root, kind, load)| {
                (
                    root,
                    kind,
                    load,
                    shown.get(root).copied(),
                    bodies.get(root).map(|m| m.body),
                )
            })
            .collect()
    };
    for (root, kind, load, shown, body) in carts {
        if shown.map(|c| c.resource) == load {
            continue;
        }
        if let Some(old) = shown {
            if let Some(e) = world.live(old.body) {
                world.despawn(e);
            }
            world.remove_component::<Cargo>(root);
        }
        let (Some(resource), Some(body)) = (load, body) else {
            continue;
        };
        let name = match resource {
            Resource::Food => "cargo_food",
            Resource::Wood => "cargo_wood",
            Resource::Gold => "cargo_gold",
        };
        let Some(path) = world
            .get_resource::<Models>()
            .and_then(|m| m.path(name, None, 0))
        else {
            continue;
        };
        let piece = world.spawn_bundle((
            Transform::new(cargo_at(&kind)),
            GlobalTransform::default(),
            GltfModel::new(path),
        ));
        world.add_child(body, piece);
        world.add_component(
            root,
            Cargo {
                resource,
                body: piece,
            },
        );
    }
}

/// Which way the model on view `view` faces, radians about Y from +Z (`None` without a model).
pub(super) fn heading_of(world: &World, view: Entity) -> Option<f32> {
    world.query::<&ModelBody>().get(view).map(|m| m.heading)
}

/// Every model this frame: facing, colour, clip. `dt` in seconds. Corpses are the views without
/// a simulation object (`sim` is `None`).
pub(super) fn update(world: &mut World, dt: f32) {
    let views: Vec<(Entity, ModelBody, Option<Entity>)> = {
        let sims = world.query::<&super::SimView>();
        world
            .query::<(Entity, &ModelBody)>()
            .iter()
            .map(|(e, m)| (e, *m, sims.get(e).map(|v| v.sim)))
            .collect()
    };
    for (root, mut model, sim) in views {
        if world.live(model.body).is_none() || (model.tinted && model.moves == Moves::Still) {
            continue;
        }
        if !model.tinted {
            model.tinted = model
                .owner
                .is_some_and(|owner| tint(world, model.body, owner));
        }
        if model.moves == Moves::Still {
            if let Some(mut m) = world.query_mut::<&mut ModelBody>().get_mut(root) {
                *m = model;
            }
            continue;
        }
        let velocity = sim
            .and_then(|s| world.query::<&Velocity>().get(s).map(|v| v.linear))
            .unwrap_or(Vec3::ZERO);
        let moving = Vec2::new(velocity.x, velocity.z).length() > WALKING;
        let at = world.query::<&Transform>().get(root).map(|t| t.position);
        let facing = if moving {
            Some(velocity.x.atan2(velocity.z))
        } else {
            sim.and_then(|s| work_of(world, s))
                .zip(at)
                .map(|(goal, at)| (goal.x - at.x).atan2(goal.z - at.z))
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

/// Where a standing unit's work is: the node it gathers, the site it builds, whom it heals, what
/// it fights.
fn work_of(world: &World, sim: Entity) -> Option<Vec3> {
    let target = match world.query::<&Worker>().get(sim).map(|w| w.task.clone()) {
        Some(Task::Gathering(node)) | Some(Task::ToNode(node)) => Some(node),
        Some(Task::Build(site)) => Some(site),
        _ => match crate::sim::mending(world, sim) {
            Some(patient) => return world.query::<&Transform>().get(patient).map(|t| t.position),
            None => world.query::<&Combat>().get(sim).and_then(|c| c.target),
        },
    }?;
    let entity = world.get_resource::<SimIndex>()?.entity(target)?;
    world.query::<&Transform>().get(entity).map(|t| t.position)
}

/// The clip a living unit's (or an animal's) state calls for.
fn clip_for(world: &World, sim: Entity, moving: bool) -> &'static str {
    // An animal grazes, walks, runs, and goes down once.
    if let Some(animal) = world.query::<&Animal>().get(sim) {
        return match animal.pose() {
            Pose::Grazing => "idle",
            Pose::Walking => "walk",
            Pose::Running => "run",
            Pose::Down => "death",
        };
    }
    // An ox cart standing while its load is taken off.
    if world
        .query::<&crate::sim::Hauler>()
        .get(sim)
        .is_some_and(|h| h.unloading > 0)
    {
        return "unload";
    }
    let worker = world
        .query::<&Worker>()
        .get(sim)
        .map(|w| (w.task.clone(), w.carrying.is_some()));
    if moving {
        // A villager with something in its hands carries it.
        return if worker.is_some_and(|(_, carrying)| carrying) {
            "carry"
        } else {
            "walk"
        };
    }
    if let Some((task, _)) = worker {
        return match task {
            // Standing over an animal still on its feet: striking at it.
            Task::ToNode(node) if hunting(world, node) => "attack",
            // The work a node calls for (design document, section 10: the villager's clips).
            Task::Gathering(node) => match node_of(world, node) {
                Some((Resource::Wood, _)) => "chop",
                Some((Resource::Gold, _)) => "mine",
                Some((_, kind)) if kind == FARM => "farm",
                Some((_, kind)) if kind == GAME => "butcher",
                _ => "gather",
            },
            Task::Build(_) => "build",
            _ => "idle",
        };
    }
    if crate::sim::mending(world, sim).is_some() {
        return "heal";
    }
    if world
        .query::<&Combat>()
        .get(sim)
        .is_some_and(|c| c.target.is_some())
    {
        return "attack";
    }
    "idle"
}

/// The node kinds with a clip of their own: a field is hoed, a deer cut up.
const FARM: &str = "farm_field";
const GAME: &str = "deer";

/// Whether `node` is an animal on its feet: one hunted, not yet gathered.
fn hunting(world: &World, node: crate::sim::SimId) -> bool {
    world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(node))
        .is_some_and(|e| crate::sim::animal::alive(world, e))
}

fn node_of(world: &World, node: crate::sim::SimId) -> Option<(Resource, String)> {
    let entity = world.get_resource::<SimIndex>()?.entity(node)?;
    world
        .query::<&SimResource>()
        .get(entity)
        .map(|r| (r.resource, r.kind.clone()))
}

/// Plays `clip` on the model: looping, but for `death`. False while the model is not built yet
/// (no clips) or has no such clip — then it is tried again next frame.
fn play(world: &mut World, body: Entity, clip: &'static str) -> bool {
    let mut players = world.query_mut::<&mut AnimationPlayer>();
    let Some(mut player) = players.get_mut(body) else {
        return false;
    };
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

/// Tints the view `root`'s model's `player_colour` part `owner` (linear) from now on: a flag point
/// taken by another side.
pub(super) fn recolour(world: &mut World, root: Entity, owner: Vec4) {
    if let Some(mut m) = world.query_mut::<&mut ModelBody>().get_mut(root) {
        m.owner = Some(owner);
        m.tinted = false;
    }
}

/// What a ghost's colours are multiplied by: a cool, pale cast, so a building remembered out of
/// sight reads as a memory under the fog's grey, not as one standing there now.
const GHOST: Vec4 = Vec4::new(0.6, 0.68, 0.9, 1.0);

/// A model drawn as a ghost: each part's colour before, to put back when it is seen again.
#[derive(Clone, Debug)]
struct GhostLook(Vec<(Entity, Vec4)>);
gizmo::core::impl_component!(GhostLook);

/// Draws the view `root`'s model as a ghost (`on`) or as itself. False while the model is not built
/// and tinted yet: asked again next frame.
pub(super) fn ghost(world: &mut World, root: Entity, on: bool) -> bool {
    let was = world.query::<&GhostLook>().get(root).cloned();
    match (on, was) {
        (true, Some(_)) | (false, None) => true,
        (false, Some(GhostLook(parts))) => {
            for (part, colour) in parts {
                if let Some(mut m) = world.query_mut::<&mut Material>().get_mut(part) {
                    m.albedo = colour;
                }
            }
            world.remove_component::<GhostLook>(root);
            true
        }
        (true, None) => {
            let Some(model) = world.query::<&ModelBody>().get(root).copied() else {
                return true;
            };
            if !model.tinted {
                return false;
            }
            let parts: Vec<Entity> = {
                let children = world.query::<&Children>();
                let materials = world.query::<&Material>();
                let mut found = Vec::new();
                let mut stack = vec![model.body];
                while let Some(e) = stack.pop() {
                    if materials.get(e).is_some() {
                        found.push(e);
                    }
                    if let Some(c) = children.get(e) {
                        stack.extend(c.0.iter().copied());
                    }
                }
                found
            };
            let mut kept = Vec::with_capacity(parts.len());
            for part in parts {
                if let Some(mut m) = world.query_mut::<&mut Material>().get_mut(part) {
                    kept.push((part, m.albedo));
                    m.albedo *= GHOST;
                }
            }
            world.add_component(root, GhostLook(kept));
            true
        }
    }
}

/// An angle in -π..π.
fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{self, Ages, PlayerId, Scenario};

    /// A unit is drawn in its owner's nation's dress when the nation has one for its kind, in the
    /// shared one otherwise.
    #[test]
    fn a_unit_wears_its_owners_nation() {
        let dir = std::env::temp_dir().join(format!("sovereignty-dress-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("blockout")).unwrap();
        std::fs::create_dir_all(dir.join("ottoman")).unwrap();
        std::fs::write(dir.join("blockout/villager.glb"), b"").unwrap();
        std::fs::write(dir.join("ottoman/villager.glb"), b"").unwrap();
        let data = crate::data::GameData::load(&crate::data::default_dir()).unwrap();
        let mut world = World::new();
        let nations = ["ottoman".to_string(), "mongol".to_string()];
        sim::setup(
            &mut world,
            data,
            &Scenario::test_duel().with_nations(&nations),
        )
        .unwrap();
        world.insert_resource(Models::load(&dir, ["ottoman"]));
        crate::view::sync(&mut world, 0.05);
        let files = |owner: PlayerId| {
            let views = world.query::<(&super::super::SimView, &ModelBody)>();
            let units = world.query::<&crate::sim::SimUnit>();
            let models = world.query::<&GltfModel>();
            let mut files: Vec<String> = views
                .iter()
                .filter(|(v, _)| {
                    units
                        .get(v.sim)
                        .is_some_and(|u| u.owner == owner && u.kind == "villager")
                })
                .filter_map(|(_, m)| models.get(m.body).map(|g| g.path.clone()))
                .collect();
            files.dedup();
            files
        };
        let ottoman = files(PlayerId(0));
        let mongol = files(PlayerId(1));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(ottoman.len(), 1, "{ottoman:?}");
        assert!(ottoman[0].ends_with("ottoman/villager.glb"), "{ottoman:?}");
        assert_eq!(mongol.len(), 1, "{mongol:?}");
        assert!(mongol[0].ends_with("blockout/villager.glb"), "{mongol:?}");
    }

    /// A building is drawn as the latest age's model its owner has reached, and changes into the
    /// next one when its owner advances.
    #[test]
    fn a_building_changes_into_its_owners_new_age() {
        let dir = std::env::temp_dir().join(format!("sovereignty-models-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(dir.join("blockout")).unwrap();
        for name in [
            "town_center.glb",
            "town_center_kingdom.glb",
            "town_center_lod1.glb",
            "house.glb",
            "town_center_kingdom_damaged1.glb",
            "tree_1.glb",
            "tree_2.glb",
            "tree_3.glb",
        ] {
            std::fs::write(dir.join("blockout").join(name), b"").unwrap();
        }
        std::fs::create_dir_all(dir.join("ottoman")).unwrap();
        std::fs::write(dir.join("ottoman/house.glb"), b"").unwrap();
        let models = Models::load(&dir, ["ottoman"]);
        assert_eq!(
            models.style("house", Age::Tribal, Some("ottoman")).0,
            "ottoman/house",
            "the nation's own first"
        );
        assert_eq!(
            models.style("house", Age::Tribal, Some("mongol")).0,
            "house",
            "else the shared one"
        );
        assert_eq!(
            (
                models.variant("tree", 4),
                models.variant("tree", 4),
                models.variant("tree", 5)
            ),
            ("tree_2".into(), "tree_2".into(), "tree_3".into()),
            "one of a kind's models by id, the same each time"
        );
        assert_eq!(models.variant("house", 4), "house", "a kind with one model");
        assert_eq!(models.style("town_center", Age::Tribal, None).1, None);
        assert_eq!(
            models.style("town_center", Age::Empire, None).1,
            Some(Age::Kingdom),
            "the latest it has, up to the age"
        );
        assert_eq!(models.style("house", Age::Kingdom, None).1, None);

        let data = crate::data::GameData::load(&crate::data::default_dir()).unwrap();
        let mut world = World::new();
        sim::setup(&mut world, data, &Scenario::test_duel()).unwrap();
        world.insert_resource(models);
        crate::view::sync(&mut world, 0.05);
        let tc_style = |w: &World| {
            let views = w.query::<(&super::super::SimView, &ModelBody)>();
            let buildings = w.query::<&SimBuilding>();
            let found = views
                .iter()
                .find(|(v, _)| buildings.get(v.sim).is_some_and(|b| b.owner == PlayerId(0)))
                .map(|(_, m)| m.style);
            found
        };
        assert_eq!(
            tc_style(&world),
            Some(None),
            "the base model in the tribal age"
        );
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(PlayerId(0), Age::Kingdom);
        crate::view::sync(&mut world, 0.05);
        assert_eq!(
            tc_style(&world),
            Some(Some(Age::Kingdom)),
            "the kingdom model once advanced"
        );
        // Damaged: below 66% its first damaged state; below 33% still that one, there being no
        // second.
        let damage = |w: &World| {
            let views = w.query::<(&super::super::SimView, &ModelBody)>();
            let buildings = w.query::<&SimBuilding>();
            let found = views
                .iter()
                .find(|(v, _)| buildings.get(v.sim).is_some_and(|b| b.owner == PlayerId(0)))
                .map(|(_, m)| m.damage);
            found
        };
        let tc = {
            let buildings = world.query::<(gizmo::prelude::Entity, &SimBuilding)>();
            let found = buildings
                .iter()
                .find(|(_, b)| b.owner == PlayerId(0))
                .map(|(e, _)| e)
                .unwrap();
            found
        };
        let max = world.query::<&crate::sim::Health>().get(tc).unwrap().max;
        world
            .query_mut::<&mut crate::sim::Health>()
            .get_mut(tc)
            .unwrap()
            .hp = max * 0.5;
        crate::view::sync(&mut world, 0.05);
        assert_eq!(damage(&world), Some(1));
        world
            .query_mut::<&mut crate::sim::Health>()
            .get_mut(tc)
            .unwrap()
            .hp = max * 0.2;
        crate::view::sync(&mut world, 0.05);
        assert_eq!(
            damage(&world),
            Some(1),
            "no second damaged state: the first stays"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The packs coming are counted in one by one, never below none, and their download's share is
    /// kept to the thousandth.
    #[test]
    fn packs_coming_are_counted_in() {
        let coming = PacksComing::new(2);
        let host = coming.clone();
        host.progress(0.634);
        assert!(coming.waiting());
        assert!((coming.fraction() - 0.634).abs() < 1e-3);
        host.arrived();
        assert!(coming.waiting(), "one of two in");
        host.arrived();
        host.arrived();
        assert!(
            !coming.waiting(),
            "both in, and a third mount counts nothing"
        );
        host.progress(7.0);
        assert_eq!(coming.fraction(), 1.0);
    }
}
