//! Hunted animals (the deer): a resource node that lives until it is struck down — the owner's call
//! after watching a match (2026-12-11: "geyikler neden kaçmıyo"). Its numbers are its data's
//! (`data/resources.ron`, `animal`).
//!
//! - **It grazes.** It stands a while (`graze`), then walks (`walk`) to another spot within
//!   `wander` of its place, and grazes there. Where it goes and how long it stands are drawn from
//!   its id and the step (FNV-1a): the same on every machine and in every replay.
//! - **A blow sends it running.** Struck ([`strike`]), it loses the blow's damage and runs (`run`)
//!   `flee` metres away from whoever struck it — turned aside where that way is blocked — and
//!   grazes where it stops: that is its place now.
//! - **Struck down, it is a node like any other.** At no hit points it falls where it stands, moves
//!   no more, takes its cell from building as every node does, and is gathered (`sim::gather`).
//!   Until then it holds no ground: one put up over it sends it out from under.
//!
//! It goes over the ground a person walks (`NavGrid::walkable_as`, on foot with no key), never from
//! open ground onto closed, so it stays on the land it was put on: a deer neither swims nor goes
//! through a wall.

use std::hash::{Hash, Hasher};

use gizmo::ai::{Mover, NavGrid, Travel};
use gizmo::physics::Velocity;
use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use super::ids::SimIndex;
use super::resource::SimResource;
use super::unit::PrevPosition;
use super::{SimClock, DT, HZ};
use crate::data::{AnimalDef, GameData};

/// How it stands now, as the view shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Grazing,
    Walking,
    Running,
    /// Struck down: a node to gather.
    Down,
}

/// A hunted animal, on its node's entity (a component).
#[derive(Clone, Debug, PartialEq)]
pub struct Animal {
    /// Where it grazes about.
    home: Vec3,
    /// What blows it can still take.
    hp: f32,
    state: State,
    /// Whether it holds its cell from building: struck down where the cell was free.
    holds: bool,
}
gizmo::core::impl_component!(Animal);

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// Standing, until step `until`.
    Grazing {
        until: u64,
    },
    /// Walking to `to`.
    Walking {
        to: Vec3,
    },
    /// Running from a blow, to `to`.
    Running {
        to: Vec3,
    },
    Down,
}

impl Animal {
    pub fn pose(&self) -> Pose {
        match self.state {
            State::Grazing { .. } => Pose::Grazing,
            State::Walking { .. } => Pose::Walking,
            State::Running { .. } => Pose::Running,
            State::Down => Pose::Down,
        }
    }

    pub(super) fn hash_into<H: Hasher>(&self, h: &mut H) {
        let bits = |v: Vec3| [v.x.to_bits(), v.z.to_bits()];
        bits(self.home).hash(h);
        self.hp.to_bits().hash(h);
        match self.state {
            State::Grazing { until } => (0u8, until).hash(h),
            State::Walking { to } => (1u8, bits(to)).hash(h),
            State::Running { to } => (2u8, bits(to)).hash(h),
            State::Down => 3u8.hash(h),
        }
        self.holds.hash(h);
    }
}

/// How finely a way is tried for blocked ground, metres: a quarter of a cell.
const PROBE: f32 = crate::grid::CELL_SIZE / 4.0;
/// The turns from straight away a running animal tries, in order, degrees: it runs the first way
/// that takes it at least half its run, else the longest.
const TURNS: [f32; 9] = [0.0, 30.0, -30.0, 60.0, -60.0, 90.0, -90.0, 120.0, -120.0];
/// How long it stands before trying again when the spot it drew cannot be walked to, seconds.
const RETRY: f32 = 1.0;

/// On foot, opening no gate.
const ON_FOOT: Mover = Mover::new(Travel::Land, None);

/// Makes the node just spawned on `entity` at `at` the animal `def` says: grazing, its first move
/// drawn as every later one.
pub(super) fn spawn(world: &mut World, entity: Entity, def: &AnimalDef, at: Vec3) {
    let id = world
        .query::<&SimResource>()
        .get(entity)
        .map_or(0, |r| r.id.0);
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let animal = Animal {
        home: at,
        hp: def.hp,
        state: State::Grazing {
            until: now + graze_steps(def, id, now),
        },
        holds: false,
    };
    world.add_component(entity, animal);
    world.add_component(entity, PrevPosition(at));
    world.add_component(entity, Velocity::default());
}

/// Whether node `entity` is an animal still on its feet: to be hunted, not gathered.
pub fn alive(world: &World, entity: Entity) -> bool {
    world
        .query::<&Animal>()
        .get(entity)
        .is_some_and(|a| a.state != State::Down)
}

/// Whether node `entity` holds its cell from building: every node but an animal on its feet, or
/// one struck down where something else held the ground.
pub(super) fn holds_ground(world: &World, entity: Entity) -> bool {
    world.query::<&Animal>().get(entity).is_none_or(|a| a.holds)
}

/// Animal `entity` struck for `damage` by one standing at `from`: it runs from there, or falls.
pub(super) fn strike(world: &mut World, entity: Entity, from: Vec3, damage: f32) {
    let Some(mut animal) = world.query::<&Animal>().get(entity).cloned() else {
        return;
    };
    if animal.state == State::Down {
        return;
    }
    let Some((id, def)) = def_of(world, entity) else {
        return;
    };
    let at = position(world, entity);
    animal.hp -= damage;
    if animal.hp <= 0.0 {
        animal.hp = 0.0;
        animal.state = State::Down;
        animal.holds = take_cell(world, at);
        set_velocity(world, entity, Vec3::ZERO);
        tracing::debug!(node = id, x = at.x, z = at.z, "an animal was struck down");
    } else {
        let to = escape(world, at, from, def.flee);
        animal.state = State::Running { to };
        tracing::debug!(node = id, hp = animal.hp, "an animal runs from a blow");
    }
    if let Some(mut a) = world.query_mut::<&mut Animal>().get_mut(entity) {
        *a = animal;
    }
}

/// One step of every animal, in id order.
pub(super) fn step(world: &mut World) {
    let animals: Vec<Entity> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let animals = world.query::<&Animal>();
        index
            .iter()
            .filter(|(_, e)| animals.get(*e).is_some_and(|a| a.state != State::Down))
            .map(|(_, e)| e)
            .collect()
    };
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    for entity in animals {
        live(world, entity, now);
    }
}

/// What animal `entity` does at step `now`.
fn live(world: &mut World, entity: Entity, now: u64) {
    let (Some(mut animal), Some((id, def))) = (
        world.query::<&Animal>().get(entity).cloned(),
        def_of(world, entity),
    ) else {
        return;
    };
    let at = position(world, entity);
    // Something was put up over it: out from under, to the nearest open ground.
    if !open(world, at) && !matches!(animal.state, State::Running { .. }) {
        let out = super::march::nearest_open(world, ON_FOOT, at);
        animal.state = State::Running {
            to: Vec3::new(out.x, 0.0, out.z),
        };
    }
    let mut moved = Vec3::ZERO;
    match animal.state {
        State::Grazing { until } if now >= until => {
            let to = wander_to(world, &animal, &def, id, now, at);
            animal.state = match to {
                Some(to) => State::Walking { to },
                None => State::Grazing {
                    until: now + (RETRY * HZ as f32) as u64,
                },
            };
        }
        State::Walking { to } | State::Running { to } => {
            let running = matches!(animal.state, State::Running { .. });
            let speed = if running { def.run } else { def.walk };
            let step = speed * DT;
            let gap = Vec3::new(to.x - at.x, 0.0, to.z - at.z);
            let next = if gap.length() <= step {
                to
            } else {
                at + gap.normalize() * step
            };
            // Never from open ground onto closed (but out from under a building, anywhere).
            if open(world, at) && !open(world, next) {
                animal.state = State::Grazing {
                    until: now + graze_steps(&def, id, now),
                };
                if running {
                    animal.home = at;
                }
            } else {
                moved = next - at;
                if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(entity) {
                    t.position = next;
                }
                if next == to {
                    animal.state = State::Grazing {
                        until: now + graze_steps(&def, id, now),
                    };
                    // Where a run ends is its place now.
                    if running {
                        animal.home = to;
                    }
                }
            }
        }
        State::Grazing { .. } | State::Down => {}
    }
    set_velocity(world, entity, moved / DT);
    if let Some(mut a) = world.query_mut::<&mut Animal>().get_mut(entity) {
        *a = animal;
    }
}

/// Where an animal at `at`, grazing about its place, walks next: a spot within its `wander` of its
/// place drawn for step `now`, if the way there is open; `None` if it is not (it tries again soon).
fn wander_to(
    world: &World,
    animal: &Animal,
    def: &AnimalDef,
    id: u32,
    now: u64,
    at: Vec3,
) -> Option<Vec3> {
    if def.wander <= 0.0 {
        return None;
    }
    let angle = draw(id, now, 1) * std::f32::consts::TAU;
    // (square-rooted, so it stands as often far out as near its place)
    let reach = def.wander * draw(id, now, 2).sqrt();
    let to = animal.home + Vec3::new(angle.cos(), 0.0, angle.sin()) * reach;
    (clear(world, at, to) >= at.distance(to) - PROBE).then_some(to)
}

/// Where an animal at `at`, struck by one at `from`, runs: `flee` metres straight away, or the
/// first way turned aside that takes it half that far, or else the way that takes it farthest.
fn escape(world: &World, at: Vec3, from: Vec3, flee: f32) -> Vec3 {
    let away = Vec3::new(at.x - from.x, 0.0, at.z - from.z).normalize_or(Vec3::X);
    let mut best = (0.0, at);
    for turn in TURNS {
        let dir = Quat::from_rotation_y(turn.to_radians()) * away;
        let run = clear(world, at, at + dir * flee).min(flee);
        if run >= flee * 0.5 {
            return at + dir * run;
        }
        if run > best.0 {
            best = (run, at + dir * run);
        }
    }
    best.1
}

/// How far from `from` toward `to` the ground stays open, metres (all the way, if it does).
fn clear(world: &World, from: Vec3, to: Vec3) -> f32 {
    let length = from.distance(to);
    let probes = (length / PROBE).ceil() as u32;
    let mut last = 0.0;
    for i in 1..=probes {
        let along = (i as f32 * PROBE).min(length);
        if !open(world, from + (to - from) * (along / length)) {
            return last;
        }
        last = along;
    }
    length
}

/// Whether a person on foot may stand at `at`.
fn open(world: &World, at: Vec3) -> bool {
    world
        .get_resource::<NavGrid>()
        .is_none_or(|nav| nav.walkable_as(nav.world_to_grid(at), ON_FOOT))
}

/// Takes the cell at `at` from building, if it is free; whether it did.
fn take_cell(world: &mut World, at: Vec3) -> bool {
    let Some(mut grid) = world.get_resource_mut::<PlacementGrid>() else {
        return false;
    };
    let (x, z) = grid.cell_at(at);
    let cell = CellRect {
        x,
        z,
        width: 1,
        depth: 1,
    };
    if !grid.is_free(cell) {
        return false;
    }
    grid.set(cell, true);
    true
}

/// How many steps an animal grazes when it stops at step `now`.
fn graze_steps(def: &AnimalDef, id: u32, now: u64) -> u64 {
    let (least, most) = def.graze;
    ((least + (most - least) * draw(id, now, 3)) * HZ as f32).round() as u64
}

/// A number in [0, 1) drawn for animal `id` at step `now`, the `n`th of that step.
fn draw(id: u32, now: u64, n: u8) -> f32 {
    let mut h = super::Fnv1a::default();
    (id, now, n).hash(&mut h);
    (h.finish() >> 40) as f32 / (1u64 << 24) as f32
}

fn def_of(world: &World, entity: Entity) -> Option<(u32, AnimalDef)> {
    let node = world.query::<&SimResource>().get(entity)?.clone();
    let def = world
        .get_resource::<GameData>()?
        .resources
        .get(&node.kind)?
        .animal
        .clone()?;
    Some((node.id.0, def))
}

fn position(world: &World, entity: Entity) -> Vec3 {
    world
        .query::<&Transform>()
        .get(entity)
        .map_or(Vec3::ZERO, |t| t.position)
}

fn set_velocity(world: &mut World, entity: Entity, v: Vec3) {
    if let Some(mut velocity) = world.query_mut::<&mut Velocity>().get_mut(entity) {
        velocity.linear = v;
    }
}
