//! Where the viewer was last attacked: an alert when one of their units is hurt or one of their
//! buildings loses health (design document, section 10: the quick buttons' "last alert", the
//! minimap's attack alerts). One fight is one alert: a new one only somewhere else
//! ([`APART_M`] from the last) or after a quiet while ([`QUIET_S`]). An alert within the rules'
//! `main_radius` of one of the viewer's town centers is at their base (`hud::attack` says so).
//!
//! Read from the simulation, never written to it; what the viewer is told, not what is.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::Viewer;
use crate::data::GameData;
use crate::sim::{Health, LastHurt, SimBuilding, SimClock, SimId, SimUnit, HZ, TOWN_CENTER};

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
    /// Whether it began at the viewer's base: near one of their town centers.
    pub base: bool,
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

    /// [`hurt`](Self::hurt), for the HUD's tests.
    #[cfg(test)]
    pub(crate) fn hurt_for_test(&mut self, at: Vec2, step: u64, base: bool) {
        self.hurt(at, step, base);
    }

    /// A hurt at `at` on `step`, at the viewer's base or not: the latest alert goes on, or a new
    /// one begins.
    fn hurt(&mut self, at: Vec2, step: u64, base: bool) {
        match &mut self.latest {
            Some(a)
                if a.at.distance(at) <= APART_M
                    && step.saturating_sub(a.last) <= QUIET_S * u64::from(HZ) =>
            {
                a.last = step
            }
            _ => {
                self.latest = Some(Alert {
                    at,
                    began: step,
                    last: step,
                    base,
                });
                self.count += 1;
                tracing::debug!(step, x = at.x, z = at.y, base, "the viewer is attacked");
            }
        }
    }
}

pub(super) fn update(world: &mut World) {
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return;
    };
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
    let mut centers = Vec::new();
    for (b, h, t) in world
        .query::<(&SimBuilding, &Health, &Transform)>()
        .iter()
        .filter(|(b, _, _)| b.owner == viewer)
    {
        let at = Vec2::new(t.position.x, t.position.z);
        if alerts
            .health
            .get(&b.id)
            .is_some_and(|&before| h.hp < before)
        {
            hurt_buildings.push(at);
        }
        if b.kind == TOWN_CENTER {
            centers.push(at);
        }
        health.insert(b.id, h.hp);
    }
    alerts.health = health;
    alerts.seen = step;
    let radius = world
        .get_resource::<GameData>()
        .map_or(0.0, |d| d.rules.main_radius);
    for at in hurt_units.into_iter().chain(hurt_buildings) {
        alerts.hurt(at, step, centers.iter().any(|c| c.distance(at) <= radius));
    }
    world.insert_resource(alerts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_fight_is_one_alert_until_it_moves_or_goes_quiet() {
        let mut a = Alerts::default();
        a.hurt(Vec2::new(0.0, 0.0), 100, true);
        a.hurt(Vec2::new(10.0, 5.0), 140, false);
        assert_eq!(
            (a.count(), a.latest().map(|l| (l.at, l.last, l.base))),
            (1, Some((Vec2::ZERO, 140, true))),
            "where it began"
        );
        a.hurt(Vec2::new(60.0, 0.0), 150, false);
        assert_eq!(
            (a.count(), a.latest().map(|l| l.at)),
            (2, Some(Vec2::new(60.0, 0.0))),
            "somewhere else"
        );
        a.hurt(
            Vec2::new(60.0, 0.0),
            150 + (QUIET_S + 1) * u64::from(HZ),
            false,
        );
        assert_eq!(a.count(), 3, "after a quiet while");
    }
}
