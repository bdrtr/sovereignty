//! The ground a match is played on: a square centred on the world origin, with its hills
//! ([`super::ground`]), and on a coast map a
//! sea along its east edge (design document, section 9's map types: "Kıyı: haritanın bir yanı
//! deniz"); on a river map a river across it from edge to edge, waded at its fords and bridged at
//! its narrows ("Nehir Boyu: haritayı ikiye bölen nehir, 3 sığ geçit ve köprü yerleri"); on an
//! archipelago the sea all over but for its islands ("Takımada").
//!
//! The sea is shallows along the shore, then deep water out to the edge (section 7: shallow water
//! for the fishing boat, the transport and the galley; deep water for the galleon and the siege
//! ship). Its shore wanders in and out along the coast. A river is shallow water all along (section 7:
//! "sığ sularda ve nehirlerde yalnız Balıkçı, Nakliye ve Kadırga gider"), walked across only at a
//! ford, or over a bridge. Which ground a cell is — land, shallows or
//! deep water — is decided once, at its centre, with nothing but adding and multiplying, so every
//! machine lays out the same map; pathfinding reads it ([`MapSpec::nav_grid`]: only boats cross
//! water) and so does placement ([`MapSpec::placement_grid`]: only sea buildings stand on water,
//! half on it).

use std::borrow::Cow;

use gizmo::ai::{NavGrid, Surface};
use gizmo::prelude::*;

use super::ground::Hill;
use super::region::NeutralRegion;
use crate::grid::CELL_SIZE;

/// The ground a match is played on.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MapSpec {
    /// Edge length, metres; a multiple of the grid cell.
    pub size: f32,
    /// A sea along the east edge, if the map has one.
    pub sea: Option<Sea>,
    /// A river across the map, if it has one.
    pub river: Option<River>,
    /// Islands in a sea over the whole map, if it is an archipelago.
    pub islands: Option<Islands>,
    /// Its neutral regions; each player's start region is about their base (`sim::region`). A
    /// test map's are constants, a generated map's its own (`sim::mapgen`).
    pub regions: Cow<'static, [NeutralRegion]>,
    /// Its hills (`sim::ground`).
    pub hills: Cow<'static, [Hill]>,
    /// The template of `data/maps.ron` it was made from; `None` for a test map. Only the view
    /// reads it (the template's decoration).
    pub template: Option<Cow<'static, str>>,
}

/// A sea over the whole map but for its islands (section 9, "Takımada: her oyuncu kendi adasında
/// başlar"): each a disc whose shore wanders in and out, shallows round it, deep water beyond.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Islands {
    pub list: Cow<'static, [Island]>,
    /// How wide the shallows are round each, metres.
    pub shallows: f32,
    /// How far each shore wanders in and out of its circle, metres, and over how far it wanders
    /// out and back.
    pub wander: f32,
    pub bay: f32,
}

/// An island: its centre, world `(x, z)`, and its radius, metres; and how its shore wanders.
///
/// The shore wanders with the distance from the centre along the island's own two axes, each
/// moved on by its `phase`: the axes are the world's turned `turn` quarter turns, so an island
/// turned about the map's centre with its copy — a quarter turn is `(x, z) → (−z, x)`, exact — is
/// the same island to the last bit. An island that is its own copy (at the centre) is `middle`:
/// its shore wanders alike along both axes either way, the same turned or not.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Island {
    pub at: (f32, f32),
    pub radius: f32,
    pub turn: u8,
    pub phase: (f32, f32),
    pub middle: bool,
}

impl Island {
    /// How far its shore lies from its centre toward world offset `(dx, dz)` from it, metres.
    fn shore(&self, dx: f32, dz: f32, wander: f32, bay: f32) -> f32 {
        let (a, b) = if self.middle {
            (wave(dx.abs(), bay), wave(dz.abs(), bay))
        } else {
            // The offset turned back by the island's own turn: (x, z) → (z, −x) a quarter.
            let (mut x, mut z) = (dx, dz);
            for _ in 0..self.turn % 4 {
                (x, z) = (z, -x);
            }
            (wave(x + self.phase.0, bay), wave(z + self.phase.1, bay))
        };
        self.radius + wander * (a + b) * 0.5
    }
}

impl Islands {
    /// How far world `(x, z)` is out on the water from the nearest shore, metres; below zero on
    /// land, as far in.
    pub fn out_at(&self, x: f32, z: f32) -> f32 {
        self.list
            .iter()
            .map(|i| {
                let (dx, dz) = (x - i.at.0, z - i.at.1);
                (dx * dx + dz * dz).sqrt() - i.shore(dx, dz, self.wander, self.bay)
            })
            .fold(f32::INFINITY, f32::min)
    }

    /// The ground at world `(x, z)`.
    pub fn surface_at(&self, x: f32, z: f32) -> Surface {
        let out = self.out_at(x, z);
        if out < 0.0 {
            Surface::Land
        } else if out < self.shallows {
            Surface::Shallow
        } else {
            Surface::Deep
        }
    }
}

/// Which way a river runs across a map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Runs {
    /// From the west edge to the east (along x): its middle a z.
    WestEast,
    /// From the north edge to the south (along z): its middle an x.
    NorthSouth,
}

/// A river across a map from edge to edge: shallow water, but at its fords; as wide as a bridge's
/// span (a building's `span` in `data/buildings.ron`) only at its narrows, where it may be bridged.
///
/// Measured along its run (`along`: x for a river running west to east, z for one running north to
/// south) and across it (`across`: the other).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct River {
    /// Which way it runs.
    pub runs: Runs,
    /// Where it runs on average, across, metres.
    pub course: f32,
    /// How wide it is, metres.
    pub width: f32,
    /// How wide it is at its narrows, metres; their stretches widen back to `width` over `taper`
    /// metres at either end.
    pub narrow: f32,
    pub taper: f32,
    /// How far it wanders either side of its course, metres.
    pub wander: f32,
    /// The length of river over which it wanders out and back, metres.
    pub bend: f32,
    /// The river its own half turn about the centre (a map turned once, its two sides alike): it
    /// passes through the centre, its middle at −`along` exactly minus its middle at `along`
    /// (`course` 0).
    pub turned: bool,
    /// Where it is waded: stretches of it along its run, from and to, metres.
    pub fords: Cow<'static, [(f32, f32)]>,
    /// Where it narrows, the same way.
    pub narrows: Cow<'static, [(f32, f32)]>,
}

impl River {
    /// World `(x, z)` as `(along, across)` the river.
    pub fn local(&self, x: f32, z: f32) -> (f32, f32) {
        match self.runs {
            Runs::WestEast => (x, z),
            Runs::NorthSouth => (z, x),
        }
    }

    /// `(along, across)` the river as world `(x, z)`.
    pub fn world(&self, along: f32, across: f32) -> (f32, f32) {
        self.local(along, across)
    }

    /// The river's middle, across, at `along`.
    pub fn middle_at(&self, along: f32) -> f32 {
        if self.turned {
            // A quarter of a bend on, the wave is 0 at the centre and odd about it; reckoned from
            // `|along|`, so exactly.
            let middle = self.wander * wave(along.abs() + self.bend * 0.25, self.bend);
            if along < 0.0 {
                -middle
            } else {
                middle
            }
        } else {
            self.course + self.wander * wave(along, self.bend)
        }
    }

    /// Whether the disc of `radius` about world `(x, z)` keeps clear of the river at its widest:
    /// its distance from the middle, across, foreshortened by the steepest the middle turns.
    pub fn clear_of(&self, x: f32, z: f32, radius: f32) -> bool {
        let (along, across) = self.local(x, z);
        let steepest = WAVE_STEEPEST * self.wander / self.bend;
        ((across - self.middle_at(along)).abs() - self.width * 0.5)
            / (1.0 + steepest * steepest).sqrt()
            >= radius
    }

    /// How wide it is at `along`, metres: `narrow` in a narrows, widening back to `width` over
    /// `taper` metres past either end, in an S.
    pub fn width_at(&self, along: f32) -> f32 {
        let past = self
            .narrows
            .iter()
            .map(|&(from, to)| (from - along).max(along - to).max(0.0))
            .fold(f32::INFINITY, f32::min);
        if past > 0.0 && past >= self.taper {
            self.width
        } else {
            // Smoothed to an S, so the banks turn in and out without a corner.
            let u = past / self.taper;
            self.narrow + (self.width - self.narrow) * u * u * (3.0 - 2.0 * u)
        }
    }

    /// Whether `along` is in a ford's stretch.
    pub fn forded_at(&self, along: f32) -> bool {
        self.fords
            .iter()
            .any(|&(from, to)| (from..to).contains(&along))
    }

    /// The ground at world `(x, z)`: the river's, or `None` off it.
    pub fn surface_at(&self, x: f32, z: f32) -> Option<Surface> {
        let (along, across) = self.local(x, z);
        if (across - self.middle_at(along)).abs() >= self.width_at(along) * 0.5 {
            None
        } else if self.forded_at(along) {
            Some(Surface::Ford)
        } else {
            Some(Surface::Shallow)
        }
    }
}

/// The steepest [`wave`] turns: its slope at most this over its period.
const WAVE_STEEPEST: f32 = 6.0;

/// A smooth wave between −1 and 1 along `at`, out and back every `period`: a triangle wave smoothed
/// to an S at each turn. No `sin`, whose last bit may differ between machines.
fn wave(at: f32, period: f32) -> f32 {
    let t = (at / period).rem_euclid(1.0);
    let tri = (2.0 * t - 1.0).abs();
    let s = tri * tri * (3.0 - 2.0 * tri);
    2.0 * s - 1.0
}

/// A sea along a map's east edge (+x): land to the west of its shore, then shallows, then deep
/// water out to the edge — and, when `west`, the same sea mirrored along its west edge (a coast
/// for four, each player as near the water as the others).
///
/// Its shore wanders the same north and south of the middle (`|z|`), so a map mirrored north to
/// south has the same coast on both sides.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Sea {
    /// Where the shore runs on average, world x, metres.
    pub shore: f32,
    /// How wide the shallows are, metres.
    pub shallows: f32,
    /// How far the shore wanders in and out of its line, metres.
    pub wander: f32,
    /// The length of coast over which it wanders out and back, metres.
    pub bay: f32,
    /// The same sea along the west edge too, mirrored.
    pub west: bool,
}

impl Sea {
    /// The shore's x at `z`: its line, moved in and out by a smooth wave of period `bay`.
    pub fn shore_at(&self, z: f32) -> f32 {
        self.shore + self.wander * wave(z.abs(), self.bay)
    }

    /// Which way from the land the sea nearest `x` lies: east (1), or west (−1) on a map with a
    /// sea on both sides and `x` west of the middle. A place on the east sea's water, its x times
    /// this, is the same place on the sea `x` is near.
    pub fn side_of(&self, x: f32) -> f32 {
        if self.west && x < 0.0 {
            -1.0
        } else {
            1.0
        }
    }

    /// The sides it lies along: east, and west when it does.
    pub fn sides(&self) -> &'static [f32] {
        if self.west {
            &[1.0, -1.0]
        } else {
            &[1.0]
        }
    }

    /// Where the shallows give way to deep water at `z`.
    pub fn deep_at(&self, z: f32) -> f32 {
        self.shore_at(z) + self.shallows
    }

    /// The x at `z` well out on the water `draught` names: three quarters across the shallows —
    /// clear of a harbour's piers on the shore — or halfway out from them to the map's edge at
    /// `edge`.
    pub fn middle_of(&self, draught: crate::data::Draught, z: f32, edge: f32) -> f32 {
        match draught {
            crate::data::Draught::Shallow => self.shore_at(z) + self.shallows * 0.75,
            crate::data::Draught::Deep => (self.deep_at(z) + edge) * 0.5,
        }
    }

    /// The ground at world `(x, z)`.
    pub fn surface_at(&self, x: f32, z: f32) -> Surface {
        let x = x * self.side_of(x);
        if x < self.shore_at(z) {
            Surface::Land
        } else if x < self.deep_at(z) {
            Surface::Shallow
        } else {
            Surface::Deep
        }
    }
}

/// The test maps' neutral regions: five on each, as section 9 gives a 1v1 map (seven with the two
/// start regions), placed so that both players stand alike toward them. The document gives the
/// count, not the places; these are a test's, until the map generator (phase 5, 2026-12-06).
///
/// The duel, its bases in the north-west and south-east corners, mirrored through the centre: the
/// centre rich, the other two corners, and the middles of the north and south edges.
const DUEL_REGIONS: &[NeutralRegion] = &[
    NeutralRegion {
        at: (0.0, 0.0),
        rich: true,
        sea: false,
    },
    NeutralRegion {
        at: (48.0, 48.0),
        rich: false,
        sea: false,
    },
    NeutralRegion {
        at: (-48.0, -48.0),
        rich: false,
        sea: false,
    },
    NeutralRegion {
        at: (0.0, 56.0),
        rich: false,
        sea: false,
    },
    NeutralRegion {
        at: (0.0, -56.0),
        rich: false,
        sea: false,
    },
];
/// The coast, its bases north and south on the land, mirrored across z = 0: the land between
/// them rich, the two western corners, and two by the shore; and on the deep water two sea regions,
/// one before each base (section 8: "kıyı ve takımada haritalarında 2–4 deniz bölgesi"; a strait
/// needs a map with two shores, which the map templates bring).
const COAST_REGIONS: &[NeutralRegion] = &[
    NeutralRegion {
        at: (-16.0, 0.0),
        rich: true,
        sea: false,
    },
    NeutralRegion {
        at: (-60.0, 44.0),
        rich: false,
        sea: false,
    },
    NeutralRegion {
        at: (-60.0, -44.0),
        rich: false,
        sea: false,
    },
    NeutralRegion {
        at: (20.0, 24.0),
        rich: false,
        sea: false,
    },
    NeutralRegion {
        at: (20.0, -24.0),
        rich: false,
        sea: false,
    },
    NeutralRegion {
        at: (62.0, 40.0),
        rich: false,
        sea: true,
    },
    NeutralRegion {
        at: (62.0, -40.0),
        rich: false,
        sea: true,
    },
];
/// The river, its bases north and south of it, mirrored across z = 0: the ford rich, held by
/// whoever holds the crossing, and two each side, west and east.
const RIVER_REGIONS: &[NeutralRegion] = &[
    NeutralRegion {
        at: (-53.0, 0.0),
        rich: true,
        sea: false,
    },
    NeutralRegion {
        at: (-52.0, 30.0),
        rich: false,
        sea: false,
    },
    NeutralRegion {
        at: (-52.0, -30.0),
        rich: false,
        sea: false,
    },
    NeutralRegion {
        at: (52.0, 26.0),
        rich: false,
        sea: false,
    },
    NeutralRegion {
        at: (52.0, -26.0),
        rich: false,
        sea: false,
    },
];

/// The duel's hills: mirrored through the middle, as the bases are.
const DUEL_HILLS: &[Hill] = &[
    Hill {
        at: (20.0, 24.0),
        radius: 14.0,
        height: 5.0,
    },
    Hill {
        at: (-20.0, -24.0),
        radius: 14.0,
        height: 5.0,
    },
];

impl MapSpec {
    /// The 1v1 map: 160 × 160 m (design document, section 9), all land.
    /// Two hills between the middle and the open corners, mirrored, 5 m high and 14 m round: high
    /// ground to fight over off the flag points (the document gives the rule, not the hills; a
    /// test map's, 2026-12-06).
    pub const DUEL: MapSpec = MapSpec {
        size: 160.0,
        sea: None,
        river: None,
        islands: None,
        regions: Cow::Borrowed(DUEL_REGIONS),
        hills: Cow::Borrowed(DUEL_HILLS),
        template: None,
    };

    /// The 1v1 coast test map: the duel's 160 m with a sea along the east edge. The document gives
    /// the map type, not its measures: the shore about 34 m east of the centre, wandering 4 m in
    /// and out every 70 m of coast, then 10 m of shallows and some 30 m of deep water (phase 4,
    /// 2026-12-03).
    pub const COAST: MapSpec = MapSpec {
        size: 160.0,
        sea: Some(Sea {
            shore: 34.0,
            shallows: 10.0,
            wander: 4.0,
            bay: 70.0,
            west: false,
        }),
        river: None,
        islands: None,
        regions: Cow::Borrowed(COAST_REGIONS),
        hills: Cow::Borrowed(&[]),
        template: None,
    };

    /// The 1v1 river test map, for the bridge: the duel's 160 m cut in two from west to east by a
    /// river 8 m wide, wandering 3 m north and south every 60 m, waded at one ford 6 m long in the
    /// west. The document gives the map type, and section 9's Nehir Boyu (three fords, bridge
    /// places) is phase 7's; these measures are a test's (phase 4, 2026-12-06).
    pub const RIVER: MapSpec = MapSpec {
        size: 160.0,
        sea: None,
        river: Some(River {
            runs: Runs::WestEast,
            course: 0.0,
            width: 8.0,
            narrow: 8.0,
            taper: 0.0,
            wander: 3.0,
            bend: 60.0,
            turned: false,
            fords: Cow::Borrowed(&[(-56.0, -50.0)]),
            narrows: Cow::Borrowed(&[]),
        }),
        islands: None,
        regions: Cow::Borrowed(RIVER_REGIONS),
        hills: Cow::Borrowed(&[]),
        template: None,
    };

    pub fn half_extent(&self) -> f32 {
        self.size * 0.5
    }

    /// Cells along one edge.
    pub fn cells(&self) -> i32 {
        (self.size / CELL_SIZE).round() as i32
    }

    /// The ground at world `(x, z)`: land on a map without water.
    pub fn surface_at(&self, x: f32, z: f32) -> Surface {
        if let Some(islands) = &self.islands {
            return islands.surface_at(x, z);
        }
        match self.sea.map(|s| s.surface_at(x, z)) {
            Some(Surface::Land) | None => self
                .river
                .as_ref()
                .and_then(|r| r.surface_at(x, z))
                .unwrap_or(Surface::Land),
            Some(water) => water,
        }
    }

    /// Every cell's centre, world `(x, z)`.
    fn cell_centres(&self) -> impl Iterator<Item = Vec2> {
        let (n, half) = (self.cells(), self.half_extent());
        (0..n).flat_map(move |x| {
            (0..n).map(move |z| {
                Vec2::new(
                    -half + (x as f32 + 0.5) * CELL_SIZE,
                    -half + (z as f32 + 0.5) * CELL_SIZE,
                )
            })
        })
    }

    /// The water cells' centres, world `(x, z)`, with their ground.
    pub fn water(&self) -> impl Iterator<Item = (Vec2, Surface)> + '_ {
        self.cell_centres()
            .map(|at| (at, self.surface_at(at.x, at.y)))
            .filter(|(_, s)| *s != Surface::Land)
    }

    /// The placement grid over the whole map: where buildings and blocking resource nodes take
    /// room, its water marked — built on by sea buildings alone, half on it. It shares its cells
    /// with [`nav_grid`](Self::nav_grid).
    pub fn placement_grid(&self) -> gizmo::rts::PlacementGrid {
        let mut grid =
            gizmo::rts::PlacementGrid::centred(CELL_SIZE, self.cells() as u32, self.cells() as u32);
        for (at, _) in self.water() {
            let (x, z) = grid.cell_at(Vec3::new(at.x, 0.0, at.y));
            grid.set_water(
                gizmo::rts::CellRect {
                    x,
                    z,
                    width: 1,
                    depth: 1,
                },
                true,
            );
        }
        grid
    }

    /// The pathfinding grid over the whole map, empty of obstacles, its water marked: walked on by
    /// no one, sailed by boats.
    pub fn nav_grid(&self) -> NavGrid {
        let mut grid = NavGrid::centred_on(CELL_SIZE, self.cells(), self.cells(), Vec3::ZERO);
        // Obstacles are placed by the game, not rebuilt from physics colliders.
        grid.needs_rebuild = false;
        for (at, surface) in self.water().collect::<Vec<_>>() {
            grid.set_surface_world(Vec3::new(at.x, 0.0, at.y), surface);
        }
        grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gizmo::ai::{Mover, Travel};
    use gizmo::rts::CellRect;

    #[test]
    fn the_duel_map_is_an_80_by_80_grid_around_the_origin() {
        let grid = MapSpec::DUEL.nav_grid();
        assert_eq!((grid.width, grid.height), (80, 80));
        let walkable = |x: f32, z: f32| grid.is_walkable(grid.world_to_grid(Vec3::new(x, 0.0, z)));
        assert!(walkable(-79.0, 79.0));
        assert!(!walkable(81.0, 0.0));
        assert!(!grid.has_water());
    }

    #[test]
    fn the_coast_runs_land_shallows_deep_from_west_to_east() {
        let map = MapSpec::COAST;
        let sea = map.sea.unwrap();
        for z in [-79.0, -40.0, 0.0, 17.5, 35.0, 79.0] {
            let shore = sea.shore_at(z);
            assert!(
                (30.0..=38.0).contains(&shore),
                "the shore wanders within its 4 m: {shore} at {z}"
            );
            assert_eq!(map.surface_at(shore - 0.1, z), Surface::Land);
            assert_eq!(map.surface_at(shore + 0.1, z), Surface::Shallow);
            assert_eq!(map.surface_at(shore + 10.1, z), Surface::Deep);
            assert_eq!(
                map.surface_at(79.0, z),
                Surface::Deep,
                "deep water out to the edge"
            );
        }
        // It wanders: out at one point of the bay, in at another.
        assert_eq!(sea.shore_at(0.0), 38.0);
        assert_eq!(sea.shore_at(35.0), 30.0);
    }

    #[test]
    fn soldiers_keep_to_the_land_boats_to_the_water_and_nothing_is_built_on_it() {
        let map = MapSpec::COAST;
        let (nav, place) = (map.nav_grid(), map.placement_grid());
        let cell = |x: f32| nav.world_to_grid(Vec3::new(x, 0.0, 0.0));
        let at = |travel: Travel, x: f32| nav.walkable_as(cell(x), Mover::new(travel, None));
        // Land, shallows (shore at 38 m by z = 0), deep water.
        for (x, land, boat, galleon) in [
            (0.0, true, false, false),
            (41.0, false, true, false),
            (60.0, false, true, true),
        ] {
            assert_eq!(at(Travel::Land, x), land, "walking at {x}");
            assert_eq!(at(Travel::ShallowDraught, x), boat, "a boat at {x}");
            assert_eq!(at(Travel::DeepDraught, x), galleon, "a galleon at {x}");
            let (cx, cz) = place.cell_at(Vec3::new(x, 0.0, 0.0));
            assert_eq!(
                place.is_free(CellRect {
                    x: cx,
                    z: cz,
                    width: 1,
                    depth: 1
                }),
                land,
                "building at {x}"
            );
        }
        // A soldier sent across the sea goes no farther than the shore.
        let to = nav.find_path(Vec3::new(0.0, 0.0, 0.0), Vec3::new(60.0, 0.0, 0.0));
        assert!(
            to.is_none_or(|p| p.iter().all(|w| map.surface_at(w.x, w.z) == Surface::Land)),
            "a land path never wets its feet"
        );
    }

    /// The river cuts the map in two: walked across only at its ford, sailed by a boat all along,
    /// never by a galleon, built on by no one.
    #[test]
    fn the_river_is_waded_at_its_ford_and_sailed_all_along() {
        let map = MapSpec::RIVER;
        let river = map.river.clone().unwrap();
        for x in [-79.0, -30.0, 0.0, 15.0, 45.0, 79.0] {
            let middle = river.middle_at(x);
            assert!(
                (-3.0..=3.0).contains(&middle),
                "it wanders within its 3 m: {middle} at {x}"
            );
            assert_eq!(map.surface_at(x, middle + 4.1), Surface::Land);
            assert_eq!(map.surface_at(x, middle - 4.1), Surface::Land);
            assert_eq!(map.surface_at(x, middle), Surface::Shallow);
        }
        assert_eq!(map.surface_at(-53.0, river.middle_at(-53.0)), Surface::Ford);
        let nav = map.nav_grid();
        let walk = nav
            .find_path(Vec3::new(0.0, 0.0, -30.0), Vec3::new(0.0, 0.0, 30.0))
            .expect("across at the ford");
        assert!(
            walk.iter()
                .all(|w| matches!(map.surface_at(w.x, w.z), Surface::Land | Surface::Ford)),
            "dry feet but at the ford"
        );
        assert!(
            walk.iter()
                .any(|w| map.surface_at(w.x, w.z) == Surface::Ford),
            "by the ford"
        );
        let sail = |travel: Travel| {
            nav.walkable_as(
                nav.world_to_grid(Vec3::new(40.0, 0.0, river.middle_at(40.0))),
                Mover::new(travel, None),
            )
        };
        assert!(sail(Travel::ShallowDraught) && !sail(Travel::DeepDraught) && !sail(Travel::Land));
        let place = map.placement_grid();
        let (cx, cz) = place.cell_at(Vec3::new(40.0, 0.0, river.middle_at(40.0)));
        assert!(
            !place.is_free(CellRect {
                x: cx,
                z: cz,
                width: 1,
                depth: 1
            }),
            "nothing built on it"
        );
    }
}
