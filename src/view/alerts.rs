//! Where the viewer was last attacked: an alert when one of their units is hurt or one of their
//! buildings loses health (design document, section 10: the quick buttons' "last alert", the
//! minimap's attack alerts). One fight is one alert: a new one only somewhere else
//! ([`APART_M`] from the last) or after a quiet while ([`QUIET_S`]).
//!
//! Read from the simulation, never written to it; what the viewer is told, not what is.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::Viewer;
use crate::sim::{Health, LastHurt, SimBuilding, SimClock, SimId, SimUnit, HZ};

/// A hurt this far from the last alert is a new one, metres.
const APART_M: f32 = 25.0;
/// After this long without a hurt near the last alert, a new hurt there is a new alert, seconds.
const QUIET_S: u64 = 20;

/// An attack on the viewer: where, and the step it was last seen there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Alert {
    pub at: Vec2,
    /// The step it began.
    pub began: u64,
    /// The step of its latest hurt.
    pub last: u64,
}

/// The viewer's alerts (a resource).
#[derive(Default)]
pub struct Alerts {
    latest: Option<Alert>,
    /// How many there have been this match.
    count: u32,
    /// Each building's health last frame, to see it fall.
    health: BTreeMap<SimId, f32>,
    /// The clock's step when last looked: the steps run since are this one on (a frame may run two).
    seen: u64,
}

impl Alerts {
    /// The latest alert, if there has been one.
    pub fn latest(&self) -> Option<Alert> {
        self.latest
    }

    /// How many alerts this match: a new one changes it.
    pub fn count(&self) -> u32 {
        self.count
    }

    /// A hurt at `at` on `step`: the latest alert goes on, or a new one begins.
    fn hurt(&mut self, at: Vec2, step: u64) {
        match &mut self.latest {
            Some(a) if a.at.distance(at) <= APART_M && step.saturating_sub(a.last) <= QUIET_S * u64::from(HZ) => a.last = step,
            _ => {
                self.latest = Some(Alert { at, began: step, last: step });
                self.count += 1;
                tracing::debug!(step, x = at.x, z = at.y, "the viewer is attacked");
            }
        }
    }
}

pub(super) fn update(world: &mut World) {
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else { return };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let mut alerts = world.remove_resource::<Alerts>().unwrap_or_default();
    let hurt_units: Vec<Vec2> = world
        .query::<(&SimUnit, &LastHurt, &Transform)>()
        .iter()
        // (a hurt is stamped with the step it happened in, which the clock has passed by now)
        .filter(|(u, h, _)| u.owner == viewer && h.0 >= alerts.seen && h.0 < step)
        .map(|(_, _, t)| Vec2::new(t.position.x, t.position.z))
        .collect();
    let mut health = BTreeMap::new();
    let mut hurt_buildings = Vec::new();
    for (b, h, t) in world.query::<(&SimBuilding, &Health, &Transform)>().iter().filter(|(b, _, _)| b.owner == viewer) {
        if alerts.health.get(&b.id).is_some_and(|&before| h.hp < before) {
            hurt_buildings.push(Vec2::new(t.position.x, t.position.z));
        }
        health.insert(b.id, h.hp);
    }
    alerts.health = health;
    alerts.seen = step;
    for at in hurt_units.into_iter().chain(hurt_buildings) {
        alerts.hurt(at, step);
    }
    world.insert_resource(alerts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_fight_is_one_alert_until_it_moves_or_goes_quiet() {
        let mut a = Alerts::default();
        a.hurt(Vec2::new(0.0, 0.0), 100);
        a.hurt(Vec2::new(10.0, 5.0), 140);
        assert_eq!((a.count(), a.latest().map(|l| (l.at, l.last))), (1, Some((Vec2::ZERO, 140))));
        a.hurt(Vec2::new(60.0, 0.0), 150);
        assert_eq!((a.count(), a.latest().map(|l| l.at)), (2, Some(Vec2::new(60.0, 0.0))), "somewhere else");
        a.hurt(Vec2::new(60.0, 0.0), 150 + (QUIET_S + 1) * u64::from(HZ));
        assert_eq!(a.count(), 3, "after a quiet while");
    }
}
