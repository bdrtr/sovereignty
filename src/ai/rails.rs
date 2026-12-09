//! A computer player's rail line (design document, section 12: "Çağ III'te en yoğun hatta ray
//! döşer"): from the age its rules' station, rail and wagon open in, its first outpost
//! ([`super::logistics`]) is joined to its base by rail. A station goes up by the outpost's store
//! and one by its town center; once both stand, the way between them — a cell beside each, the one
//! facing the other, joined round what is in the way as a player's drag is — is kept, and its
//! missing pieces are laid by the rules' `rail_builders` villagers, who go on from piece to piece.
//! A piece left with no one building it gets them back. When the line runs from platform to
//! platform, the home station trains the rules' wagons, each given the route from the outpost's
//! station home — once it may, the Industrial Age's locomotive (`industry`) in place of a wagon
//! lost; those it has run on. A way that something now stands across is given up and found again.

use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use super::logistics::outposts;
use super::orders::Orders;
use super::own::Own;
use super::site;
use crate::data::{GameData, PlanRules};
use crate::grid::CELL_SIZE;
use crate::sim::{nation, CommandKind, Hauler, Job, Rails, SimId, SimIndex, SimUnit, Task};

/// How far a station goes from the outpost's store, metres (the ring it is tried on).
const BY_STORE: f32 = 3.0 * CELL_SIZE;
/// How many cells a line may run at most.
const LONGEST: usize = 120;
/// How much farther than that the search for its way may look.
const SEARCH: usize = 4;

/// A line it lays: its two stations and the cells between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub home: SimId,
    pub far: SimId,
    pub cells: Vec<(i32, i32)>,
}

/// Stations, rail and wagons for its first outpost, as far as they have got.
pub fn run(
    world: &World,
    data: &GameData,
    own: &Own,
    rules: &PlanRules,
    line: &mut Option<Line>,
    orders: &mut Orders,
) {
    let lg = &rules.logistics;
    if ![&lg.station, &lg.rail, &lg.wagon]
        .iter()
        .all(|id| nation::open_now(world, own.player, id))
    {
        return;
    }
    let Some(post) = outposts(own, data, rules).into_iter().find(|o| o.finished) else {
        return;
    };
    let Some(base) = own.base() else { return };
    let stations: Vec<&super::own::Building> = own
        .buildings
        .iter()
        .filter(|b| b.kind == lg.station)
        .collect();
    let home = stations
        .iter()
        .find(|s| own.in_base(s.at, data.rules.main_radius));
    let far = stations
        .iter()
        .find(|s| s.at.distance(post.at) <= lg.around);
    let Some(def) = data.buildings.get(&lg.station) else {
        return;
    };

    // The stations, one at a time.
    let (home, far) = match (home, far) {
        (Some(h), Some(f)) if h.finished && f.finished => (*h, *f),
        (Some(_), Some(_)) => return,
        (h, f) => {
            if h.is_some_and(|h| !h.finished) || f.is_some_and(|f| !f.finished) {
                return;
            }
            // The home station on its base's side toward the outpost, where the line leaves for it.
            let toward = base + (post.at - base).normalize_or_zero() * rules.build_near;
            let at = if h.is_none() {
                site::spot(world, data, own, &lg.station, toward, rules.build_near)
            } else {
                site::spot_out(world, data, &lg.station, post.at, BY_STORE)
            };
            let Some(at) = at else { return };
            let builders: Vec<SimId> = orders
                .spare(own, at)
                .iter()
                .take(rules.builders as usize)
                .map(|v| v.id)
                .collect();
            if !builders.is_empty() && orders.pay(def.cost) {
                orders.give(
                    CommandKind::Build {
                        units: builders.clone(),
                        building: lg.station.clone(),
                        at,
                    },
                    &builders,
                );
            }
            return;
        }
    };

    let Some(grid) = world.get_resource::<PlacementGrid>() else {
        return;
    };
    let cell_of = |at: Vec2| grid.cell_at(Vec3::new(at.x, 0.0, at.y));
    let pieces: Vec<&super::own::Building> =
        own.buildings.iter().filter(|b| b.kind == lg.rail).collect();
    let laid = |c: (i32, i32)| pieces.iter().any(|p| cell_of(p.at) == c);
    if line.as_ref().is_some_and(|l| {
        l.home != home.id
            || l.far != far.id
            || l.cells.iter().any(|&c| {
                !laid(c)
                    && !grid.is_free(CellRect {
                        x: c.0,
                        z: c.1,
                        width: 1,
                        depth: 1,
                    })
            })
    }) {
        tracing::debug!(
            player = own.player.0,
            "computer player's rail way is blocked; finding another"
        );
        *line = None;
    }
    if line.is_none() {
        let size = def.footprint.map_or((3, 3), |(w, d)| {
            (
                (w / CELL_SIZE).round() as u32,
                (d / CELL_SIZE).round() as u32,
            )
        });
        let rect = |at: Vec2| grid.footprint_at(Vec3::new(at.x, 0.0, at.y), size);
        let (from, to) = (
            beside(&grid, rect(home.at), far.at),
            beside(&grid, rect(far.at), home.at),
        );
        // (the grid's search gives up after eight times its limit of steps tried, which a way round
        // a base's buildings can need more of than its length: it searches to four times the
        // length, and the way found is held to it)
        let way = from
            .zip(to)
            .and_then(|(a, b)| grid.route(a, b, LONGEST * SEARCH))
            .filter(|w| w.len() <= LONGEST);
        let Some(cells) = way else { return };
        tracing::info!(
            player = own.player.0,
            pieces = cells.len(),
            "computer player plans a rail line to its outpost"
        );
        *line = Some(Line {
            home: home.id,
            far: far.id,
            cells,
        });
    }
    let Some(l) = line.as_ref() else { return };

    // Its pieces: the missing laid, the unbuilt given their builders back.
    let missing: Vec<Vec2> = l
        .cells
        .iter()
        .filter(|&&c| !laid(c))
        .map(|&(x, z)| {
            grid.centre_of(CellRect {
                x,
                z,
                width: 1,
                depth: 1,
            })
        })
        .map(|p| Vec2::new(p.x, p.z))
        .collect();
    let unbuilt: Vec<&&super::own::Building> = pieces
        .iter()
        .filter(|p| !p.finished && l.cells.contains(&cell_of(p.at)))
        .collect();
    let building = own
        .villagers
        .iter()
        .any(|v| matches!(v.task, Task::Build(s) if unbuilt.iter().any(|p| p.id == s)));
    if let Some(&first) = missing.first().filter(|_| unbuilt.is_empty()) {
        let price = data.buildings.get(&lg.rail).map(|r| r.cost);
        let layers: Vec<SimId> = orders
            .spare(own, first)
            .iter()
            .take(lg.rail_builders as usize)
            .map(|v| v.id)
            .collect();
        if !layers.is_empty() && price.is_some_and(|p| orders.pay(p)) {
            orders.give(
                CommandKind::BuildLine {
                    units: layers.clone(),
                    building: lg.rail.clone(),
                    at: missing,
                },
                &layers,
            );
        }
        return;
    }
    if let Some(first) = unbuilt.first().filter(|_| !building) {
        let layers: Vec<SimId> = orders
            .spare(own, first.at)
            .iter()
            .take(lg.rail_builders as usize)
            .map(|v| v.id)
            .collect();
        if !layers.is_empty() {
            orders.give(
                CommandKind::Construct {
                    units: layers.clone(),
                    site: first.id,
                },
                &layers,
            );
        }
        return;
    }
    let (Some(&a), Some(&b)) = (l.cells.first(), l.cells.last()) else {
        return;
    };
    if !world
        .get_resource::<Rails>()
        .and_then(|r| r.of(own.player).map(|n| n.route(a, b).is_some()))
        .unwrap_or(false)
    {
        return;
    }

    // The wagons on it, and the locomotives.
    let locomotive = &rules.industry.locomotive;
    let rolling = |kind: &str| kind == lg.wagon || kind == *locomotive;
    let wagons: Vec<(SimId, Option<SimId>)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let units = world.query::<(&SimUnit, &Hauler)>();
        index
            .iter()
            .filter_map(|(id, e)| {
                units
                    .get(e)
                    .filter(|(u, _)| u.owner == own.player && rolling(&u.kind))
                    .map(|(_, h)| (id, h.from))
            })
            .collect()
    };
    let idle: Vec<SimId> = wagons
        .iter()
        .filter(|(w, from)| from.is_none() && !orders.is_busy(*w))
        .map(|(w, _)| *w)
        .collect();
    for w in idle {
        orders.give(
            CommandKind::Haul {
                units: vec![w],
                from: far.id,
                to: Some(home.id),
            },
            &[w],
        );
    }
    let queued = home
        .jobs
        .iter()
        .filter(|j| matches!(j, Job::Unit(u) if rolling(u)))
        .count();
    let room = own.population.used < own.population.cap;
    let next = if nation::open_now(world, own.player, locomotive) {
        locomotive
    } else {
        &lg.wagon
    };
    if wagons.len() + queued < lg.wagons as usize
        && home.jobs.is_empty()
        && room
        && data.unit(next).is_some_and(|u| orders.pay(u.cost))
    {
        orders.give(
            CommandKind::Train {
                building: home.id,
                unit: next.clone(),
            },
            &[],
        );
    }
}

/// The free cell beside `rect` nearest `toward`: where its end of a line is (its platform).
fn beside(grid: &PlacementGrid, rect: CellRect, toward: Vec2) -> Option<(i32, i32)> {
    let (x1, z1) = (rect.x + rect.width as i32, rect.z + rect.depth as i32);
    let rim = (rect.x..x1)
        .flat_map(|x| [(x, rect.z - 1), (x, z1)])
        .chain((rect.z..z1).flat_map(|z| [(rect.x - 1, z), (x1, z)]));
    let centre = |c: (i32, i32)| {
        let p = grid.centre_of(CellRect {
            x: c.0,
            z: c.1,
            width: 1,
            depth: 1,
        });
        Vec2::new(p.x, p.z)
    };
    rim.filter(|&c| {
        grid.is_free(CellRect {
            x: c.0,
            z: c.1,
            width: 1,
            depth: 1,
        })
    })
    .min_by(|a, b| {
        centre(*a)
            .distance(toward)
            .total_cmp(&centre(*b).distance(toward))
            .then(a.cmp(b))
    })
}
