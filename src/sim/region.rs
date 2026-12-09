//! The map's regions (design document, section 8): every player's start region about their base,
//! and the neutral regions between, each with its flag point at its centre. A region is every cell
//! of the 2 m grid nearer its centre than any other's (ties to the region listed first), so its
//! borders follow from the centres alone and every machine draws the same ones. What a region is
//! worth while held is the match rules' (`data/match.ron`, `regions`): a start region 0.5, a
//! normal one 1, a rich one 1.5 (on a gold mine or a trade route).
//!
//! A start region is its player's from the start and the others are no one's; soldiers take them
//! at their flag points (`sim::capture`).
//!
//! **Linked** (section 2, "Bağlı bölge"): a held region its holder's network joins to one of their
//! town centers — a road or rail cell of theirs in it that their roads and rails join to a town
//! center (`roads::Depots::reached`), a drop-off of theirs so joined, or a harbour of theirs in it
//! while another of theirs is at home (by a town center, or joined to one by road): the sea route
//! "iki Liman arası". The region a town center of its holder stands in is not linked — it is the
//! town center's own, worth what its kind is (section 8's "4 regions in the Empire age, about 19
//! minutes" counts no bonus there). A linked region is worth the rules' `linked` more. Every map
//! so far has one sea, so any two harbours share it; separate seas would need their own check.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use super::building::{SimBuilding, TOWN_CENTER};
use super::construction::Construction;
use super::ids::SimIndex;
use super::roads::Depots;
use super::{PlayerId, Scenario};
use crate::data::GameData;
use crate::data::RegionRules;
use crate::grid::CELL_SIZE;

/// A region of the map: its index in [`Regions`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegionId(pub u8);

/// What kind of region it is, and so what it is worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RegionKind {
    /// A player's start region, about their base.
    Start(PlayerId),
    /// A neutral region.
    Normal,
    /// A rich one: on a gold mine or a trade route.
    Rich,
    /// A sea region (section 8, "Deniz bölgeleri"): its flag point a buoy tower that only
    /// warships take; the holder's fishing boats in it fish faster.
    Sea,
}

/// A neutral region of a map: where its centre (and flag point) is, world `(x, z)`, whether it is
/// rich, and whether it is a sea region (its flag point a buoy tower on the water).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct NeutralRegion {
    pub at: (f32, f32),
    pub rich: bool,
    pub sea: bool,
}

/// One region.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub id: RegionId,
    /// Its centre and flag point, world `(x, z)`.
    pub centre: Vec2,
    pub kind: RegionKind,
    /// Who holds it, if anyone.
    pub owner: Option<PlayerId>,
    /// Whose the flag point's meter is, and how full, 0 to 1: the holder's full while they hold
    /// it unworn; worn down by another side; filled by whoever takes it while no one holds it.
    pub claim: Option<PlayerId>,
    pub amount: f32,
    /// Linked to its holder's town center this step (see the module's head).
    pub linked: bool,
    /// A town center of its holder's stands in it, this step.
    pub home: bool,
}

/// Every region of the match, and which one each cell of the map is in (a resource).
#[derive(Clone, Debug)]
pub struct Regions {
    pub list: Vec<Region>,
    /// The region of each cell, row by row from the map's north-west corner.
    of_cell: Vec<RegionId>,
    /// Cells along an edge.
    cells: usize,
    half: f32,
}

impl Regions {
    /// The regions of `scenario`: a start region at each player's base, held by them, then the
    /// map's neutral ones.
    pub fn of(scenario: &Scenario) -> Self {
        let mut list: Vec<Region> = scenario
            .players
            .iter()
            .map(|p| (p.base, RegionKind::Start(p.player), Some(p.player)))
            .chain(scenario.map.regions.iter().map(|r| {
                (
                    Vec2::new(r.at.0, r.at.1),
                    match (r.sea, r.rich) {
                        (true, _) => RegionKind::Sea,
                        (false, true) => RegionKind::Rich,
                        (false, false) => RegionKind::Normal,
                    },
                    None,
                )
            }))
            .enumerate()
            .map(|(i, (centre, kind, owner))| Region {
                id: RegionId(i as u8),
                centre,
                kind,
                owner,
                claim: owner,
                amount: if owner.is_some() { 1.0 } else { 0.0 },
                linked: false,
                home: false,
            })
            .collect();
        list.truncate(u8::MAX as usize);
        let half = scenario.map.half_extent();
        let cells = (scenario.map.size / CELL_SIZE).round() as usize;
        let mut of_cell = Vec::with_capacity(cells * cells);
        for row in 0..cells {
            for col in 0..cells {
                let p = Vec2::new(
                    -half + (col as f32 + 0.5) * CELL_SIZE,
                    -half + (row as f32 + 0.5) * CELL_SIZE,
                );
                of_cell.push(nearest(&list, p));
            }
        }
        Self {
            list,
            of_cell,
            cells,
            half,
        }
    }

    /// The region world `(x, z)` `at` is in; `None` off the map.
    pub fn at(&self, at: Vec2) -> Option<RegionId> {
        let col = ((at.x + self.half) / CELL_SIZE).floor();
        let row = ((at.y + self.half) / CELL_SIZE).floor();
        if col < 0.0 || row < 0.0 || col as usize >= self.cells || row as usize >= self.cells {
            return None;
        }
        Some(self.of_cell[row as usize * self.cells + col as usize])
    }

    /// Half the map's edge, metres: the regions cover `-half..half` in x and z.
    pub fn half_extent(&self) -> f32 {
        self.half
    }

    pub fn get(&self, id: RegionId) -> &Region {
        &self.list[id.0 as usize]
    }

    pub(super) fn get_mut(&mut self, id: RegionId) -> &mut Region {
        &mut self.list[id.0 as usize]
    }

    /// What `id` is worth while held, by the rules: by its kind, and more while linked.
    pub fn value(&self, id: RegionId, rules: &RegionRules) -> f32 {
        let r = self.get(id);
        let kind = match r.kind {
            RegionKind::Start(_) => rules.value.start,
            RegionKind::Normal => rules.value.normal,
            RegionKind::Rich => rules.value.rich,
            RegionKind::Sea => rules.value.sea,
        };
        kind + if r.linked { rules.value.linked } else { 0.0 }
    }

    /// Who holds each region and how its flag point stands, for the state hash.
    pub fn hash_into<H: Hasher>(&self, h: &mut H) {
        for r in &self.list {
            (r.id, r.owner, r.claim, r.amount.to_bits()).hash(h);
        }
    }
}

/// `rate`, a worker's at a node of `kind` standing at `at`, with what a sea region of the worker's
/// `owner` adds there: their fishing in it is the rules' `sea_fishing` faster (section 8, "içindeki
/// balıkçılara +%25 verim"). Fishing is working a node that lies on the water; a sea region's cells
/// may take in some shore, whose trees it does not speed.
pub(super) fn fishing(world: &World, owner: PlayerId, kind: &str, at: Vec3, rate: u64) -> u64 {
    let (Some(regions), Some(data)) = (
        world.get_resource::<Regions>(),
        world.get_resource::<GameData>(),
    ) else {
        return rate;
    };
    let afloat = data.resources.get(kind).is_some_and(|r| r.water.is_some());
    let held = afloat
        && regions
            .at(Vec2::new(at.x, at.z))
            .map(|id| regions.get(id))
            .is_some_and(|r| r.kind == RegionKind::Sea && r.owner == Some(owner));
    if held {
        (rate as f64 * f64::from(data.rules.regions.sea_fishing)).round() as u64
    } else {
        rate
    }
}

/// Marks the held regions linked to their holder's town center (see the module's head). After
/// `roads::index`, which it reads.
pub(super) fn link(world: &mut World) {
    let Some(mut regions) = world.remove_resource::<Regions>() else {
        return;
    };
    let mut reached: BTreeSet<(PlayerId, RegionId)> = BTreeSet::new();
    let mut homes: BTreeSet<(PlayerId, RegionId)> = BTreeSet::new();
    if let (Some(depots), Some(grid), Some(data), Some(index)) = (
        world.get_resource::<Depots>(),
        world.get_resource::<PlacementGrid>(),
        world.get_resource::<GameData>(),
        world.get_resource::<SimIndex>(),
    ) {
        for (player, cells) in &depots.reached {
            for &(x, z) in cells {
                let c = grid.centre_of(CellRect {
                    x,
                    z,
                    width: 1,
                    depth: 1,
                });
                if let Some(id) = regions.at(Vec2::new(c.x, c.z)) {
                    reached.insert((*player, id));
                }
            }
        }
        let buildings = world.query::<(&SimBuilding, &Transform)>();
        let sites = world.query::<&Construction>();
        // Per player: the regions of their harbours, and whether any harbour is at home.
        let mut harbours: BTreeMap<PlayerId, (Vec<RegionId>, bool)> = BTreeMap::new();
        for (id, e) in index.iter() {
            let Some((b, t)) = buildings.get(e) else {
                continue;
            };
            let Some(here) = regions.at(Vec2::new(t.position.x, t.position.z)) else {
                continue;
            };
            if sites.get(e).is_some() {
                continue;
            }
            if b.kind == TOWN_CENTER {
                homes.insert((b.owner, here));
            }
            if depots.connected.contains(&id) {
                reached.insert((b.owner, here));
            }
            if data
                .buildings
                .get(&b.kind)
                .is_some_and(|d| d.shore && !d.accepts.is_empty())
            {
                let entry = harbours.entry(b.owner).or_default();
                entry.0.push(here);
                entry.1 |= depots.main.contains(&id) || depots.connected.contains(&id);
            }
        }
        for (player, (at, home)) in harbours {
            if home {
                reached.extend(at.into_iter().map(|id| (player, id)));
            }
        }
    }
    for r in &mut regions.list {
        r.home = r.owner.is_some_and(|o| homes.contains(&(o, r.id)));
        r.linked = r.owner.is_some_and(|o| reached.contains(&(o, r.id))) && !r.home;
    }
    world.insert_resource(regions);
}

/// The region whose centre is nearest `p` (the first listed of equals).
fn nearest(list: &[Region], p: Vec2) -> RegionId {
    let mut best = (f32::INFINITY, RegionId(0));
    for r in list {
        let d = r.centre.distance_squared(p);
        if d < best.0 {
            best = (d, r.id);
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;

    fn rules() -> RegionRules {
        GameData::load(&crate::data::default_dir())
            .expect("repository data loads")
            .rules
            .regions
    }

    #[test]
    fn the_duel_has_seven_regions_two_held_from_the_start() {
        let regions = Regions::of(&Scenario::test_duel());
        assert_eq!(
            regions.list.len(),
            7,
            "section 9: 2 start + 5 neutral on a 1v1 map"
        );
        let held: Vec<_> = regions.list.iter().filter_map(|r| r.owner).collect();
        assert_eq!(held, vec![PlayerId(0), PlayerId(1)]);
        for p in &Scenario::test_duel().players {
            let id = regions.at(p.base).unwrap();
            assert_eq!(
                regions.get(id).kind,
                RegionKind::Start(p.player),
                "a base is in its own start region"
            );
        }
    }

    #[test]
    fn each_region_is_the_cells_nearest_its_centre() {
        let regions = Regions::of(&Scenario::test_duel());
        for r in &regions.list {
            assert_eq!(regions.at(r.centre), Some(r.id), "its own centre");
        }
        for (x, z) in [(-79.0, -79.0), (0.0, 30.0), (60.0, -10.0), (79.0, 79.0)] {
            let p = Vec2::new(x, z);
            let id = regions.at(p).unwrap();
            let d = regions.get(id).centre.distance(p);
            assert!(
                regions
                    .list
                    .iter()
                    .all(|r| r.centre.distance(p) >= d - CELL_SIZE),
                "{p} in {id:?}"
            );
        }
        assert_eq!(regions.at(Vec2::new(80.5, 0.0)), None, "off the map");
    }

    #[test]
    fn a_region_is_worth_what_the_rules_say_its_kind_is() {
        let (rules, regions) = (rules(), Regions::of(&Scenario::test_duel()));
        let worth: Vec<f32> = regions
            .list
            .iter()
            .map(|r| regions.value(r.id, &rules))
            .collect();
        assert_eq!(worth.iter().filter(|v| **v == rules.value.start).count(), 2);
        assert_eq!(
            worth.iter().filter(|v| **v == rules.value.rich).count(),
            1,
            "the centre"
        );
        assert_eq!(
            worth.iter().filter(|v| **v == rules.value.normal).count(),
            4
        );
        assert_eq!(
            (rules.value.start, rules.value.normal, rules.value.rich),
            (0.5, 1.0, 1.5),
            "section 8"
        );
    }

    #[test]
    fn every_test_map_mirrors_its_regions_between_the_players() {
        for (name, make) in Scenario::MAPS {
            let scenario = make();
            let regions = Regions::of(&scenario);
            let (a, b) = (scenario.players[0].base, scenario.players[1].base);
            // What each player is nearest to, by kind, is the same for both.
            let mut near: [Vec<(u32, bool)>; 2] = Default::default();
            for r in regions
                .list
                .iter()
                .filter(|r| !matches!(r.kind, RegionKind::Start(_)))
            {
                near[0].push((
                    (r.centre.distance(a) * 10.0).round() as u32,
                    r.kind == RegionKind::Rich,
                ));
                near[1].push((
                    (r.centre.distance(b) * 10.0).round() as u32,
                    r.kind == RegionKind::Rich,
                ));
            }
            near.iter_mut().for_each(|n| n.sort());
            assert_eq!(near[0], near[1], "{name}");
            let land = regions
                .list
                .iter()
                .filter(|r| r.kind != RegionKind::Sea)
                .count();
            assert_eq!(land, 7, "{name}: section 9's seven on land");
        }
    }
}
