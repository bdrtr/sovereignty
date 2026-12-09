//! What each player sees (design document, section 9: "Görüş"): the engine's [`SightGrid`] over the
//! map, in the grid's 2 m cells — every cell unexplored, explored or in sight, for each player.
//!
//! The rules' times a second, every unit and every finished building with a sight lights its
//! radius for its owner: its data's sight, its owner's bonuses on it, and the rules' metres more
//! standing on high ground (the rules' height above the plain). A cell seen once stays explored.
//! What a player sees is the simulation's, not the view's: the same on every machine, and in the
//! state's hash; the view darkens and hides by it.
//!
//! A player announced near the sovereignty target (section 8, "Uyarı") has every town center of
//! theirs seen by everyone until the time the outcome gives ([`super::Outcome::revealed`]).

use std::hash::{Hash, Hasher};

use gizmo::prelude::*;
use gizmo::rts::{SightGrid, SightSource, SightState};

use super::building::SimBuilding;
use super::clock::HZ;
use super::construction::Construction;
use super::unit::SimUnit;
use super::{PlayerId, SimClock};
use crate::data::GameData;
use crate::grid::CELL_SIZE;

/// Every player's sight (a resource).
#[derive(Clone, Debug)]
pub struct Sight(pub SightGrid);

impl Sight {
    /// Sight over a map `size` metres square, for `players` players.
    pub fn new(size: f32, players: usize) -> Self {
        let cells = (size / CELL_SIZE).round() as u32;
        Self(
            SightGrid::centred(CELL_SIZE, cells, cells, players)
                .expect("a map has cells and players"),
        )
    }

    /// What `player` knows of `at`, `(x, z)`.
    pub fn state(&self, player: PlayerId, at: Vec2) -> SightState {
        if usize::from(player.0) < self.0.players() {
            self.0.state(usize::from(player.0), at)
        } else {
            SightState::Unexplored
        }
    }

    pub(super) fn hash_into<H: Hasher>(&self, h: &mut H) {
        for p in 0..self.0.players() {
            for s in self.0.states(p) {
                s.hash(h);
            }
        }
    }
}

/// How far `owner`'s `kind` standing at `at` sees: its sight, its owner's bonuses, times the
/// rules' scale, more on high ground; `None` for what does not see.
pub fn radius(world: &World, owner: PlayerId, kind: &str, at: Vec2) -> Option<f32> {
    let sight = super::modifiers::sight(world, owner, kind)?;
    let (rules, scale) = world
        .get_resource::<GameData>()
        .map(|d| (d.rules.high_ground, d.rules.sight.scale))?;
    let high = super::ground::height(world, at) >= rules.above;
    Some(sight * scale + if high { rules.sight } else { 0.0 })
}

pub(super) fn step(world: &mut World) {
    let Some(updates) = world
        .get_resource::<GameData>()
        .map(|d| d.rules.sight.updates.max(1))
    else {
        return;
    };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    if !step.is_multiple_of(u64::from((HZ / updates).max(1))) {
        return;
    }
    let Some(players) = world.get_resource::<Sight>().map(|s| s.0.players()) else {
        return;
    };
    let mut eyes: Vec<Vec<SightSource>> = vec![Vec::new(); players];
    {
        let flat = |t: &Transform| Vec2::new(t.position.x, t.position.z);
        let mut see = |owner: PlayerId, kind: &str, at: Vec2| {
            if let (Some(list), Some(r)) = (
                eyes.get_mut(usize::from(owner.0)),
                radius(world, owner, kind, at),
            ) {
                list.push(SightSource::new(at, r));
            }
        };
        for (u, t) in world.query::<(&SimUnit, &Transform)>().iter() {
            see(u.owner, &u.kind, flat(t));
        }
        let sites = world.query::<&Construction>();
        for (e, b, t) in world.query::<(Entity, &SimBuilding, &Transform)>().iter() {
            if sites.get(e).is_none() {
                see(b.owner, &b.kind, flat(t));
            }
        }
        // The town centers of those announced near the target, to everyone.
        let shown: Vec<PlayerId> = world
            .get_resource::<super::Outcome>()
            .map(|o| {
                o.revealed
                    .iter()
                    .filter(|(_, until)| **until > step)
                    .map(|(p, _)| *p)
                    .collect()
            })
            .unwrap_or_default();
        for (b, t) in world
            .query::<(&SimBuilding, &Transform)>()
            .iter()
            .filter(|(b, _)| b.kind == super::building::TOWN_CENTER && shown.contains(&b.owner))
        {
            let source = SightSource::new(flat(t), b.footprint.max_element() * 0.5);
            for list in &mut eyes {
                list.push(source);
            }
        }
    }
    let Some(mut sight) = world.get_resource_mut::<Sight>() else {
        return;
    };
    for (player, sources) in eyes.into_iter().enumerate() {
        sight.0.update(player, sources);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{setup, step, unit, Scenario, SimIndex};

    const ME: PlayerId = PlayerId(0);

    fn duel() -> World {
        let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        data.rules.waves.clear();
        let mut world = World::new();
        setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
        world
    }

    fn state(world: &World, at: Vec2) -> SightState {
        world.get_resource::<Sight>().unwrap().state(ME, at)
    }

    #[test]
    fn each_player_sees_their_base_and_not_the_others() {
        let mut world = duel();
        step(&mut world);
        let bases: Vec<Vec2> = Scenario::test_duel()
            .players
            .iter()
            .map(|p| p.base)
            .collect();
        assert_eq!(state(&world, bases[0]), SightState::Visible);
        assert_eq!(state(&world, bases[1]), SightState::Unexplored);
        assert_eq!(
            world
                .get_resource::<Sight>()
                .unwrap()
                .state(PlayerId(1), bases[1]),
            SightState::Visible
        );
    }

    #[test]
    fn on_the_hill_a_unit_sees_two_metres_further() {
        let world = duel();
        let data = world.get_resource::<GameData>().unwrap();
        let sight = data.units["scout"].sight * data.rules.sight.scale;
        drop(data);
        assert_eq!(
            radius(&world, ME, "scout", Vec2::new(20.0, 24.0)),
            Some(sight + 2.0)
        );
        assert_eq!(
            radius(&world, ME, "scout", Vec2::new(-40.0, 0.0)),
            Some(sight)
        );
    }

    #[test]
    fn the_rules_scale_every_sight_on_the_map() {
        let world = duel();
        let table = world.get_resource::<GameData>().unwrap().units["scout"].sight;
        world
            .get_resource_mut::<GameData>()
            .unwrap()
            .rules
            .sight
            .scale = 2.0;
        assert_eq!(
            radius(&world, ME, "scout", Vec2::new(-40.0, 0.0)),
            Some(table * 2.0)
        );
        assert_eq!(
            super::super::modifiers::sight(&world, ME, "scout"),
            Some(table),
            "how far it takes up an enemy stays the table's"
        );
    }

    #[test]
    fn sight_moves_five_times_a_second_and_what_was_seen_stays_explored() {
        let mut world = duel();
        let scout = world.get_resource::<GameData>().unwrap().units["scout"].clone();
        let id = unit::spawn(&mut world, &scout, ME, Vec3::new(-40.0, 0.0, 0.0));
        let e = world
            .get_resource::<SimIndex>()
            .unwrap()
            .entity(id)
            .unwrap();
        // Run to just after an update.
        while world.get_resource::<SimClock>().unwrap().step % u64::from(HZ / 5) != 1 {
            step(&mut world);
        }
        assert_eq!(state(&world, Vec2::new(-40.0, 0.0)), SightState::Visible);
        let far = Vec2::new(-40.0, -30.0);
        assert_eq!(state(&world, far), SightState::Unexplored);
        world
            .query_mut::<&mut Transform>()
            .get_mut(e)
            .unwrap()
            .position = Vec3::new(far.x, 0.0, far.y);
        // Not before the next update, three steps on.
        for _ in 0..2 {
            step(&mut world);
        }
        assert_eq!(
            state(&world, far),
            SightState::Unexplored,
            "between two updates"
        );
        for _ in 0..2 {
            step(&mut world);
        }
        assert_eq!(state(&world, far), SightState::Visible);
        assert_eq!(
            state(&world, Vec2::new(-40.0, 0.0)),
            SightState::Explored,
            "left behind, explored"
        );
    }

    #[test]
    fn a_player_near_the_target_shows_their_town_center_to_everyone_for_a_while() {
        let mut world = duel();
        step(&mut world);
        let theirs = Scenario::test_duel().players[1].base;
        assert_eq!(state(&world, theirs), SightState::Unexplored);
        let now = world.get_resource::<SimClock>().unwrap().step;
        world
            .get_resource_mut::<crate::sim::Outcome>()
            .unwrap()
            .revealed
            .insert(PlayerId(1), now + 10);
        for _ in 0..5 {
            step(&mut world);
        }
        assert_eq!(state(&world, theirs), SightState::Visible);
        for _ in 0..10 {
            step(&mut world);
        }
        assert_eq!(
            state(&world, theirs),
            SightState::Explored,
            "the minute over"
        );
    }
}
