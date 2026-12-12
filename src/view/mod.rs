//! Presentation: what the player sees of the simulation.
//!
//! This layer reads the simulation and never writes it. Every simulated unit gets a view of its
//! own: a root on the ground, which the player selects (`gizmo::rts`), with the body as its child:
//! its model where there is one ([`models`]: animated for a unit), else placeholder shapes. Each frame the root stands between the unit's previous
//! and current step positions by the clock's blend, so movement is smooth at any frame rate while
//! the simulation runs at 20 Hz. A building going up rises out of the ground as its work is done,
//! and carries a health bar; so does a wounded unit. A unit that dies leaves its view lying on the
//! ground for [`CORPSE_SECONDS`] (the simulation has already forgotten it): a model plays its death,
//! a box tips over, and in its last moments it sinks into the ground. A resource node shows what is
//! taken from it, and a tree worked out falls and leaves a stump ([`nodes`]). A building goes up
//! inside a scaffold, chips flying from it as it is worked ([`sites`]). A model's clip keeps to what
//! the simulation does — a walk to the unit's speed, a blow to its strike — and a hit jolts it
//! ([`motion`]). Ships ride a swell, and one that is lost goes down by the head ([`fleet`]).
//! Arrows fly as thin
//! shafts with a short trail, and riders, siege and carts raise dust as they move ([`trails`]); a
//! blow or an arrow that lands throws sparks, and dust rises where a unit falls, a building is
//! finished or collapses; a gun fires with a flash and a puff of smoke, a cannon's ball flies as an
//! iron ball trailing smoke and a siege engine's as a stone, and either throws up the ground where
//! it comes down ([`effects`]); a building below a third of its hit points burns ([`fire`]).

pub mod alerts;
mod beyond;
pub mod camera;
mod decor;
mod effects;
mod fire;
mod flag_points;
mod fleet;
mod fog;
pub mod graphics;
pub mod ground;
mod logistics;
mod models;
mod motion;
mod nodes;
mod placeholder;
pub mod regions;
mod roads;
mod ruin;
mod scene;
mod sites;
mod stacks;
mod trails;
mod water;

use std::collections::BTreeMap;

use gizmo::core::hierarchy::HierarchyExt;
use gizmo::prelude::*;
use gizmo::rts::{HealthBar, RingColour, Selectable};

use crate::data::{Colour, GameData};
use crate::sim::{
    Construction, Health, PlayerId, PrevPosition, SimBuilding, SimClock, SimId, SimProjectile,
    SimResource, SimUnit, HZ,
};

pub use effects::{Burst, Bursts, Shot};
pub use fog::Remembered;
pub use ground::GroundLook;
pub use logistics::LogisticsView;
pub use models::{Models, PacksComing};
pub use scene::spawn_scene;
pub use water::{WaterSurface, WATER_WGSL};

/// The view of one simulation object (unit, building or resource node), on its root entity.
#[derive(Clone, Copy, Debug)]
pub struct SimView {
    /// The object it shows.
    pub id: SimId,
    /// The object's simulation entity, read but never written.
    pub sim: Entity,
}
gizmo::core::impl_component!(SimView);

/// Whose eyes the screen is (a resource): the player whose units a box selects and whose orders
/// the input gives. A presentation fact — the simulation, and later the server, has no viewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewer {
    /// The player the screen belongs to.
    pub player: PlayerId,
}

/// A clean picture (a resource): what the ground shows only to play by — the regions' borders and
/// their flag points' rings — not drawn. A showcase's.
pub struct Clean;

impl Viewer {
    /// Eyes that play no side: the whole map in sight, no fog over it (the sight has no grid of
    /// theirs), nothing on it theirs to select or order (a showcase's).
    pub const ONLOOKER: Viewer = Viewer {
        player: PlayerId(u8::MAX),
    };
}

/// How fast the match on the screen plays (a resource, from a match's or a replay's start): `speed`
/// times the frame's time in steps — a replay's ×1, ×2, ×4 ([`PACES`]); a match played keeps 1 —
/// or none while `paused`, a replay's (`hud::replay`) or a match's (`hud::pause`). A presentation
/// fact: a step is the same step at any pace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    pub speed: u32,
    pub paused: bool,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            speed: 1,
            paused: false,
        }
    }
}

/// The speeds a replay is watched at.
pub const PACES: [u32; 3] = [1, 2, 4];

/// Which view draws which object (a resource).
#[derive(Default)]
pub struct ViewIndex {
    views: BTreeMap<SimId, Entity>,
}

impl ViewIndex {
    /// How many objects have a view.
    pub fn len(&self) -> usize {
        self.views.len()
    }

    /// Whether none has.
    pub fn is_empty(&self) -> bool {
        self.views.is_empty()
    }
}

/// What a view shows, read from the simulation this frame.
enum Shown {
    Unit(SimUnit),
    Building(SimBuilding),
    Resource(SimResource),
    /// An arrow, and which way it points.
    Projectile(Quat),
}

/// How long a dead unit lies on the ground, seconds (roadmap, core prototype).
pub const CORPSE_SECONDS: u64 = 5;

/// A unit's view (so its view knows to fall when the unit dies).
#[derive(Clone, Copy, Debug)]
struct UnitView;
gizmo::core::impl_component!(UnitView);

/// A ball's or a stone's view: where it goes, it comes down on the ground and throws it up.
#[derive(Clone, Copy, Debug)]
struct Shell;
gizmo::core::impl_component!(Shell);

/// A dead unit's view, lying on the ground until the simulation step `until`.
#[derive(Clone, Copy, Debug)]
struct Corpse {
    until: u64,
    /// Whether it sinks into the ground before it goes (a body does; a wreck goes down on its own).
    sinks: bool,
}

/// The last seconds of a body on the ground, in which it sinks out of sight, and how far, metres.
const SINK_SECONDS: f32 = 1.5;
const SINK_DEPTH: f32 = 1.2;
gizmo::core::impl_component!(Corpse);

/// How tall a foundation stands before any work is done, as a share of the finished building.
const FOUNDATION_HEIGHT: f32 = 0.12;

/// Selection kinds: a unit's is its place in units.ron, a building's and a node's are offset so a
/// double click never mixes them.
const BUILDING_KINDS: u32 = 1000;
const RESOURCE_KINDS: u32 = 2000;

/// Brings the views up to date with the simulation: a view for every new object, none for one that
/// is gone, every unit's view at its blended position (buildings and nodes do not move), and every
/// building's height and health bar as its construction and hit points stand. `dt` is the frame's
/// time, seconds (models turn and blend by it).
pub fn sync(world: &mut World, dt: f32) {
    if world.get_resource::<ViewIndex>().is_none() {
        world.insert_resource(ViewIndex::default());
    }
    decor::hide_under_buildings(world);
    let alpha = world
        .get_resource::<SimClock>()
        .map_or(1.0, |clock| clock.alpha());
    let mut shown: Vec<(Entity, SimId, Shown, Vec3)> = Vec::new();
    // The simulation is on the plane: what stands on the ground is drawn on its height there.
    let on_ground = |p: Vec3| p + Vec3::Y * crate::sim::ground::height(world, Vec2::new(p.x, p.z));
    shown.extend(
        world
            .query::<(Entity, &SimUnit, &Transform, &PrevPosition)>()
            .iter()
            .map(|(e, u, t, prev)| {
                (
                    e,
                    u.id,
                    Shown::Unit(u.clone()),
                    on_ground(prev.0.lerp(t.position, alpha)),
                )
            }),
    );
    shown.extend(
        world
            .query::<(Entity, &SimBuilding, &Transform)>()
            .iter()
            .map(|(e, b, t)| (e, b.id, Shown::Building(b.clone()), on_ground(t.position))),
    );
    {
        // (an animal walks: blended between steps, as a unit)
        let walked = world.query::<&PrevPosition>();
        shown.extend(
            world
                .query::<(Entity, &SimResource, &Transform)>()
                .iter()
                .map(|(e, r, t)| {
                    let at = walked
                        .get(e)
                        .map_or(t.position, |prev| prev.0.lerp(t.position, alpha));
                    (e, r.id, Shown::Resource(r.clone()), on_ground(at))
                }),
        );
    }
    shown.extend(
        world
            .query::<(Entity, &SimProjectile, &Transform, &PrevPosition)>()
            .iter()
            .map(|(e, p, t, prev)| {
                (
                    e,
                    p.id,
                    Shown::Projectile(t.rotation),
                    on_ground(prev.0.lerp(t.position, alpha)),
                )
            }),
    );
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);

    let stale: Vec<(SimId, Entity)> = {
        let index = world.get_resource::<ViewIndex>().expect("inserted above");
        let alive: std::collections::BTreeSet<SimId> =
            shown.iter().map(|(_, id, _, _)| *id).collect();
        index
            .views
            .iter()
            .filter(|(id, _)| !alive.contains(id))
            .map(|(&id, &e)| (id, e))
            .collect()
    };
    // A unit that went into shelter is gone from the field, not dead: it leaves no body.
    let sheltered = if stale.is_empty() {
        Default::default()
    } else {
        crate::sim::garrison::sheltered(world)
    };
    for (id, view) in stale {
        world
            .get_resource_mut::<ViewIndex>()
            .expect("inserted above")
            .views
            .remove(&id);
        let Some(e) = world.live(view) else { continue };
        // Another player's building gone out of the viewer's sight stays as they last saw it.
        if fog::keep_ghost(world, id, e) {
            continue;
        }
        // A destroyed building falls apart where it stood.
        let fell = world
            .query::<(&ruin::BuildingKind, &Transform)>()
            .get(view)
            .map(|(k, t)| (k.0.clone(), t.position));
        if let Some((kind, at)) = fell {
            if let Some(side) = ruin::fall(world, at, &kind) {
                effects::burst(world, at, effects::Burst::Collapsed(side));
            }
        }
        if world.query::<&UnitView>().get(view).is_some() && !sheltered.contains(&id) {
            // A ship goes down; anything else lies where it fell. Dust or spray where it is seen.
            let at = world.query::<&Transform>().get(view).map(|t| t.position);
            let shown = world
                .query::<&gizmo::core::component::IsHidden>()
                .get(view)
                .is_none();
            if fleet::sink(world, view) {
                if let Some(at) = at.filter(|_| shown) {
                    effects::burst(world, at, effects::Burst::Sank);
                }
                leave(
                    world,
                    view,
                    now + fleet::WRECK_SECONDS * u64::from(HZ),
                    false,
                );
            } else {
                if let Some(at) = at.filter(|_| shown) {
                    effects::burst(world, at, effects::Burst::Fell);
                }
                fall(world, view, now + CORPSE_SECONDS * u64::from(HZ));
            }
        } else {
            // A ball or a stone comes down where it was going.
            if world.query::<&Shell>().get(view).is_some() {
                if let Some(at) = world.query::<&Transform>().get(view).map(|t| t.position) {
                    let wet = world
                        .get_resource::<gizmo::ai::NavGrid>()
                        .is_some_and(|nav| nav.surface_at_world(at) != gizmo::ai::Surface::Land);
                    let ground =
                        at.with_y(crate::sim::ground::height(world, Vec2::new(at.x, at.z)));
                    effects::burst(world, ground, effects::Burst::Landed { wet });
                }
            }
            // A tree worked out falls where it is seen; anything else just goes.
            let shown = world
                .query::<&gizmo::core::component::IsHidden>()
                .get(view)
                .is_none();
            if shown && nodes::falls(world, view) {
                nodes::fell(world, view, id.0);
            } else {
                world.despawn_recursive(e);
            }
        }
        tracing::trace!(id = id.0, "view removed");
    }
    effects::update(world);
    nodes::update(world, dt);
    sites::update(world);
    fire::update(world);
    stacks::update(world);
    trails::update(world);
    sink_bodies(world, now, dt);
    let buried: Vec<Entity> = world
        .query::<(Entity, &Corpse)>()
        .iter()
        .filter(|(_, c)| c.until <= now)
        .map(|(e, _)| e)
        .collect();
    for e in buried {
        if let Some(e) = world.live(e) {
            fleet::bury(world, e);
            world.despawn_recursive(e);
        }
    }

    for (sim, id, what, at) in shown {
        let existing = world
            .get_resource::<ViewIndex>()
            .expect("inserted above")
            .views
            .get(&id)
            .copied();
        match existing {
            Some(view) => match what {
                Shown::Unit(_) => {
                    if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(view) {
                        t.position = at;
                    }
                    // In and out of shelter between two frames: the same id, a new body.
                    if let Some(mut v) = world
                        .query_mut::<&mut SimView>()
                        .get_mut(view)
                        .filter(|v| v.sim != sim)
                    {
                        v.sim = sim;
                    }
                    show_health(world, sim, view);
                }
                // As last seen while out of sight.
                Shown::Building(_) => {
                    if fog::current(world, sim) {
                        show_building_state(world, sim, view);
                    }
                }
                Shown::Resource(r) => nodes::show(world, view, &r, at),
                Shown::Projectile(rotation) => {
                    if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(view) {
                        t.position = at;
                        t.rotation = rotation;
                    }
                }
            },
            None => {
                // A shot loosed: heard where it is seen; a gun's flash and smoke at its muzzle.
                if let Shown::Projectile(rotation) = what {
                    if let Some(p) = world
                        .query::<&SimProjectile>()
                        .get(sim)
                        .map(|p| (p.from, p.splash.is_some()))
                    {
                        effects::burst(
                            world,
                            at,
                            effects::Burst::Loosed {
                                from: p.0,
                                splash: p.1,
                            },
                        );
                        let shot = effects::Shot::of(world, p.0, p.1);
                        if matches!(shot, effects::Shot::Musket | effects::Shot::Cannon) {
                            let toward = (rotation * Vec3::Z).try_normalize().unwrap_or(Vec3::Z);
                            effects::burst(
                                world,
                                at,
                                effects::Burst::Fired {
                                    cannon: shot == effects::Shot::Cannon,
                                    toward,
                                },
                            );
                        }
                    }
                }
                let view = spawn_view(world, sim, id, &what, at);
                if matches!(what, Shown::Building(_)) {
                    show_building_state(world, sim, view);
                }
                world
                    .get_resource_mut::<ViewIndex>()
                    .expect("inserted above")
                    .views
                    .insert(id, view);
            }
        }
    }
    fleet::ride(world, dt);
    ruin::step(world, dt);
    models::restyle(world);
    models::cargo(world);
    roads::update(world);
    logistics::update(world);
    alerts::update(world);
    regions::update(world);
    flag_points::update(world);
    ground::update(world);
    fog::update(world);
    models::update(world, dt);
    motion::update(world, dt);
}

/// A unit's health bar, kept up to date (the overlays draw it while it is selected or hurt).
fn show_health(world: &mut World, sim: Entity, view: Entity) {
    let Some(fraction) = world.query::<&Health>().get(sim).map(|h| h.fraction()) else {
        return;
    };
    match world.query_mut::<&mut HealthBar>().get_mut(view) {
        Some(mut bar) => bar.fraction = fraction,
        None => world.add_component(view, HealthBar { fraction }),
    }
}

/// A unit's view lies down — a model plays its death ([`models::update`]), a box tips over — and
/// stops being something the player can select or command.
fn fall(world: &mut World, view: Entity, until: u64) {
    let tips = world.query::<&models::ModelBody>().get(view).is_none();
    if let Some(mut t) = world
        .query_mut::<&mut Transform>()
        .get_mut(view)
        .filter(|_| tips)
    {
        // On its side across the screen (a body tipped toward the camera reads as one standing), and
        // flattened, so the dead are told from the living at a glance.
        t.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2) * t.rotation;
        t.scale = Vec3::new(1.0, 1.0, 0.6);
        t.position.y = 0.25;
    }
    leave(world, view, until, true);
}

/// Bodies in their last [`SINK_SECONDS`] go down into the ground, so a body is not there one
/// frame and gone the next.
fn sink_bodies(world: &mut World, now: u64, dt: f32) {
    let sink_steps = (SINK_SECONDS * HZ as f32) as u64;
    let sinking: Vec<Entity> = world
        .query::<(Entity, &Corpse)>()
        .iter()
        .filter(|(_, c)| c.sinks && c.until.saturating_sub(now) < sink_steps)
        .map(|(e, _)| e)
        .collect();
    for e in sinking {
        if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(e) {
            t.position.y -= SINK_DEPTH / SINK_SECONDS * dt;
        }
    }
}

/// A dead unit's view stops being something the player can select or command, and is kept until
/// the step `until`; a body (`sinks`) goes into the ground before then.
fn leave(world: &mut World, view: Entity, until: u64, sinks: bool) {
    world.remove_component::<Selectable>(view);
    world.remove_component::<HealthBar>(view);
    world.remove_component::<RingColour>(view);
    world.remove_component::<SimView>(view);
    world.remove_component::<UnitView>(view);
    world.add_component(view, Corpse { until, sinks });
}

/// A view: a root on the ground the player can select, with its placeholder body as children.
fn spawn_view(world: &mut World, sim: Entity, id: SimId, what: &Shown, at: Vec3) -> Entity {
    let viewer = world.get_resource::<Viewer>().map(|v| v.player);
    let (selectable, ring, mut parts) = {
        let data = world
            .get_resource::<GameData>()
            .expect("sim::setup inserts the game data");
        let owner_colour = |owner: PlayerId| {
            let players = &data.palette.players;
            albedo(players[usize::from(owner.0) % players.len()].colour)
        };
        let swatch = |name: &str| {
            data.palette
                .materials
                .iter()
                .find(|s| s.name == name)
                .map_or(Vec4::splat(0.5), |s| albedo(s.colour))
        };
        match what {
            Shown::Unit(unit) => {
                let half = data
                    .unit(&unit.kind)
                    .map_or(placeholder::INFANTRY_HALF_EXTENTS, |def| {
                        placeholder::half_extents(&def.tags)
                    });
                let kind = place(data.units.keys(), &unit.kind);
                let radius = half.x.max(half.z) + 0.15;
                // Its bar over the model as drawn; clicked over its full size.
                let height = half.y * models::unit_scale(&data, &unit.kind);
                let selectable = if viewer == Some(unit.owner) {
                    Selectable::unit(kind, radius, height)
                } else {
                    Selectable::click_only(kind, radius, height)
                };
                (
                    Some(selectable),
                    Some(owner_colour(unit.owner)),
                    placeholder::unit_body(half, owner_colour(unit.owner)),
                )
            }
            // A road piece is drawn by `roads` as part of its network, and is not picked.
            Shown::Building(b)
                if data
                    .buildings
                    .get(&b.kind)
                    .is_some_and(|d| d.ground_speed.is_some()) =>
            {
                (None, None, Vec::new())
            }
            // A rail piece is drawn by `roads` too, but it can be struck: picked over its cell.
            Shown::Building(b) if data.buildings.get(&b.kind).is_some_and(|d| d.rail) => {
                let kind = BUILDING_KINDS + place(data.buildings.keys(), &b.kind);
                (
                    Some(Selectable::click_only(
                        kind,
                        b.footprint.max_element() * 0.5,
                        0.15,
                    )),
                    Some(owner_colour(b.owner)),
                    Vec::new(),
                )
            }
            // A bridge lies low over the water.
            Shown::Building(b)
                if data
                    .buildings
                    .get(&b.kind)
                    .is_some_and(|d| d.span.is_some()) =>
            {
                let kind = BUILDING_KINDS + place(data.buildings.keys(), &b.kind);
                (
                    Some(Selectable::click_only(
                        kind,
                        b.footprint.max_element() * 0.5,
                        placeholder::DECK_HEIGHT,
                    )),
                    Some(owner_colour(b.owner)),
                    placeholder::deck_body(b.footprint, swatch("raw_wood"), owner_colour(b.owner)),
                )
            }
            Shown::Building(b) => {
                let kind = BUILDING_KINDS + place(data.buildings.keys(), &b.kind);
                let height = placeholder::building_height(b.footprint);
                let radius = b.footprint.max_element() * 0.5;
                (
                    Some(Selectable::click_only(kind, radius, height * 0.5)),
                    Some(owner_colour(b.owner)),
                    placeholder::building_body(
                        b.footprint,
                        swatch("raw_wood"),
                        owner_colour(b.owner),
                    ),
                )
            }
            Shown::Resource(r) => {
                let kind = RESOURCE_KINDS + place(data.resources.keys(), &r.kind);
                let colours = placeholder::NodeColours {
                    wood: swatch("dark_timber"),
                    leaf: swatch("leaf"),
                    leaf_dark: swatch("leaf_dark"),
                    berry: swatch("berry"),
                    coat: swatch("deer_coat"),
                };
                (
                    Some(Selectable::click_only(kind, r.radius, 1.0)),
                    None,
                    placeholder::node_body(&r.kind, &colours),
                )
            }
            Shown::Projectile(_) => {
                let shot = world
                    .query::<&SimProjectile>()
                    .get(sim)
                    .map_or(effects::Shot::Arrow, |p| {
                        effects::Shot::of(world, p.from, p.splash.is_some())
                    });
                let body = match shot {
                    effects::Shot::Arrow => placeholder::arrow_body(swatch("dark_timber")),
                    effects::Shot::Stone => placeholder::ball_body(swatch("cut_stone"), 0.35),
                    effects::Shot::Cannon => placeholder::ball_body(swatch("iron"), 0.24),
                    effects::Shot::Musket => placeholder::ball_body(swatch("iron"), 0.09),
                };
                (None, None, body)
            }
        }
    };
    let root = world.spawn_bundle((
        Transform::new(at),
        GlobalTransform::default(),
        SimView { id, sim },
    ));
    if let Some(selectable) = selectable {
        world.add_component(world.live(root).expect("just spawned"), selectable);
    }
    if let Shown::Unit(unit) = what {
        world.add_component(world.live(root).expect("just spawned"), UnitView);
        // A ship rides the swell.
        let hull = world.get_resource::<GameData>().and_then(|d| {
            d.unit(&unit.kind)
                .filter(|u| u.water.is_some())
                .map(|u| fleet::hull(u.radius))
        });
        if let Some(half) = hull {
            world.add_component(world.live(root).expect("just spawned"), fleet::afloat(half));
        }
    }
    if matches!(what, Shown::Projectile(_)) {
        let shot = world
            .query::<&SimProjectile>()
            .get(sim)
            .map_or(effects::Shot::Arrow, |p| {
                effects::Shot::of(world, p.from, p.splash.is_some())
            });
        trails::attach(
            world,
            root,
            if shot == effects::Shot::Cannon {
                trails::Trail::Smoke
            } else {
                trails::Trail::Arrow
            },
        );
        if shot.lands() {
            world.add_component(world.live(root).expect("just spawned"), Shell);
        }
    }
    if let Shown::Unit(unit) = what {
        if world
            .get_resource::<GameData>()
            .is_some_and(|d| trails::dusty(&d, &unit.kind))
        {
            trails::attach(world, root, trails::Trail::Dust);
        }
    }
    if let Some(colour) = ring {
        world.add_component(world.live(root).expect("just spawned"), RingColour(colour));
    }
    let modelled = match what {
        Shown::Unit(unit) => models::attach(
            world,
            root,
            &models::Look::unit(world, unit),
            ring,
            models::Moves::Plays,
        ),
        Shown::Building(b) => {
            world.add_component(
                world.live(root).expect("just spawned"),
                ruin::BuildingKind(b.kind.clone()),
            );
            let look = models::Look::building(world, sim, b);
            models::attach(world, root, &look, ring, models::Moves::Still)
        }
        Shown::Resource(r) => {
            nodes::attach(world, root, r);
            // An animal turns to face its way and plays its clips, as a unit.
            let moves = if world
                .query::<&crate::sim::animal::Animal>()
                .get(sim)
                .is_some()
            {
                models::Moves::Plays
            } else {
                models::Moves::Still
            };
            models::attach(
                world,
                root,
                &models::Look::plain(&r.kind, r.id),
                None,
                moves,
            )
        }
        Shown::Projectile(_) => false,
    };
    if modelled {
        parts.clear();
    }
    for part in parts {
        let body = world.spawn_bundle((
            part.transform,
            GlobalTransform::default(),
            MeshSource(part.mesh.into()),
            MaterialDesc::new().with_pbr(part.colour, 0.7, 0.0),
            MeshRenderer::new(),
        ));
        world.add_child(root, body);
    }
    root
}

/// The view of `id` and where it stands, if it has one.
pub fn view_of(world: &World, id: SimId) -> Option<(Entity, Vec3)> {
    let view = *world.get_resource::<ViewIndex>()?.views.get(&id)?;
    let at = world.query::<&Transform>().get(view)?.position;
    Some((view, at))
}

/// A building view's height (it rises with the work done) and health bar (while it is going up or
/// damaged).
fn show_building_state(world: &mut World, sim: Entity, view: Entity) {
    let progress = world
        .query::<&Construction>()
        .get(sim)
        .map(|c| c.progress());
    let health = world.query::<&Health>().get(sim).copied();
    if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(view) {
        t.scale.y = progress.map_or(1.0, |p| FOUNDATION_HEIGHT + (1.0 - FOUNDATION_HEIGHT) * p);
    }
    let bar = health
        .filter(|h| progress.is_some() || h.hp < h.max)
        .map(|h| HealthBar {
            fraction: h.fraction(),
        });
    let has = world.query::<&HealthBar>().get(view).is_some();
    match (bar, has) {
        (Some(bar), true) => {
            if let Some(mut b) = world.query_mut::<&mut HealthBar>().get_mut(view) {
                *b = bar;
            }
        }
        (Some(bar), false) => world.add_component(view, bar),
        (None, true) => world.remove_component::<HealthBar>(view),
        (None, false) => {}
    }
}

/// The place of `key` among a data file's ids: a stable number for a kind.
fn place<'a>(mut keys: impl Iterator<Item = &'a String>, key: &str) -> u32 {
    keys.position(|k| k == key).unwrap_or(usize::MAX) as u32
}

/// A palette colour as the renderer's albedo (linear, opaque).
pub fn albedo(colour: Colour) -> Vec4 {
    let [r, g, b] = colour.linear();
    Vec4::new(r, g, b, 1.0)
}

/// A colour as seen on screen (sRGB), as a material takes it (linear).
fn albedo_srgb(c: Vec4) -> Vec4 {
    Vec4::new(c.x.powf(2.2), c.y.powf(2.2), c.z.powf(2.2), c.w)
}
