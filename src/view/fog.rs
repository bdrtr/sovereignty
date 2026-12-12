//! The fog of war as the viewer sees it (design document, section 9): the simulation's sight
//! ([`crate::sim::sight`]) drawn by the engine's fog — unexplored ground black, explored ground
//! grey, what is in sight in daylight — and what it hides:
//!
//! - another player's units and arrows are drawn only where the viewer sees them — a unit a
//!   forest hides from the viewer not at all (`crate::sim::cover`); hidden (`IsHidden`), they
//!   cannot be clicked, boxed, ringed or given a bar either. So is an animal (a deer,
//!   `crate::sim::animal`), on its feet or struck down: one running in the fog would tell of its
//!   hunter.
//! - another player's buildings are drawn once the viewer has seen them, and then go on being drawn
//!   as last seen in explored ground — a **ghost**: frozen, not brought up to date (its
//!   construction, its damage) until it is seen again, and in a cool pale cast, a memory rather
//!   than what stands there now. One destroyed out of sight stays as a ghost until its place is
//!   seen.
//!
//! The viewer's own things are never hidden.

use std::collections::BTreeSet;

use gizmo::core::component::IsHidden;
use gizmo::core::hierarchy::HierarchyExt;
use gizmo::prelude::*;
use gizmo::renderer::fog_of_war::FogOfWar;
use gizmo::rts::SightState;

use super::{SimView, Viewer};
use crate::sim::sight::Sight;
use crate::sim::{PlayerId, SimBuilding, SimId, SimProjectile, SimUnit};

/// The fog's three shades, as the texels hold them: unexplored, explored, in sight.
const SHADES: [u8; 3] = [0, 150, 255];
/// What unexplored ground's colour is multiplied by: dark, the ground's shape still there.
/// (2026-12-09, the owner: "etraf çok karanlık" — 105 and 0.04 before.)
const FLOOR: f32 = 0.12;
/// Past the map's edge ([`super::beyond`]) the land is in daylight: the sight eases from the edge's
/// to full over these metres, wide enough that unexplored darkness at the edge fades rather than
/// stops.
const EDGE: [f32; 2] = [0.5, 16.0];
/// And it fades with distance toward a pale blue-grey haze, this strong at most (display rgb, then
/// strength), from the first of these metres past the edge to the second: country far off, not
/// played in.
const HAZE: [f32; 4] = [0.66, 0.72, 0.78, 0.6];
const HAZE_RANGE: [f32; 2] = [8.0, 70.0];

/// Another player's buildings the viewer has seen (a resource).
#[derive(Default)]
pub struct Remembered(BTreeSet<SimId>);

impl Remembered {
    /// Whether the viewer has seen building `id`.
    pub fn knows(&self, id: SimId) -> bool {
        self.0.contains(&id)
    }
}

/// A building's view kept after the building is gone, until its place is seen.
#[derive(Clone, Copy, Debug)]
pub struct Ghost {
    pub min: Vec2,
    pub max: Vec2,
}
gizmo::core::impl_component!(Ghost);

fn viewer(world: &World) -> Option<PlayerId> {
    world.get_resource::<Viewer>().map(|v| v.player)
}

/// What the viewer knows of the ground from `min` to `max`; everything without a sight grid.
fn known(world: &World, min: Vec2, max: Vec2) -> SightState {
    let (Some(p), Some(sight)) = (viewer(world), world.get_resource::<Sight>()) else {
        return SightState::Visible;
    };
    if usize::from(p.0) >= sight.0.players() {
        return SightState::Visible;
    }
    sight.0.state_over(usize::from(p.0), min, max)
}

/// Whether the viewer sees the ground at `at` now: always without a sight grid.
pub(super) fn sees(world: &World, at: Vec2) -> bool {
    known(world, at, at) == SightState::Visible
}

fn footprint(b: &SimBuilding, t: &Transform) -> (Vec2, Vec2) {
    let c = Vec2::new(t.position.x, t.position.z);
    (c - b.footprint * 0.5, c + b.footprint * 0.5)
}

/// Whether a building's view should be brought up to date this frame: the viewer's own, or one in
/// sight. A ghost stays as it was last seen.
pub(super) fn current(world: &World, sim: Entity) -> bool {
    let Some((b, t)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(sim)
        .map(|(b, t)| (b.clone(), *t))
    else {
        return true;
    };
    if Some(b.owner) == viewer(world) {
        return true;
    }
    let (min, max) = footprint(&b, &t);
    known(world, min, max) == SightState::Visible
}

/// Whether the view of a building that is gone (`view`, another player's) stays as a ghost: its
/// place is out of sight and the viewer had seen it.
pub(super) fn keep_ghost(world: &mut World, id: SimId, view: Entity) -> bool {
    let remembered = world
        .get_resource::<Remembered>()
        .is_some_and(|r| r.0.contains(&id));
    let Some(t) = world.query::<&Transform>().get(view).copied() else {
        return false;
    };
    let Some(kind) = world
        .query::<&super::ruin::BuildingKind>()
        .get(view)
        .map(|k| k.0.clone())
    else {
        return false;
    };
    let size = world
        .get_resource::<crate::data::GameData>()
        .and_then(|d| d.buildings.get(&kind).and_then(|b| b.footprint))
        .map_or(Vec2::splat(2.0), |(w, d)| Vec2::new(w, d));
    let at = Vec2::new(t.position.x, t.position.z);
    let (min, max) = (at - size * 0.5, at + size * 0.5);
    if !remembered || known(world, min, max) == SightState::Visible {
        return false;
    }
    world.add_component(view, Ghost { min, max });
    super::models::ghost(world, view, true);
    true
}

/// Blurs the fog's texels twice over three cells: sight's edge, 2 m squares as the grid has it, is a
/// staircase on screen at this zoom even filtered; blurred, it is a soft edge a few metres wide. The
/// texels are only drawn: the simulation's sight is untouched.
fn soften(fog: &mut FogOfWar) {
    let (w, h) = (fog.width as usize, fog.height as usize);
    if w < 3 || h < 3 || fog.texels.len() != w * h {
        return;
    }
    let mut out = fog.texels.clone();
    for _ in 0..2 {
        for z in 0..h {
            for x in 0..w {
                let mut sum = 0u32;
                let mut n = 0u32;
                for dz in z.saturating_sub(1)..(z + 2).min(h) {
                    for dx in x.saturating_sub(1)..(x + 2).min(w) {
                        sum += u32::from(fog.texels[dz * w + dx]);
                        n += 1;
                    }
                }
                out[z * w + x] = (sum / n) as u8;
            }
        }
        std::mem::swap(&mut fog.texels, &mut out);
    }
}

/// Brings the fog and what it hides up to date with the viewer's sight.
pub fn update(world: &mut World) {
    let Some(me) = viewer(world) else { return };
    let Some(players) = world.get_resource::<Sight>().map(|s| s.0.players()) else {
        return;
    };
    // The fog's texture; eyes with no sight grid of their own (an onlooker's) see the whole map,
    // with no fog over it.
    let sighted = usize::from(me.0) < players;
    if !sighted {
        world.remove_resource::<FogOfWar>();
    } else if world.get_resource::<FogOfWar>().is_none() {
        let mut fog = FogOfWar::new([0.0; 2], [1.0; 2], 1, 1);
        fog.floor = FLOOR;
        fog.edge = EDGE;
        fog.haze = HAZE;
        fog.haze_range = HAZE_RANGE;
        world.insert_resource(fog);
    }
    if world.get_resource::<Remembered>().is_none() {
        world.insert_resource(Remembered::default());
    }
    if sighted {
        let sight = world.get_resource::<Sight>().expect("read above");
        if let Some(mut fog) = world.get_resource_mut::<FogOfWar>() {
            if gizmo::rts::sight_to_fog_of_war(&sight.0, usize::from(me.0), SHADES, &mut fog) {
                soften(&mut fog);
            }
        }
    }

    // What to hide and show, and which buildings are memories.
    let mut hide: Vec<(Entity, bool)> = Vec::new();
    let mut ghosts: Vec<(Entity, bool)> = Vec::new();
    let mut seen: Vec<SimId> = Vec::new();
    {
        let remembered = world.get_resource::<Remembered>().expect("inserted above");
        let units = world.query::<(&SimUnit, &Transform)>();
        let arrows = world.query::<(&SimProjectile, &Transform)>();
        let buildings = world.query::<(&SimBuilding, &Transform)>();
        let animals = world.query::<(&crate::sim::animal::Animal, &Transform)>();
        let hidden = world.query::<&IsHidden>();
        for (view, v) in world.query::<(Entity, &SimView)>().iter() {
            let flat = |t: &Transform| Vec2::new(t.position.x, t.position.z);
            let show = if let Some((u, t)) = units.get(v.sim) {
                u.owner == me
                    || (known(world, flat(t), flat(t)) == SightState::Visible
                        && !crate::sim::cover::hides(world, me, u.id))
            } else if let Some((p, t)) = arrows.get(v.sim) {
                p.owner == me || known(world, flat(t), flat(t)) == SightState::Visible
            } else if let Some((_, t)) = animals.get(v.sim) {
                known(world, flat(t), flat(t)) == SightState::Visible
            } else if let Some((b, t)) = buildings.get(v.sim) {
                if b.owner == me {
                    true
                } else {
                    let (min, max) = footprint(b, t);
                    let visible = known(world, min, max) == SightState::Visible;
                    if visible {
                        seen.push(b.id);
                    }
                    ghosts.push((view, !visible));
                    visible || remembered.0.contains(&b.id)
                }
            } else {
                continue;
            };
            if show == hidden.get(view).is_some() {
                hide.push((view, !show));
            }
        }
    }
    if let Some(mut r) = world.get_resource_mut::<Remembered>() {
        r.0.extend(seen);
    }
    for (view, on) in ghosts {
        super::models::ghost(world, view, on);
    }
    for (view, hidden) in hide {
        if hidden {
            world.add_component(view, IsHidden);
        } else {
            world.remove_component::<IsHidden>(view);
        }
    }
    // Ghosts of what is gone, once their place is seen.
    let gone: Vec<Entity> = world
        .query::<(Entity, &Ghost)>()
        .iter()
        .filter(|(_, g)| known(world, g.min, g.max) == SightState::Visible)
        .map(|(e, _)| e)
        .collect();
    for e in gone {
        world.despawn_recursive(e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use crate::sim::{setup, step, Scenario};

    const ME: PlayerId = PlayerId(0);
    const THEM: PlayerId = PlayerId(1);

    fn duel() -> World {
        let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        data.rules.waves.clear();
        let mut world = World::new();
        setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
        world.insert_resource(Viewer { player: ME });
        world
    }

    /// `owner`'s first unit of `kind` that setup gave them: its id and entity.
    fn first(world: &World, owner: PlayerId, kind: &str) -> (SimId, Entity) {
        world
            .query::<(Entity, &SimUnit)>()
            .iter()
            .find(|(_, u)| u.owner == owner && u.kind == kind)
            .map(|(e, u)| (u.id, e))
            .expect("setup gives one")
    }

    /// Stands `e` at `at` (a test's hand on the simulation).
    fn stand(world: &mut World, e: Entity, at: Vec2) {
        world
            .query_mut::<&mut Transform>()
            .get_mut(e)
            .unwrap()
            .position = Vec3::new(at.x, 0.0, at.y);
        if let Some(mut a) = world.query_mut::<&mut gizmo::ai::NavAgent>().get_mut(e) {
            a.target = None;
        }
    }

    /// Steps the simulation past a sight update, then draws a frame.
    fn frame(world: &mut World) {
        for _ in 0..5 {
            step(world);
        }
        crate::view::sync(world, 0.05);
        world.apply_commands();
    }

    fn hidden(world: &World, id: SimId) -> bool {
        let (view, _) = crate::view::view_of(world, id).expect("it has a view");
        world.query::<&IsHidden>().get(view).is_some()
    }

    #[test]
    fn an_onlooker_sees_every_unit_with_no_fog() {
        let mut world = duel();
        world.insert_resource(Viewer::ONLOOKER);
        let (enemy, e) = first(&world, THEM, "scout");
        stand(&mut world, e, Vec2::new(-40.0, 0.0));
        frame(&mut world);
        assert!(!hidden(&world, enemy), "in no one's sight, and drawn");
        assert!(
            world.get_resource::<FogOfWar>().is_none(),
            "nothing drawn over the map"
        );
    }

    #[test]
    fn an_enemy_unit_is_drawn_only_while_in_sight() {
        let mut world = duel();
        let (enemy, e) = first(&world, THEM, "scout");
        stand(&mut world, e, Vec2::new(-40.0, 0.0));
        frame(&mut world);
        assert!(hidden(&world, enemy), "out of sight");
        let (_, scout) = first(&world, ME, "scout");
        stand(&mut world, scout, Vec2::new(-44.0, 0.0));
        stand(&mut world, e, Vec2::new(-40.0, 0.0));
        frame(&mut world);
        assert!(!hidden(&world, enemy), "in the scout's sight");
        stand(&mut world, scout, Vec2::new(-48.0, 40.0));
        stand(&mut world, e, Vec2::new(-40.0, 0.0));
        frame(&mut world);
        assert!(hidden(&world, enemy), "out of sight again");
        assert!(world
            .get_resource::<FogOfWar>()
            .is_some_and(|f| f.width == 80 && f.texels.len() == 80 * 80));
    }

    #[test]
    fn an_enemy_building_seen_once_stays_as_a_ghost_until_its_place_is_seen() {
        let mut world = duel();
        let (id, town) = world
            .query::<(Entity, &SimBuilding)>()
            .iter()
            .find(|(_, b)| b.owner == THEM && b.kind == "town_center")
            .map(|(e, b)| (b.id, e))
            .unwrap();
        let at = world
            .query::<&Transform>()
            .get(town)
            .map(|t| Vec2::new(t.position.x, t.position.z))
            .unwrap();
        frame(&mut world);
        assert!(hidden(&world, id), "never seen");
        let (_, scout) = first(&world, ME, "scout");
        stand(&mut world, scout, at + Vec2::new(-14.0, 0.0));
        frame(&mut world);
        assert!(!hidden(&world, id), "seen");
        stand(&mut world, scout, Vec2::new(-48.0, 40.0));
        frame(&mut world);
        assert!(!hidden(&world, id), "remembered: drawn as last seen");
        // Pulled down out of sight: the ghost stays.
        world.despawn(town);
        frame(&mut world);
        let ghosts = |w: &World| w.query::<&Ghost>().iter().count();
        assert_eq!(ghosts(&world), 1);
        stand(&mut world, scout, at + Vec2::new(-14.0, 0.0));
        frame(&mut world);
        assert_eq!(ghosts(&world), 0, "its place seen, the ghost is gone");
    }
}
