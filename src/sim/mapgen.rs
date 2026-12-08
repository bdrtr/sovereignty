//! The map generator (design document, section 9): a map made from a template and a seed, the
//! same seed always the same map, on every machine.
//!
//! A map is **symmetric**, so no start is better than another: everything the generator lays it
//! lays in one part of the map and copies into the others —
//!
//! - **turned** about the centre: half a turn for two players or two teams, a quarter turn at a
//!   time for four for themselves;
//! - **mirrored** north to south, for a map with a sea along its east edge (a coast), which a turn
//!   would put on the other side; for four, mirrored east to west as well, the sea along both
//!   edges, each player near one of them.
//!
//! A river runs from the north edge to the south through the centre, its own half turn, between
//! the two sides of a map turned once (none for four for themselves: it parts a map in two). Its
//! fords are neutral regions, rich (section 9: "geçit bölgeleri zengin bölge sayılır").
//!
//! The bases' places are the size's (`data/maps.ron`); then, in that order, the neutral flag
//! points (one in the middle when their count leaves one over, on the symmetry's centre or axis;
//! on a river its fords first; else the ones nearest the centre rich), the sea's regions on its
//! deep water, the hills, the forests,
//! the game about each neutral point and a gold mine in each rich region. Each is tried at random
//! places until one keeps its distances from what is already there — from the bases, the flag
//! points, the water, the map's edge — and is left out if none does.
//!
//! Exact, so the same everywhere: the dice are integers ([`Dice`], SplitMix64), and the places are
//! made from them by adding, multiplying and square roots — no `sin`, whose last bit may differ
//! between machines. A quarter turn is `(x, z) → (−z, x)`, exact.

use std::borrow::Cow;

use gizmo::ai::Surface;
use gizmo::prelude::*;

use super::ground::Hill;
use super::map::{MapSpec, River, Runs, Sea};
use super::region::NeutralRegion;
use super::scenario::{MapNode, PlayerStart, Scenario};
use super::PlayerId;
use crate::data::maps::{MapSize, MapTemplate, RiverRules};
use crate::data::GameData;
use crate::grid::CELL_SIZE;

/// How many random places are tried for one thing before it is left out.
const TRIES: u32 = 4000;
/// How many times a flag point's distance is shortened by a tenth when no place keeps it.
const SHRINKS: u32 = 6;

/// Why no map was made.
#[derive(Debug, PartialEq)]
pub enum MapError {
    UnknownTemplate(String),
    UnknownSize(String),
    /// The template is mirrored and the size has no mirrored bases.
    NotAtThisSize { template: String, size: String },
    /// The size's bases are copied neither twice nor four times.
    Symmetry(String),
    /// A coast for four, and the template does not say where its two shores run.
    TwoSeas(String),
    /// The neutral regions do not share out among the symmetry's parts with at most one over.
    Regions(String),
    /// No room was found for a flag point even at a shorter distance.
    NoRoom(String),
}

impl std::fmt::Display for MapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MapError::UnknownTemplate(t) => write!(f, "no map template \"{t}\" in maps.ron"),
            MapError::UnknownSize(s) => write!(f, "no map size \"{s}\" in maps.ron"),
            MapError::NotAtThisSize { template, size } => write!(f, "the \"{template}\" template has no map for \"{size}\""),
            MapError::Symmetry(s) => write!(f, "size \"{s}\": its bases must be copied two or four times"),
            MapError::TwoSeas(t) => write!(f, "template \"{t}\": a coast for four needs its sea's shore_with_two"),
            MapError::Regions(s) => write!(f, "size \"{s}\": its neutral regions do not share out evenly"),
            MapError::NoRoom(what) => write!(f, "no room on the map for {what}"),
        }
    }
}

impl std::error::Error for MapError {}

/// Seeded dice: SplitMix64, integers only.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// In `0..1`, exactly a multiple of 2⁻²⁴.
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, (from, to): (f32, f32)) -> f32 {
        from + (to - from) * self.unit()
    }

    fn count(&mut self, (from, to): (u32, u32)) -> u32 {
        from + (self.next() % u64::from(to - from + 1)) as u32
    }

    /// A point `near` to `far` from the origin, every way alike: tried in the square about it.
    fn around(&mut self, (near, far): (f32, f32)) -> Vec2 {
        loop {
            let p = Vec2::new(self.unit() * 2.0 - 1.0, self.unit() * 2.0 - 1.0) * far;
            let d = p.length();
            if d >= near && d <= far && d > 0.0 {
                return p;
            }
        }
    }
}

/// How the map's parts copy one another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Symmetry {
    /// Turned about the centre, two or four times.
    Turned(u32),
    /// Mirrored north to south, and for four east to west as well.
    Mirrored(u32),
}

impl Symmetry {
    fn parts(self) -> u32 {
        match self {
            Symmetry::Turned(n) | Symmetry::Mirrored(n) => n,
        }
    }

    /// `p` and its copies, `p` first.
    fn images(self, p: Vec2) -> Vec<Vec2> {
        match self {
            Symmetry::Turned(4) => vec![p, Vec2::new(-p.y, p.x), -p, Vec2::new(p.y, -p.x)],
            Symmetry::Turned(_) => vec![p, -p],
            Symmetry::Mirrored(4) => vec![p, Vec2::new(p.x, -p.y), Vec2::new(-p.x, p.y), -p],
            Symmetry::Mirrored(_) => vec![p, Vec2::new(p.x, -p.y)],
        }
    }
}

/// The middle of the cell `p` is in: a node stands in one cell, and the middle's copies are
/// cells' middles too (the map is centred and a whole number of cells).
fn cell_middle(p: Vec2) -> Vec2 {
    ((p / CELL_SIZE).floor() + 0.5) * CELL_SIZE
}

/// The stretches `length` long about the places `shares` name along a river (see
/// [`RiverRules::places`]), their ends on the cells' edges so that a stretch and its half turn take
/// the same cells.
fn stretches(shares: &[f32], length: f32, half: f32) -> Vec<(f32, f32)> {
    let edge = |at: f32| (at / CELL_SIZE).round() * CELL_SIZE;
    RiverRules::places(shares, half).into_iter().map(|a| (edge(a - length * 0.5), edge(a + length * 0.5))).collect()
}

/// Makes the map of `template` at `size` for `seed`, its players playing the test duel's nation
/// until told others ([`Scenario::with_nations`]).
pub fn generate(data: &GameData, template: &str, size: &str, seed: u64) -> Result<Scenario, MapError> {
    let rules = &data.maps;
    let t = rules.templates.get(template).ok_or_else(|| MapError::UnknownTemplate(template.into()))?;
    let s = rules.sizes.get(size).ok_or_else(|| MapError::UnknownSize(size.into()))?;
    let bases = if t.mirrored { &s.mirrored } else { &s.turned };
    if !rules.makes(template, size) {
        return Err(MapError::NotAtThisSize { template: template.into(), size: size.into() });
    }
    let symmetry = match (s.players / bases.len() as u32, t.mirrored) {
        (n @ (2 | 4), false) => Symmetry::Turned(n),
        (n @ (2 | 4), true) => Symmetry::Mirrored(n),
        _ => return Err(MapError::Symmetry(size.into())),
    };
    if symmetry == Symmetry::Mirrored(4) && t.sea.is_some_and(|s| s.shore_with_two.is_none()) {
        return Err(MapError::TwoSeas(template.into()));
    }
    let mut maker = Maker::new(data, t, s, symmetry, seed);
    maker.bases(bases);
    maker.flag_points(size)?;
    maker.sea_regions();
    maker.hills();
    maker.forests();
    maker.game_and_mines();
    tracing::debug!(template, size, seed, regions = maker.regions.len(), hills = maker.hills.len(), nodes = maker.nodes.len(), "map generated");
    let mut scenario = maker.finish();
    scenario.map.template = Some(Cow::Owned(template.to_string()));
    Ok(scenario)
}

/// A map being made.
struct Maker<'a> {
    data: &'a GameData,
    template: &'a MapTemplate,
    size: &'a MapSize,
    symmetry: Symmetry,
    dice: Dice,
    half: f32,
    sea: Option<Sea>,
    river: Option<River>,
    bases: Vec<Vec2>,
    regions: Vec<NeutralRegion>,
    hills: Vec<Hill>,
    /// Forests' centres and radii, kept apart from one another.
    forests: Vec<(Vec2, f32)>,
    nodes: Vec<MapNode>,
}

impl<'a> Maker<'a> {
    fn new(data: &'a GameData, template: &'a MapTemplate, size: &'a MapSize, symmetry: Symmetry, seed: u64) -> Self {
        let half = size.size * 0.5;
        let two = symmetry == Symmetry::Mirrored(4);
        let sea = template.sea.map(|s| Sea { shore: if two { s.shore_with_two.unwrap_or(s.shore) } else { s.shore } * half, shallows: s.shallows, wander: s.wander, bay: s.bay, west: two });
        let mut dice = Dice(seed);
        let river = template.river.as_ref().map(|r| {
            let (wander, bend) = (dice.range(r.wander), dice.range(r.bend));
            River {
                runs: Runs::NorthSouth,
                course: 0.0,
                width: r.width,
                narrow: r.narrow,
                taper: r.taper,
                wander,
                bend,
                turned: true,
                fords: Cow::Owned(stretches(&r.fords, r.ford, half)),
                narrows: Cow::Owned(stretches(&r.narrows, r.narrow_length, half)),
            }
        });
        Self { data, template, size, symmetry, dice, half, sea, river, bases: Vec::new(), regions: Vec::new(), hills: Vec::new(), forests: Vec::new(), nodes: Vec::new() }
    }

    fn layout(&self) -> crate::data::maps::MapLayout {
        self.data.maps.layout
    }

    fn flag_radius(&self) -> f32 {
        self.data.rules.regions.flag_radius
    }

    fn surface(&self, p: Vec2) -> Surface {
        match (&self.sea, &self.river) {
            (Some(s), _) => s.surface_at(p.x, p.y),
            (None, Some(r)) => r.surface_at(p.x, p.y).unwrap_or(Surface::Land),
            (None, None) => Surface::Land,
        }
    }

    /// Whether the disc of `radius` about `p` is on the map, a cell in from its edge, and land at
    /// its middle and its four sides — and wholly clear of a river.
    fn on_land(&self, p: Vec2, radius: f32) -> bool {
        p.abs().max_element() + radius <= self.half - CELL_SIZE
            && [Vec2::ZERO, Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].iter().all(|d| self.surface(p + *d * radius) == Surface::Land)
            && self.river.as_ref().is_none_or(|r| r.clear_of(p.x, p.y, radius))
    }

    /// A river's fords' flag points, on the ford, in the middle of the river: the one at the
    /// centre alone, then each with its half turn.
    fn fords(&self) -> Vec<Vec<Vec2>> {
        let (Some(river), Some(rules)) = (&self.river, &self.template.river) else { return Vec::new() };
        let ahead = RiverRules::places(&rules.fords, self.half).into_iter().filter(|a| *a >= 0.0);
        ahead
            .map(|a| {
                let (x, z) = river.world(a, river.middle_at(a));
                if a == 0.0 { vec![Vec2::new(x, z)] } else { self.symmetry.images(Vec2::new(x, z)) }
            })
            .collect()
    }

    /// A random place on the map, its edge's margin kept.
    fn somewhere(&mut self) -> Vec2 {
        let reach = self.half - self.layout().edge;
        Vec2::new(self.dice.range((-reach, reach)), self.dice.range((-reach, reach)))
    }

    /// The first random place whose copies all pass `fits` and are `apart` from one another: its
    /// copies, or none after [`TRIES`].
    fn place(&mut self, apart: f32, fits: impl Fn(&Self, Vec2) -> bool, mut at: impl FnMut(&mut Self) -> Vec2) -> Option<Vec<Vec2>> {
        for _ in 0..TRIES {
            let p = at(self);
            let images = self.symmetry.images(p);
            let separate = images.iter().enumerate().all(|(i, a)| images[i + 1..].iter().all(|b| a.distance(*b) >= apart));
            if separate && images.iter().all(|q| fits(self, *q)) {
                return Some(images);
            }
        }
        None
    }

    fn bases(&mut self, shares: &[(f32, f32)]) {
        for &(x, z) in shares {
            self.bases.extend(self.symmetry.images(Vec2::new(x, z) * self.half));
        }
    }

    /// The neutral flag points: one in the middle when their count leaves one over, the rest in
    /// copies. On a river its fords are the first and the rich ones, the one at the centre the
    /// middle; elsewhere the copies nearest the centre are rich.
    fn flag_points(&mut self, size: &str) -> Result<(), MapError> {
        let parts = self.symmetry.parts();
        let (n, middle) = (self.size.neutral, self.size.neutral % parts);
        if middle > 1 {
            return Err(MapError::Regions(size.into()));
        }
        let fords = self.fords();
        let (ford_middle, ford_sets): (Vec<Vec<Vec2>>, Vec<Vec<Vec2>>) = fords.into_iter().partition(|f| f.len() == 1);
        let river = self.river.is_some();
        if river && (ford_middle.len() as u32 != middle || ford_sets.len() as u32 > (n - middle) / parts) {
            return Err(MapError::Regions(size.into()));
        }
        let radius = self.flag_radius();
        let mut gap = self.layout().region_gap;
        let mut points: Vec<Vec2> = Vec::new();
        if middle == 1 {
            let centre = match (ford_middle.first(), self.symmetry) {
                (Some(ford), _) => Some(ford[0]),
                (None, Symmetry::Turned(_) | Symmetry::Mirrored(4)) => Some(Vec2::ZERO),
                // On the axis, on land, clear of the bases.
                (None, Symmetry::Mirrored(_)) => {
                    let reach = self.half - self.layout().edge;
                    let mut found = None;
                    for _ in 0..TRIES {
                        let p = Vec2::new(self.dice.range((-reach, reach)), 0.0);
                        if self.on_land(p, radius) && self.bases.iter().all(|b| b.distance(p) >= gap) {
                            found = Some(p);
                            break;
                        }
                    }
                    found
                }
            };
            points.push(centre.ok_or_else(|| MapError::NoRoom("the middle flag point".into()))?);
        }
        let mut sets: Vec<Vec<Vec2>> = ford_sets.clone();
        points.extend(ford_sets.iter().flatten());
        for i in ford_sets.len() as u32..(n - middle) / parts {
            let mut found = None;
            for _ in 0..=SHRINKS {
                let (bases, taken) = (self.bases.clone(), points.clone());
                found = self.place(
                    gap,
                    |m, q| m.on_land(q, radius) && bases.iter().chain(&taken).all(|o| o.distance(q) >= gap),
                    |m| m.somewhere(),
                );
                if found.is_some() {
                    break;
                }
                gap *= 0.9;
            }
            let set = found.ok_or_else(|| MapError::NoRoom(format!("neutral flag point {}", i + 1)))?;
            points.extend(&set);
            sets.push(set);
        }
        let rich = |i: usize| if river { i < ford_sets.len() } else { Some(i) == sets.iter().enumerate().min_by(|a, b| a.1[0].length().total_cmp(&b.1[0].length())).map(|(i, _)| i) };
        if middle == 1 {
            self.regions.push(NeutralRegion { at: (points[0].x, points[0].y), rich: river, sea: false });
        }
        for (i, set) in sets.iter().enumerate() {
            self.regions.extend(set.iter().map(|p| NeutralRegion { at: (p.x, p.y), rich: rich(i), sea: false }));
        }
        Ok(())
    }

    /// The sea's regions, on its deep water, their rings on it.
    fn sea_regions(&mut self) {
        let (Some(sea), Some(rules)) = (self.sea, self.template.sea) else { return };
        let radius = self.flag_radius();
        let gap = self.layout().region_gap;
        for _ in 0..rules.regions.div_ceil(self.symmetry.parts()) {
            let taken: Vec<Vec2> = self.regions.iter().map(|r| Vec2::new(r.at.0, r.at.1)).chain(self.bases.iter().copied()).collect();
            let reach = self.half - self.layout().edge;
            let fits = |m: &Self, q: Vec2| {
                [Vec2::ZERO, Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].iter().all(|d| m.surface(q + *d * radius) == Surface::Deep) && taken.iter().all(|o| o.distance(q) >= gap)
            };
            let at = |m: &mut Self| Vec2::new(m.dice.range((sea.shore + sea.wander + sea.shallows, reach)), m.dice.range((-reach, reach)));
            match self.place(gap, fits, at) {
                Some(set) => self.regions.extend(set.iter().map(|p| NeutralRegion { at: (p.x, p.y), rich: false, sea: true })),
                None => tracing::warn!(template = %self.template.name, "no room for a sea region; left out"),
            }
        }
    }

    fn points(&self) -> Vec<Vec2> {
        self.regions.iter().map(|r| Vec2::new(r.at.0, r.at.1)).collect()
    }

    /// Hills on land, clear of the bases (by the base's room and the hill's radius) and of the flag
    /// points' rings, apart from one another.
    fn hills(&mut self) {
        let rules = self.template.hills;
        let (layout, ring) = (self.layout(), self.flag_radius());
        for _ in 0..rules.count.div_ceil(self.symmetry.parts()) {
            let (radius, height) = (self.dice.range(rules.radius), self.dice.range(rules.height));
            let (bases, points, hills) = (self.bases.clone(), self.points(), self.hills.clone());
            let fits = |m: &Self, q: Vec2| {
                m.on_land(q, radius)
                    && bases.iter().all(|b| b.distance(q) >= layout.base_clear + radius)
                    && points.iter().all(|p| p.distance(q) >= ring + layout.point_clear)
                    && hills.iter().all(|h| Vec2::new(h.at.0, h.at.1).distance(q) >= (h.radius + radius) * 0.8)
            };
            match self.place(radius * 1.6, fits, |m| m.somewhere()) {
                Some(set) => self.hills.extend(set.iter().map(|p| Hill { at: (p.x, p.y), radius, height })),
                None => tracing::debug!(radius, "no room for a hill; left out"),
            }
        }
    }

    /// Forests: clumps of trees on land, clear of the bases' room and of the flag points' rings,
    /// apart from one another, a tree to a cell.
    fn forests(&mut self) {
        let rules = self.template.forests;
        let (layout, ring) = (self.layout(), self.flag_radius());
        let tree = self.data.maps.neutral.tree.clone();
        for _ in 0..rules.count.div_ceil(self.symmetry.parts()) {
            let (radius, trees) = (self.dice.range(rules.radius), self.dice.count(rules.trees));
            let (bases, points, forests) = (self.bases.clone(), self.points(), self.forests.clone());
            let fits = |m: &Self, q: Vec2| {
                m.on_land(q, radius)
                    && bases.iter().all(|b| b.distance(q) >= layout.base_clear + radius)
                    && points.iter().all(|p| p.distance(q) >= ring + layout.point_clear + radius)
                    && forests.iter().all(|(c, r)| c.distance(q) >= r + radius)
            };
            let Some(set) = self.place(radius * 2.0, fits, |m| m.somewhere()) else {
                tracing::debug!(radius, "no room for a forest; left out");
                continue;
            };
            let centre = set[0];
            self.forests.extend(set.iter().map(|c| (*c, radius)));
            // The trees of the first copy, each in a cell of its own, copied with it.
            let mut cells: Vec<Vec2> = Vec::new();
            for _ in 0..trees * 8 {
                if cells.len() as u32 == trees {
                    break;
                }
                let at = cell_middle(centre + self.dice.around((0.0, radius)));
                if !cells.contains(&at) && self.surface(at) == Surface::Land {
                    cells.push(at);
                }
            }
            for at in cells {
                self.nodes.extend(self.symmetry.images(at).into_iter().map(|p| MapNode { kind: tree.clone(), at: p, amount: None }));
            }
        }
    }

    /// Game about every neutral land flag point, and a gold mine by every rich one: laid about the
    /// first copy of each, copied with it — the middle point's shared out among the copies.
    fn game_and_mines(&mut self) {
        let neutral = self.data.maps.neutral.clone();
        let parts = self.symmetry.parts() as usize;
        let land: Vec<NeutralRegion> = self.regions.iter().filter(|r| !r.sea).copied().collect();
        // A middle point is its own copy; the others come in runs of `parts`.
        let middle = land.len() % parts;
        let firsts: Vec<(NeutralRegion, u32)> = land[..middle]
            .iter()
            .map(|r| (*r, self.template.game.div_ceil(parts as u32)))
            .chain(land[middle..].iter().step_by(parts).map(|r| (*r, self.template.game)))
            .collect();
        for (region, game) in firsts {
            let centre = Vec2::new(region.at.0, region.at.1);
            for _ in 0..game {
                if let Some(at) = self.near(centre, neutral.game_distance) {
                    self.nodes.extend(self.symmetry.images(at).into_iter().map(|p| MapNode { kind: neutral.game.clone(), at: p, amount: None }));
                }
            }
            if region.rich {
                if let Some(at) = self.near(centre, neutral.rich_mine.distance) {
                    self.nodes.extend(self.symmetry.images(at).into_iter().map(|p| MapNode { kind: neutral.rich_mine.kind.clone(), at: p, amount: Some(neutral.rich_mine.amount) }));
                }
            }
        }
    }

    /// A cell's middle `distance` from `centre`, on land and clear of the bases' room with its
    /// copies; none if twenty tries find none.
    fn near(&mut self, centre: Vec2, distance: (f32, f32)) -> Option<Vec2> {
        for _ in 0..20 {
            let p = cell_middle(centre + self.dice.around(distance));
            let clear = self.layout().base_clear;
            if self.symmetry.images(p).iter().all(|q| self.on_land(*q, 0.0) && self.bases.iter().all(|b| b.distance(*q) >= clear)) {
                return Some(p);
            }
        }
        None
    }

    fn finish(self) -> Scenario {
        let players = self
            .bases
            .iter()
            .enumerate()
            .map(|(i, base)| PlayerStart { player: PlayerId(i as u8), base: *base, nation: Scenario::NATION.into() })
            .collect();
        let map = MapSpec { size: self.size.size, sea: self.sea, river: self.river, regions: Cow::Owned(self.regions), hills: Cow::Owned(self.hills), template: None };
        Scenario { map, players, nodes: self.nodes, settings: None }
    }
}
