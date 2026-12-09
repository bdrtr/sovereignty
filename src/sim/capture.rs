//! Taking flag points (design document, section 8, "Bölge ele geçirme"). Every step, the soldiers
//! within a region's flag point are counted by side — one each, or what the rules count their tag
//! as (the standard bearer two) — and the point's meter moves:
//!
//! - one side alone fills its own meter, or first wears down another side's, by `time` seconds a
//!   soldier, faster with more, up to `most` times. Worn to nothing, the point is no one's; filled,
//!   it is the side's.
//! - two sides on it: nothing moves (contested).
//! - no one on it: the meter fills back to the holder in `refill` seconds, or, held by no one,
//!   empties in as long.
//!
//! A sea region's buoy tower is taken alike, by warships alone, one each (section 8).
//!
//! A side's factor on capturing (the holy banner's 25%) speeds its filling and its wearing alike,
//! not the refill. What takes points is the rules' tags (soldiers; not villagers, siege engines or
//! ships). A start
//! region cannot be worn while a town center of its player stands in it. The meter's leftover in
//! the step a point changes hands is dropped: a twentieth of a second at most.

use std::collections::{BTreeMap, BTreeSet};

use gizmo::prelude::*;

use super::building::{SimBuilding, TOWN_CENTER};
use super::clock::DT;
use super::economy::Stocks;
use super::modifiers::Modifiers;
use super::notice::{tell, NoticeKind};
use super::region::{RegionId, RegionKind, Regions};
use super::unit::SimUnit;
use super::{PlayerId, SimClock};
use crate::data::{CaptureRules, GameData, Stat, UnitDef};

/// What `def` counts as on a flag point, in soldiers: 0 if it takes none. A sea region's buoy
/// tower is taken by what `sea_by` names, one each; a land point by the soldiers.
pub fn weight(def: &UnitDef, rules: &CaptureRules, sea: bool) -> f32 {
    let has = |t: &String| def.tags.contains(t);
    if sea {
        return if rules.sea_by.iter().any(has) {
            1.0
        } else {
            0.0
        };
    }
    if !rules.by.iter().any(has) || rules.never.iter().any(has) {
        return 0.0;
    }
    rules
        .counts
        .iter()
        .find(|(t, _)| has(t))
        .map_or(1.0, |(_, n)| *n)
}

/// A change of hands, to tell.
enum Change {
    Taken(RegionId, PlayerId),
    Lost(RegionId, PlayerId),
}

pub(super) fn step(world: &mut World) {
    let Some((rules, radius)) = world
        .get_resource::<GameData>()
        .map(|d| (d.rules.regions.capture.clone(), d.rules.regions.flag_radius))
    else {
        return;
    };
    let Some(mut regions) = world.remove_resource::<Regions>() else {
        return;
    };
    // Who stands on each point, by side.
    let mut on: BTreeMap<RegionId, BTreeMap<PlayerId, f32>> = BTreeMap::new();
    {
        let data = world.get_resource::<GameData>().expect("read above");
        for (unit, transform) in world.query::<(&SimUnit, &Transform)>().iter() {
            let at = Vec2::new(transform.position.x, transform.position.z);
            let Some(id) = regions.at(at) else { continue };
            if regions.get(id).centre.distance(at) > radius {
                continue;
            }
            let sea = regions.get(id).kind == RegionKind::Sea;
            let w = data
                .unit(&unit.kind)
                .map_or(0.0, |def| weight(def, &rules, sea));
            if w > 0.0 {
                *on.entry(id).or_default().entry(unit.owner).or_default() += w;
            }
        }
    }
    // The start regions a town center of their player keeps.
    let kept: BTreeSet<RegionId> = world
        .query::<(&SimBuilding, &Transform)>()
        .iter()
        .filter(|(b, _)| b.kind == TOWN_CENTER)
        .filter_map(|(b, t)| {
            regions
                .at(Vec2::new(t.position.x, t.position.z))
                .filter(|id| regions.get(*id).kind == RegionKind::Start(b.owner))
        })
        .collect();
    let speeds: BTreeMap<PlayerId, f32> = world
        .get_resource::<Modifiers>()
        .map(|m| {
            m.0.keys()
                .map(|p| (*p, m.regions(*p, Stat::CaptureSpeed)))
                .collect()
        })
        .unwrap_or_default();
    let mut changes = Vec::new();
    for id in regions.list.iter().map(|r| r.id).collect::<Vec<_>>() {
        let sides = on.remove(&id).unwrap_or_default();
        let r = regions.get_mut(id);
        match sides.len() {
            0 => match r.owner {
                Some(owner) => {
                    r.claim = Some(owner);
                    r.amount = (r.amount + DT / rules.refill).min(1.0);
                }
                None => {
                    r.amount = (r.amount - DT / rules.refill).max(0.0);
                    if r.amount == 0.0 {
                        r.claim = None;
                    }
                }
            },
            1 => {
                let (&side, &soldiers) = sides.iter().next().expect("one side");
                let rate = soldiers.min(rules.most) / rules.time
                    * DT
                    * speeds.get(&side).copied().unwrap_or(1.0);
                if r.claim.is_none_or(|c| c == side) {
                    r.claim = Some(side);
                    r.amount = (r.amount + rate).min(1.0);
                    if r.amount >= 1.0 && r.owner != Some(side) {
                        r.owner = Some(side);
                        changes.push(Change::Taken(id, side));
                    }
                } else if !kept.contains(&id) {
                    r.amount = (r.amount - rate).max(0.0);
                    if r.amount == 0.0 {
                        let worn = r.claim.take();
                        if let Some(lost) = worn.filter(|w| r.owner == Some(*w)) {
                            r.owner = None;
                            changes.push(Change::Lost(id, lost));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    world.insert_resource(regions);
    if changes.is_empty() {
        return;
    }
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let players: Vec<PlayerId> = world
        .get_resource::<Stocks>()
        .map(|s| s.0.keys().copied().collect())
        .unwrap_or_default();
    for change in changes {
        match change {
            Change::Taken(region, who) => {
                tracing::info!(step, region = region.0, player = who.0, "region taken");
                for &p in &players {
                    tell(world, p, NoticeKind::RegionTaken { who });
                }
            }
            Change::Lost(region, from) => {
                tracing::info!(
                    step,
                    region = region.0,
                    player = from.0,
                    "region neutralised"
                );
                tell(world, from, NoticeKind::RegionLost);
            }
        }
    }
}
