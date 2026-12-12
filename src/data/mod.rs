//! Game data: units, buildings, technologies and nations, read from the RON files under `data/`.
//!
//! Every balance value lives there, never in code (design document, section 13): a designer changes
//! a number without touching Rust. This module reads the files, parses them against [`schema`],
//! and checks them against each other — a duplicate id, a building that trains a unit that does
//! not exist. A bad file fails with its path, line and column.

pub mod ai;
pub mod difficulty;
mod error;
pub mod maps;
pub mod palette;
pub mod schema;
pub mod tutorial;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;

pub use ai::{AiData, Opening, OpeningStep, PlanRules, StrategyRules, UnitRules};
pub use difficulty::{Difficulties, Difficulty};
pub use error::DataError;
pub use maps::MapRules;
pub use palette::{Colour, Palette};
pub use schema::*;
pub use tutorial::TutorialDef;

/// The whole of `data/`, checked. Maps are ordered so that iterating them is the same everywhere.
#[derive(Clone, Debug)]
pub struct GameData {
    pub units: BTreeMap<String, UnitDef>,
    pub buildings: BTreeMap<String, BuildingDef>,
    pub techs: BTreeMap<String, TechDef>,
    pub nations: BTreeMap<String, NationDef>,
    pub resources: BTreeMap<String, ResourceDef>,
    /// Advancing into each age after the first, by age.
    pub ages: BTreeMap<Age, AgeDef>,
    pub rules: MatchRules,
    pub palette: Palette,
    /// The map generator's sizes and templates (`maps.ron`); none without the file.
    pub maps: MapRules,
    /// The computer opponents' difficulty levels (`difficulty.ron`); none without the file, and
    /// then no computer opponent plays.
    pub difficulty: Difficulties,
    /// The computer opponent's rules (`ai/strategy.ron` and `ai/plan.ron`); none without them,
    /// and then no computer opponent plays.
    pub ai: Option<AiData>,
    /// The tutorial mission (`tutorial.ron`); none without the file, and then the menu offers none.
    pub tutorial: Option<TutorialDef>,
}

impl GameData {
    /// Reads `units.ron`, `buildings.ron`, `resources.ron`, `match.ron` and `palette.ron`
    /// (required), `techs.ron`, `ages.ron`, `maps.ron`, `nations/*.ron`, `ai/strategy.ron` (with
    /// `ai/plan.ron`, `ai/units.ron` and `ai/openings/`) and `tutorial.ron` (when present) from
    /// `dir`.
    pub fn load(dir: &Path) -> Result<Self, DataError> {
        let units_file = dir.join("units.ron");
        let buildings_file = dir.join("buildings.ron");
        let techs_file = dir.join("techs.ron");
        let palette_file = dir.join("palette.ron");
        let resources_file = dir.join("resources.ron");
        let rules_file = dir.join("match.ron");
        let ages_file = dir.join("ages.ron");
        let maps_file = dir.join("maps.ron");
        let difficulty_file = dir.join("difficulty.ron");
        let ai_file = dir.join("ai").join("strategy.ron");
        let plan_file = dir.join("ai").join("plan.ron");
        let units_rules_file = dir.join("ai").join("units.ron");
        let tutorial_file = dir.join("tutorial.ron");

        let units: Vec<UnitDef> = read_ron(&units_file)?;
        let buildings: Vec<BuildingDef> = read_ron(&buildings_file)?;
        let techs: Vec<TechDef> = if present(&techs_file) {
            read_ron(&techs_file)?
        } else {
            Vec::new()
        };
        let resources: Vec<ResourceDef> = read_ron(&resources_file)?;
        let rules: MatchRules = read_ron(&rules_file)?;
        let ages: Vec<AgeDef> = if present(&ages_file) {
            read_ron(&ages_file)?
        } else {
            Vec::new()
        };
        let palette: Palette = read_ron(&palette_file)?;
        let maps: MapRules = if present(&maps_file) {
            read_ron(&maps_file)?
        } else {
            MapRules::default()
        };
        let difficulty: Difficulties = if present(&difficulty_file) {
            read_ron(&difficulty_file)?
        } else {
            Difficulties::default()
        };
        if let Some(problem) = present(&difficulty_file)
            .then(|| difficulty.problem())
            .flatten()
        {
            return Err(invalid(&difficulty_file, problem));
        }
        if present(&ai_file) && !present(&difficulty_file) {
            return Err(invalid(
                &difficulty_file,
                "the computer opponent's difficulty levels are missing beside its strategy",
            ));
        }
        let ai: Option<AiData> = match (present(&ai_file), present(&plan_file)) {
            (true, true) => Some(AiData {
                strategy: read_ron(&ai_file)?,
                plan: read_ron(&plan_file)?,
                units: read_ron(&units_rules_file)?,
                openings: read_openings(dir)?,
            }),
            (false, false) => None,
            (true, false) => {
                return Err(invalid(
                    &plan_file,
                    "the computer opponent's plan is missing beside its strategy",
                ))
            }
            (false, true) => {
                return Err(invalid(
                    &ai_file,
                    "the computer opponent's strategy is missing beside its plan",
                ))
            }
        };
        let tutorial: Option<TutorialDef> = if present(&tutorial_file) {
            Some(read_ron(&tutorial_file)?)
        } else {
            None
        };
        if let Some(problem) = palette.problem() {
            return Err(invalid(&palette_file, problem));
        }

        let mut nations = BTreeMap::new();
        let mut nation_files = BTreeMap::new();
        for file in ron_files_in(&dir.join("nations"))? {
            let nation: NationDef = read_ron(&file)?;
            check_id(&file, &nation.id)?;
            nation_files.insert(nation.id.clone(), file.clone());
            if nations.insert(nation.id.clone(), nation).is_some() {
                return Err(invalid(
                    &file,
                    "this nation id is already used by another file",
                ));
            }
        }

        let data = GameData {
            units: by_id(&units_file, units, |u| &u.id)?,
            buildings: by_id(&buildings_file, buildings, |b| &b.id)?,
            techs: by_id(&techs_file, techs, |t| &t.id)?,
            nations,
            resources: by_id(&resources_file, resources, |r| &r.id)?,
            ages: {
                let mut by_age = BTreeMap::new();
                for a in ages {
                    if a.age == Age::Tribal {
                        return Err(invalid(
                            &ages_file,
                            "the first age is where every player starts; nothing advances into it",
                        ));
                    }
                    if by_age.insert(a.age, a).is_some() {
                        return Err(invalid(&ages_file, "an age is given twice"));
                    }
                }
                by_age
            },
            rules,
            palette,
            maps,
            difficulty,
            ai,
            tutorial,
        };
        data.check_units(&units_file)?;
        data.check_resources(&resources_file)?;
        data.check_rules(&rules_file)?;
        data.check_buildings(&buildings_file)?;
        data.check_techs(&techs_file)?;
        data.check_ages(&ages_file)?;
        data.check_nations(&nation_files)?;
        data.check_maps(&maps_file)?;
        data.check_ai(&ai_file, &plan_file, &units_rules_file)?;
        if let Some(problem) = data.tutorial.as_ref().and_then(|t| t.problem(&data)) {
            return Err(invalid(&tutorial_file, problem));
        }
        Ok(data)
    }

    /// The data with the owner's tunings of the match rules off — sight's and speed's scales,
    /// razing by age: the design document's numbers alone, for the tests that check them.
    #[cfg(test)]
    pub fn as_documented(mut self) -> Self {
        self.rules.sight.scale = 1.0;
        self.rules.speed_scale = 1.0;
        self.rules.razing = None;
        self
    }

    pub fn unit(&self, id: &str) -> Option<&UnitDef> {
        self.units.get(id)
    }

    fn check_units(&self, file: &Path) -> Result<(), DataError> {
        for u in self.units.values() {
            if u.hp <= 0.0 || u.speed <= 0.0 || u.sight <= 0.0 || u.radius <= 0.0 {
                return Err(invalid(
                    file,
                    format!(
                        "\"{}\": hp, speed, sight and radius must be above zero",
                        u.id
                    ),
                ));
            }
            if let Some(t) = u.requires.as_ref().filter(|t| !self.techs.contains_key(*t)) {
                return Err(invalid(
                    file,
                    format!("\"{}\" requires \"{t}\", which is not in techs.ron", u.id),
                ));
            }
            if u.fuel.is_some() && u.haul.is_none() {
                return Err(invalid(
                    file,
                    format!("\"{}\" burns fuel on its trips but hauls nothing", u.id),
                ));
            }
            if u.heal
                .as_ref()
                .is_some_and(|h| h.rate <= 0.0 || h.range <= 0.0 || h.range > MAX_AURA_RADIUS)
            {
                return Err(invalid(file, format!("\"{}\": a healer heals above zero, within above zero and at most {MAX_AURA_RADIUS} m", u.id)));
            }
            if u.aura.is_some_and(|a| {
                a.radius <= 0.0 || a.radius > MAX_AURA_RADIUS || a.armor < 0.0 || a.attack < 0.0
            }) {
                return Err(invalid(
                    file,
                    format!(
                        "\"{}\": an aura reaches above zero and at most {MAX_AURA_RADIUS} m",
                        u.id
                    ),
                ));
            }
            if let Some(attack) = &u.attack {
                if attack.kind == AttackKind::Pierce && attack.range <= 0.0 {
                    return Err(invalid(
                        file,
                        format!("\"{}\": a pierce attack needs a range", u.id),
                    ));
                }
                if attack.kind == AttackKind::Pierce
                    && !attack.projectile_speed.is_some_and(|s| s > 0.0)
                {
                    return Err(invalid(
                        file,
                        format!(
                            "\"{}\": a pierce attack needs a projectile_speed above zero",
                            u.id
                        ),
                    ));
                }
                if attack.interval <= 0.0 || attack.damage < 0.0 {
                    return Err(invalid(
                        file,
                        format!(
                            "\"{}\": an attack needs an interval above zero and no negative damage",
                            u.id
                        ),
                    ));
                }
                if attack
                    .cone
                    .is_some_and(|c| attack.kind != AttackKind::Melee || c <= 0.0 || c > 360.0)
                {
                    return Err(invalid(
                        file,
                        format!(
                            "\"{}\": a cone is a melee attack's, above 0 and at most 360 degrees",
                            u.id
                        ),
                    ));
                }
                if attack
                    .armour_ignored
                    .is_some_and(|s| !(0.0..=1.0).contains(&s))
                {
                    return Err(invalid(
                        file,
                        format!("\"{}\": armour_ignored is a share, 0 to 1", u.id),
                    ));
                }
            }
            if u.limit == Some(0) || u.heal_on_kill.is_some_and(|h| h <= 0.0) {
                return Err(invalid(
                    file,
                    format!(
                        "\"{}\": a limit is at least one and a heal on a kill above zero",
                        u.id
                    ),
                ));
            }
            if u.bonus_taken
                .iter()
                .any(|b| !(0.0..=1.0).contains(&b.share))
            {
                return Err(invalid(
                    file,
                    format!("\"{}\": a bonus_taken share is 0 to 1", u.id),
                ));
            }
            if u.trade_gold.is_some_and(|g| g <= 0.0)
                || (u.trade_gold.is_some() && u.trades_at.is_none())
            {
                return Err(invalid(
                    file,
                    format!(
                        "\"{}\": trade_gold is above zero, and only a trader's",
                        u.id
                    ),
                ));
            }
            if u.rails && (u.water.is_some() || u.haul.is_none()) {
                return Err(invalid(
                    file,
                    format!("\"{}\" runs on rails: a carrier, and no ship", u.id),
                ));
            }
            if let Some(h) = &u.hold {
                if u.water.is_none() || h.capacity == 0 || h.landing <= 0.0 {
                    return Err(invalid(file, format!("\"{}\": a hold is a ship's, with a capacity and a landing time above zero", u.id)));
                }
            }
        }
        Ok(())
    }

    fn check_resources(&self, file: &Path) -> Result<(), DataError> {
        for r in self.resources.values() {
            if r.amount == 0 || r.rate <= 0.0 || r.radius <= 0.0 {
                return Err(invalid(
                    file,
                    format!("\"{}\": amount, rate and radius must be above zero", r.id),
                ));
            }
            if let Some(a) = &r.animal {
                let (least, most) = a.graze;
                if a.hp <= 0.0 || a.walk <= 0.0 || a.run <= 0.0 || a.flee <= 0.0 {
                    return Err(invalid(
                        file,
                        format!(
                            "\"{}\": an animal's hp, walk, run and flee must be above zero",
                            r.id
                        ),
                    ));
                }
                if a.wander < 0.0 || least < 0.0 || most < least {
                    return Err(invalid(
                        file,
                        format!(
                            "\"{}\": an animal wanders 0 m or more, and grazes (least, most) seconds, the least first",
                            r.id
                        ),
                    ));
                }
                if r.blocks || r.field || r.water.is_some() {
                    return Err(invalid(
                        file,
                        format!(
                            "\"{}\": an animal walks on the land: it neither blocks, grows on a farm nor lies on the water",
                            r.id
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_rules(&self, file: &Path) -> Result<(), DataError> {
        if self.rules.sight.scale.is_nan() || self.rules.sight.scale <= 0.0 {
            return Err(invalid(file, "sight's scale is above zero"));
        }
        if self.rules.speed_scale.is_nan() || self.rules.speed_scale <= 0.0 {
            return Err(invalid(file, "speed_scale is above zero"));
        }
        if self
            .rules
            .razing
            .as_ref()
            .is_some_and(|r| r.by_age.values().any(|s| s.is_nan() || *s < 0.0))
        {
            return Err(invalid(file, "razing's shares are not below zero"));
        }
        if let Some(c) = &self.rules.cover {
            if !self.resources.contains_key(&c.node) {
                return Err(invalid(
                    file,
                    format!(
                        "cover's forests are of \"{}\", which is not in resources.ron",
                        c.node
                    ),
                ));
            }
            if c.link <= 0.0 || c.inside <= 0.0 || c.reveal < 0.0 || c.per_unit == 0 {
                return Err(invalid(
                    file,
                    "cover's distances are above zero and a forest hides one for some trees",
                ));
            }
        }
        let r = &self.rules;
        if let Some(b) = r
            .start_buildings
            .iter()
            .find(|b| !self.buildings.contains_key(*b))
        {
            return Err(invalid(
                file,
                format!("starts with building \"{b}\", which is not in buildings.ron"),
            ));
        }
        if let Some(u) = r.start_units.iter().find(|u| !self.units.contains_key(*u)) {
            return Err(invalid(
                file,
                format!("starts with unit \"{u}\", which is not in units.ron"),
            ));
        }
        if let Some(n) = r
            .start_nodes
            .iter()
            .find(|n| self.resources.get(&n.kind).is_some_and(|d| d.field))
        {
            return Err(invalid(
                file,
                format!(
                    "starts with \"{}\" on the map, but it is a field that only grows on a farm",
                    n.kind
                ),
            ));
        }
        if let Some(n) = r
            .start_nodes
            .iter()
            .find(|n| !self.resources.contains_key(&n.kind))
        {
            return Err(invalid(
                file,
                format!("lays out \"{}\", which is not in resources.ron", n.kind),
            ));
        }
        if let Some(n) = r.start_nodes.iter().find(|n| {
            self.resources
                .get(&n.kind)
                .is_some_and(|d| d.water.is_some())
        }) {
            return Err(invalid(
                file,
                format!(
                    "lays out \"{}\" round a base, but it lies on the water (a sea node)",
                    n.kind
                ),
            ));
        }
        if let Some(n) = r.sea_nodes.iter().find(|n| {
            !self
                .resources
                .get(&n.kind)
                .is_some_and(|d| d.water.is_some())
        }) {
            return Err(invalid(file, format!("lays \"{}\" on the sea, which is not a node in resources.ron that lies on the water", n.kind)));
        }
        let ages = [
            Age::Tribal,
            Age::Kingdom,
            Age::Empire,
            Age::Sovereignty,
            Age::Industrial,
        ];
        if let Some(age) = ages
            .iter()
            .find(|a| !r.sovereignty.age.get(a).is_some_and(|m| *m > 0.0))
        {
            return Err(invalid(
                file,
                format!("sovereignty gives the {age:?} age no multiplier above 0"),
            ));
        }
        let capture = &r.regions.capture;
        let tagged = |t: &str| self.units.values().any(|u| u.tags.iter().any(|x| x == t));
        if let Some(t) = capture
            .by
            .iter()
            .chain(&capture.never)
            .chain(&capture.sea_by)
            .chain(&r.supply.exempt)
            .chain(capture.counts.iter().map(|(t, _)| t))
            .find(|t| !tagged(t))
        {
            return Err(invalid(
                file,
                format!("a flag point names the tag \"{t}\", which no unit in units.ron has"),
            ));
        }
        if !(capture.time > 0.0 && capture.refill > 0.0 && capture.most >= 1.0) {
            return Err(invalid(
                file,
                "a flag point's time and refill must be above 0, and its most at least 1"
                    .to_string(),
            ));
        }
        if let Some(k) = r
            .victory
            .keeps
            .iter()
            .find(|k| !self.buildings.contains_key(*k))
        {
            return Err(invalid(
                file,
                format!("victory keeps a player in by \"{k}\", which is not in buildings.ron"),
            ));
        }
        if let Some(t) = r.victory.not_soldiers.iter().find(|t| !tagged(t)) {
            return Err(invalid(
                file,
                format!("victory leaves out the tag \"{t}\", which no unit in units.ron has"),
            ));
        }
        if let Some(s) = r
            .start_ships
            .iter()
            .find(|s| !self.units.get(*s).is_some_and(|u| u.water.is_some()))
        {
            return Err(invalid(
                file,
                format!("starts with \"{s}\" afloat, which is not a ship in units.ron"),
            ));
        }
        if !(r.build_speedup > 0.0 && r.build_speedup <= 1.0) {
            return Err(invalid(
                file,
                format!(
                    "build_speedup {} must be above 0 and at most 1",
                    r.build_speedup
                ),
            ));
        }
        if let Some((u, _)) = r
            .waves
            .iter()
            .flat_map(|w| w.units.iter())
            .find(|(u, _)| !self.units.contains_key(u))
        {
            return Err(invalid(
                file,
                format!("a wave sends \"{u}\", which is not in units.ron"),
            ));
        }
        if r.queue_limit == 0 {
            return Err(invalid(file, "queue_limit must be at least 1".to_string()));
        }
        if !(r.foundation_hp > 0.0 && r.foundation_hp <= 1.0) {
            return Err(invalid(
                file,
                format!(
                    "foundation_hp {} must be above 0 and at most 1",
                    r.foundation_hp
                ),
            ));
        }
        let s = &r.settings;
        if !s.targets.contains(&r.sovereignty.target) || !s.pop_caps.contains(&r.pop_cap) {
            return Err(invalid(
                file,
                format!(
                    "settings must offer the default target {} and population cap {}",
                    r.sovereignty.target, r.pop_cap
                ),
            ));
        }
        if !s.pop_caps.contains(&s.mobile_pop_cap) {
            return Err(invalid(
                file,
                format!(
                    "settings: mobile_pop_cap {} must be one of pop_caps",
                    s.mobile_pop_cap
                ),
            ));
        }
        if s.targets.contains(&0) || s.pop_caps.contains(&0) || s.industrial.target == 0 {
            return Err(invalid(
                file,
                "settings: a target or a population cap of 0 (off is always offered)".to_string(),
            ));
        }
        if let Some(n) = r
            .start_nodes
            .iter()
            .find(|n| n.distance.0 <= 0.0 || n.distance.1 < n.distance.0)
        {
            return Err(invalid(
                file,
                format!(
                    "\"{}\": distance must be (nearest, farthest) with 0 < nearest <= farthest",
                    n.kind
                ),
            ));
        }
        Ok(())
    }

    fn check_buildings(&self, file: &Path) -> Result<(), DataError> {
        for b in self.buildings.values() {
            if b.hp <= 0.0 || b.build_time <= 0.0 {
                return Err(invalid(
                    file,
                    format!("\"{}\": hp and build_time must be above zero", b.id),
                ));
            }
            if let Some((x, z)) = b.footprint {
                let on_grid = |v: f32| v > 0.0 && v % crate::grid::CELL_SIZE == 0.0;
                if !on_grid(x) || !on_grid(z) {
                    return Err(invalid(
                        file,
                        format!(
                            "\"{}\": footprint {x} × {z} is not a multiple of the 2 m grid",
                            b.id
                        ),
                    ));
                }
            }
            if let Some(place) = b.menu {
                if place.slot >= MenuPlace::SLOTS {
                    return Err(invalid(
                        file,
                        format!(
                            "\"{}\": menu slot {} past the page's {}",
                            b.id,
                            place.slot,
                            MenuPlace::SLOTS
                        ),
                    ));
                }
                if b.footprint.is_none() {
                    return Err(invalid(
                        file,
                        format!(
                            "\"{}\" is in a build menu but has no footprint to place",
                            b.id
                        ),
                    ));
                }
                // A nation's own building may stand in the slot of the one it replaces, and two
                // nations' own buildings in one slot: no player is offered both.
                let own_of = |id: &str| {
                    self.nations
                        .values()
                        .find(|n| n.own_things().any(|t| t == id))
                        .map(|n| n.id.clone())
                };
                let stands_in = |o: &BuildingDef| {
                    let replaced = self.nations.values().any(|n| {
                        n.replaces.get(&b.id) == Some(&o.id) || n.replaces.get(&o.id) == Some(&b.id)
                    });
                    let two_nations =
                        matches!((own_of(&b.id), own_of(&o.id)), (Some(x), Some(y)) if x != y);
                    replaced || two_nations
                };
                if let Some(other) = self
                    .buildings
                    .values()
                    .find(|o| o.id != b.id && o.menu == Some(place) && !stands_in(o))
                {
                    return Err(invalid(
                        file,
                        format!("\"{}\" and \"{}\" share a menu slot", b.id, other.id),
                    ));
                }
            }
            if b.siege_taken.is_some_and(|s| !(s > 0.0 && s <= 1.0)) {
                return Err(invalid(
                    file,
                    format!("\"{}\": siege_taken must be above 0 and at most 1", b.id),
                ));
            }
            if b.limit == Some(0) {
                return Err(invalid(
                    file,
                    format!("\"{}\": a limit of 0 (leave it out for none)", b.id),
                ));
            }
            if b.produces.is_some_and(|r| r <= 0.0) || (b.produces.is_some() && b.accepts.len() < 3)
            {
                return Err(invalid(file, format!("\"{}\": it must make more than 0 a second, and its store take every resource", b.id)));
            }
            if b.heal.as_ref().is_some_and(|h| {
                h.rate <= 0.0 || h.range <= 0.0 || h.out_of_combat.is_some_and(|s| s < 0.0)
            }) {
                return Err(invalid(
                    file,
                    format!(
                        "\"{}\": a healing building heals above zero, within above zero",
                        b.id
                    ),
                ));
            }
            if b.ground_speed.is_some_and(|s| !(0.1..=10.0).contains(&s))
                || (b.ground_speed.is_some() && !(b.line && b.walkable))
            {
                return Err(invalid(
                    file,
                    format!(
                        "\"{}\": a road is laid as a line, walked over, at a speed of 0.1 to 10",
                        b.id
                    ),
                ));
            }
            if b.rail && (!b.line || !b.walkable || b.ground_speed.is_some() || b.indestructible) {
                return Err(invalid(file, format!("\"{}\" is rail: laid as a line, walked over, no road, and it can be destroyed", b.id)));
            }
            if b.line
                && b.footprint.is_some_and(|(x, z)| {
                    x != crate::grid::CELL_SIZE || z != crate::grid::CELL_SIZE
                })
            {
                return Err(invalid(
                    file,
                    format!(
                        "\"{}\" is laid as a line, so its footprint is one cell",
                        b.id
                    ),
                ));
            }
            if let Some(to) = &b.upgrades_to {
                match self.buildings.get(to) {
                    None => {
                        return Err(invalid(
                            file,
                            format!(
                                "\"{}\" upgrades to \"{to}\", which is not in buildings.ron",
                                b.id
                            ),
                        ))
                    }
                    Some(t) if t.footprint != b.footprint => {
                        return Err(invalid(
                            file,
                            format!("\"{}\" upgrades to \"{to}\", whose footprint differs", b.id),
                        ));
                    }
                    _ => {}
                }
            }
            if b.attack
                .as_ref()
                .is_some_and(|a| a.kind == AttackKind::Pierce && a.projectile_speed.is_none())
            {
                return Err(invalid(
                    file,
                    format!("\"{}\" shoots without a projectile_speed", b.id),
                ));
            }
            if let Some(field) = &b.field {
                if !self.resources.get(field).is_some_and(|r| r.field) {
                    return Err(invalid(
                        file,
                        format!(
                            "\"{}\" grows \"{field}\", which is not a field in resources.ron",
                            b.id
                        ),
                    ));
                }
            }
            if let Some(unit) = b.trains.iter().find(|u| !self.units.contains_key(*u)) {
                return Err(invalid(
                    file,
                    format!("\"{}\" trains \"{unit}\", which is not in units.ron", b.id),
                ));
            }
            if let Some(unit) = b.trains.iter().find(|u| {
                self.units
                    .get(*u)
                    .is_some_and(|d| !d.train_time.is_some_and(|s| s > 0.0))
            }) {
                return Err(invalid(
                    file,
                    format!(
                        "\"{}\" trains \"{unit}\", which has no train_time above zero in units.ron",
                        b.id
                    ),
                ));
            }
            // A bridge is one building across the water, as wide as its footprint.
            if b.span.is_some()
                && (b.line
                    || b.shore
                    || b.ground_speed.is_some()
                    || !b.footprint.is_some_and(|(x, z)| x == z)
                    || !b.walkable)
            {
                return Err(invalid(file, format!("\"{}\" spans water: it must be walkable, with a square footprint, and neither a line, a road nor on the shore", b.id)));
            }
            // A ship comes out on the water: only a building that stands on it trains one.
            if let Some(unit) = b
                .trains
                .iter()
                .find(|u| self.units.get(*u).is_some_and(|d| d.water.is_some()) && !b.shore)
            {
                return Err(invalid(
                    file,
                    format!(
                        "\"{}\" trains the ship \"{unit}\" but does not stand on the shore",
                        b.id
                    ),
                ));
            }
        }
        if let Some(u) = self.units.values().find(|u| {
            u.trades_at
                .as_ref()
                .is_some_and(|b| !self.buildings.contains_key(b))
        }) {
            return Err(invalid(
                file,
                format!(
                    "\"{}\" trades at \"{}\", which is not in buildings.ron",
                    u.id,
                    u.trades_at.as_deref().unwrap_or_default()
                ),
            ));
        }
        Ok(())
    }

    fn check_ages(&self, file: &Path) -> Result<(), DataError> {
        for a in self.ages.values() {
            for r in &a.requires {
                match r {
                    AgeRequirement::Buildings(kinds) => {
                        if let Some(k) = kinds.iter().find(|k| !self.buildings.contains_key(*k)) {
                            return Err(invalid(
                                file,
                                format!(
                                    "{} requires \"{k}\", which is not in buildings.ron",
                                    a.name
                                ),
                            ));
                        }
                    }
                    AgeRequirement::Tech(t) if !self.techs.contains_key(t) => {
                        return Err(invalid(
                            file,
                            format!("{} requires \"{t}\", which is not in techs.ron", a.name),
                        ));
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn check_techs(&self, file: &Path) -> Result<(), DataError> {
        for t in self.techs.values() {
            if !self.buildings.contains_key(&t.building) {
                return Err(invalid(
                    file,
                    format!(
                        "\"{}\" is researched at \"{}\", which is not in buildings.ron",
                        t.id, t.building
                    ),
                ));
            }
            self.check_effects(file, &t.id, &t.effects)?;
            if let Some(req) = t.requires.iter().find(|r| !self.techs.contains_key(*r)) {
                return Err(invalid(
                    file,
                    format!("\"{}\" requires \"{req}\", which is not in techs.ron", t.id),
                ));
            }
        }
        Ok(())
    }

    /// The effects of `who` (a technology or a nation) name what is in the data.
    fn check_effects(&self, file: &Path, who: &str, effects: &[Effect]) -> Result<(), DataError> {
        for e in effects {
            match e {
                Effect::Convert { from, to } => {
                    if let Some(u) = [from, to]
                        .into_iter()
                        .find(|u| !self.units.contains_key(*u))
                    {
                        return Err(invalid(
                            file,
                            format!("\"{who}\" converts \"{u}\", which is not in units.ron"),
                        ));
                    }
                }
                Effect::Unlock { id, .. } => {
                    if !self.is_offered_thing(id) {
                        return Err(invalid(file, format!("\"{who}\" unlocks \"{id}\", which is no unit, building or technology")));
                    }
                }
                Effect::Multiply {
                    stat:
                        Stat::Cost
                        | Stat::Hp
                        | Stat::Capacity
                        | Stat::AttackSpeed
                        | Stat::BuildingAttack
                        | Stat::BuildSpeed
                        | Stat::HealRate
                        | Stat::SiegeDamageTaken
                        | Stat::Tax
                        | Stat::RegionPoints
                        | Stat::CaptureSpeed
                        | Stat::LinkedSpeed
                        | Stat::Production
                        | Stat::Haul,
                    by,
                    ..
                } if *by <= 0.0 => {
                    return Err(invalid(file, format!("\"{who}\": a cost, hit point, capacity, attack, tax, points or speed factor must be above zero")));
                }
                Effect::Add {
                    stat:
                        stat @ (Stat::Cost
                        | Stat::Capacity
                        | Stat::AttackSpeed
                        | Stat::BuildingAttack
                        | Stat::BuildSpeed
                        | Stat::HealRate
                        | Stat::SiegeDamageTaken
                        | Stat::Tax
                        | Stat::RegionPoints
                        | Stat::CaptureSpeed
                        | Stat::LinkedSpeed
                        | Stat::Production
                        | Stat::Haul),
                    ..
                } => {
                    return Err(invalid(
                        file,
                        format!("\"{who}\": {stat:?} is a factor — Multiply it, not Add"),
                    ));
                }
                Effect::Multiply {
                    stat:
                        stat @ (Stat::Sight
                        | Stat::Shots
                        | Stat::PierceAttack
                        | Stat::MeleeRecoil
                        | Stat::Leads
                        | Stat::Homing
                        | Stat::Slip
                        | Stat::Wired),
                    ..
                } => {
                    return Err(invalid(
                        file,
                        format!("\"{who}\": {stat:?} is added to — Add it, not Multiply"),
                    ));
                }
                Effect::Multiply { .. } | Effect::Add { .. } => {}
            }
        }
        Ok(())
    }

    /// Whether `id` is a unit, a building or a technology.
    fn is_offered_thing(&self, id: &str) -> bool {
        self.units.contains_key(id)
            || self.buildings.contains_key(id)
            || self.techs.contains_key(id)
    }

    /// The computer opponent's rules make sense against the rest of the data, and so does each
    /// opening.
    fn check_ai(&self, file: &Path, plan_file: &Path, units_file: &Path) -> Result<(), DataError> {
        let Some(ai) = &self.ai else { return Ok(()) };
        if let Some(problem) = ai.strategy.problem() {
            return Err(invalid(file, problem));
        }
        if !self
            .units
            .values()
            .any(|u| u.tags.contains(&ai.strategy.villager))
        {
            return Err(invalid(
                file,
                format!(
                    "no unit is tagged \"{}\", the villager tag",
                    ai.strategy.villager
                ),
            ));
        }
        if !self
            .units
            .values()
            .any(|u| u.tags.contains(&ai.strategy.carrier))
        {
            return Err(invalid(
                file,
                format!(
                    "no unit is tagged \"{}\", the carrier tag",
                    ai.strategy.carrier
                ),
            ));
        }
        if let Some(kind) = ai
            .strategy
            .haulage
            .iter()
            .find(|k| !self.buildings.contains_key(*k))
        {
            return Err(invalid(file, format!("haulage: no building \"{kind}\"")));
        }
        if let Some(problem) = ai.plan.problem(self) {
            return Err(invalid(plan_file, problem));
        }
        if let Some(problem) = ai.units.problem() {
            return Err(invalid(units_file, problem));
        }
        for (nation, opening) in &ai.openings {
            if let Some(problem) = opening.problem(self) {
                return Err(invalid(&opening_file(plan_file, nation), problem));
            }
        }
        Ok(())
    }

    /// Every size's bases on the map and as many as its players; every template's numbers in order
    /// and its kinds in the data.
    fn check_maps(&self, file: &Path) -> Result<(), DataError> {
        let m = &self.maps;
        for (name, s) in &m.sizes {
            let cells = s.size / crate::grid::CELL_SIZE;
            if s.size <= 0.0 || cells.fract() != 0.0 {
                return Err(invalid(
                    file,
                    format!(
                        "size \"{name}\": its edge is a whole number of {} m cells",
                        crate::grid::CELL_SIZE
                    ),
                ));
            }
            for (how, bases) in [("turned", &s.turned), ("mirrored", &s.mirrored)] {
                if bases.iter().any(|(x, z)| x.abs() >= 1.0 || z.abs() >= 1.0) {
                    return Err(invalid(file, format!("size \"{name}\": a {how} base lies off the map (shares of the half extent, below 1)")));
                }
                let copies = s.players / (bases.len() as u32).max(1);
                if !bases.is_empty()
                    && (bases.len() as u32 * copies != s.players || !matches!(copies, 2 | 4))
                {
                    return Err(invalid(file, format!("size \"{name}\": {} {how} bases copied twice or four times do not make {} players", bases.len(), s.players)));
                }
            }
            if s.turned.is_empty() {
                return Err(invalid(
                    file,
                    format!("size \"{name}\": it needs its turned bases"),
                ));
            }
        }
        let range = |(a, b): (f32, f32)| a <= b && a >= 0.0;
        for (name, t) in &m.templates {
            if !range(t.hills.radius)
                || !range(t.hills.height)
                || !range(t.forests.radius)
                || t.forests.trees.0 > t.forests.trees.1
            {
                return Err(invalid(
                    file,
                    format!("template \"{name}\": a range is (least, most)"),
                ));
            }
            let shore = t.decor.as_ref().and_then(|d| d.shore.as_ref());
            if t.decor.as_ref().is_some_and(|d| {
                d.models.is_empty() || d.every <= 0.0 || !(0.0..=1.0).contains(&d.share)
            }) || shore.is_some_and(|s| {
                s.models.is_empty() || s.every <= 0.0 || !(0.0..=1.0).contains(&s.share)
            }) {
                return Err(invalid(file, format!("template \"{name}\": its decor (and its shore's) names models, tries them above zero metres apart, and gives a share")));
            }
            if t.beyond.as_ref().is_some_and(|b| {
                b.models.is_empty()
                    || b.every <= 0.0
                    || !(0.0..=1.0).contains(&b.share)
                    || !(0.0 <= b.hills.0 && b.hills.0 <= b.hills.1)
            }) {
                return Err(invalid(file, format!("template \"{name}\": what lies beyond it names models, tries them above zero metres apart, gives a share, and its hills (least, most) from zero")));
            }
            if t.sea.is_some_and(|s| {
                !(0.0..1.0).contains(&s.shore)
                    || s.shore_with_two.is_some_and(|w| !(0.0..1.0).contains(&w))
                    || s.shallows <= 0.0
                    || s.bay <= 0.0
            }) {
                return Err(invalid(file, format!("template \"{name}\": its shore is a share of the half extent, its shallows and bays above zero")));
            }
            if let Some(i) = &t.islands {
                if t.mirrored || t.sea.is_some() || t.river.is_some() {
                    return Err(invalid(file, format!("template \"{name}\": islands are on a turned map without a sea or a river")));
                }
                if [i.home, i.islet, i.strait, i.shallows, i.bay]
                    .iter()
                    .any(|v| *v <= 0.0)
                    || i.wander < 0.0
                    || i.wander >= i.islet.min(i.strait * 0.5)
                {
                    return Err(invalid(file, format!("template \"{name}\": its islands' measures are above zero, their shores wandering less than an islet's radius and half a strait")));
                }
            }
            if let Some(r) = &t.river {
                let share = |s: &f32| (0.0..1.0).contains(s);
                if t.mirrored || t.sea.is_some() {
                    return Err(invalid(
                        file,
                        format!("template \"{name}\": a river is on a turned map without a sea"),
                    ));
                }
                if !(0.0 < r.narrow && r.narrow <= r.width)
                    || r.taper < 0.0
                    || !range(r.wander)
                    || !range(r.bend)
                    || r.bend.0 <= 0.0
                    || r.ford <= 0.0
                    || r.narrow_length <= 0.0
                    || !r.fords.iter().chain(&r.narrows).all(share)
                {
                    return Err(invalid(file, format!("template \"{name}\": its river's widths, lengths and ranges are above zero, its narrows no wider than it, its places shares of the half extent")));
                }
                let longest = self
                    .buildings
                    .values()
                    .filter_map(|b| b.span)
                    .fold(0.0, f32::max);
                if !r.narrows.is_empty() && r.narrow >= longest {
                    return Err(invalid(file, format!("template \"{name}\": its river's narrows ({} m) are no narrower than a bridge spans ({longest} m)", r.narrow)));
                }
            }
        }
        if !m.templates.is_empty() {
            for kind in [&m.neutral.game, &m.neutral.tree, &m.neutral.rich_mine.kind] {
                if !self.resources.contains_key(kind) {
                    return Err(invalid(file, format!("\"{kind}\" is not in resources.ron")));
                }
            }
        }
        Ok(())
    }

    /// Each nation's starting units, effects and own things are in the data, and no two nations
    /// claim the same thing as their own.
    fn check_nations(&self, files: &BTreeMap<String, PathBuf>) -> Result<(), DataError> {
        let mut owner: BTreeMap<&str, &str> = BTreeMap::new();
        for n in self.nations.values() {
            let file = &files[&n.id];
            if let Some(u) = n
                .starting_units
                .iter()
                .find(|u| !self.units.contains_key(*u))
            {
                return Err(invalid(
                    file,
                    format!("starts with \"{u}\", which is not in units.ron"),
                ));
            }
            self.check_effects(file, &n.id, &n.bonuses)?;
            for b in &n.age_bonuses {
                self.check_effects(file, &n.id, &b.effects)?;
            }
            for own in n.own_things() {
                if !self.is_offered_thing(own) {
                    return Err(invalid(
                        file,
                        format!("its own \"{own}\" is no unit, building or technology in the data"),
                    ));
                }
                if let Some(other) = owner.insert(own, &n.id) {
                    return Err(invalid(
                        file,
                        format!("\"{own}\" is already the nation \"{other}\"'s own"),
                    ));
                }
            }
            if let Some(packs) = &n.packs {
                if let Some(b) = packs
                    .buildings
                    .iter()
                    .find(|b| !self.buildings.contains_key(*b))
                {
                    return Err(invalid(
                        file,
                        format!("packs \"{b}\", which is not in buildings.ron"),
                    ));
                }
                if !self.units.contains_key(&packs.unit) {
                    return Err(invalid(
                        file,
                        format!("packs into \"{}\", which is not in units.ron", packs.unit),
                    ));
                }
                if packs.pack_time <= 0.0 || packs.setup_time <= 0.0 {
                    return Err(invalid(
                        file,
                        "packing and setting up take above zero seconds",
                    ));
                }
            }
            for (common, own) in &n.replaces {
                if !self.buildings.contains_key(common) {
                    return Err(invalid(
                        file,
                        format!("replaces \"{common}\", which is not in buildings.ron"),
                    ));
                }
                if n.unique_building.as_deref() != Some(own.as_str()) {
                    return Err(invalid(file, format!("replaces \"{common}\" with \"{own}\", which is not its unique_building")));
                }
            }
        }
        Ok(())
    }
}

impl NationDef {
    /// What is this nation's alone: its unique unit, super unit, unique building and technologies.
    pub fn own_things(&self) -> impl Iterator<Item = &str> {
        [&self.unique_unit, &self.super_unit, &self.unique_building]
            .into_iter()
            .filter_map(|t| t.as_deref())
            .chain(self.techs.iter().map(String::as_str))
    }
}

/// Every file [`GameData::load`] reads from `dir`, as it stands now: what to watch for changes.
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = [
        "units.ron",
        "buildings.ron",
        "resources.ron",
        "techs.ron",
        "ages.ron",
        "match.ron",
        "palette.ron",
        "maps.ron",
        "difficulty.ron",
    ]
    .iter()
    .map(|f| dir.join(f))
    .filter(|p| p.exists())
    .collect();
    files.extend(ron_files_in(&dir.join("nations")).unwrap_or_default());
    files.extend(
        ["strategy.ron", "plan.ron", "units.ron"]
            .iter()
            .map(|f| dir.join("ai").join(f))
            .filter(|p| present(p)),
    );
    files.extend(ron_files_in(&dir.join("ai").join("openings")).unwrap_or_default());
    files
}

/// The openings under `dir/ai/openings/`, by nation; each file named for its nation.
fn read_openings(dir: &Path) -> Result<BTreeMap<String, Opening>, DataError> {
    let mut openings = BTreeMap::new();
    for file in ron_files_in(&dir.join("ai").join("openings"))? {
        let opening: Opening = read_ron(&file)?;
        check_id(&file, &opening.nation)?;
        if file.file_stem().and_then(|s| s.to_str()) != Some(opening.nation.as_str()) {
            return Err(invalid(
                &file,
                format!(
                    "the opening of \"{}\" is in a file named for another nation",
                    opening.nation
                ),
            ));
        }
        openings.insert(opening.nation.clone(), opening);
    }
    Ok(openings)
}

/// Where the opening of `nation` is read from, beside `plan_file`.
fn opening_file(plan_file: &Path, nation: &str) -> PathBuf {
    plan_file
        .with_file_name("openings")
        .join(format!("{nation}.ron"))
}

/// The game's `data/` directory: `SOVEREIGNTY_DATA` when set, else the one under [`root`].
pub fn default_dir() -> PathBuf {
    std::env::var_os("SOVEREIGNTY_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("data"))
}

/// Where the game's files are — `data/` and `assets/`: beside the executable when they were
/// shipped there (`tools/package.sh`), else the repository it was built from. On a phone or in the
/// browser they are the asset packs mounted at the start (written by the `pack` binary), at paths from
/// the root.
pub fn root() -> PathBuf {
    if cfg!(any(target_os = "android", target_arch = "wasm32")) {
        return PathBuf::new();
    }
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    match beside {
        Some(dir) if dir.join("data").is_dir() => dir,
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")),
    }
}

/// Whether the game's file `file` is there: on disk, or in the mounted asset pack.
fn present(file: &Path) -> bool {
    gizmo::core::vfs::exists(file)
}

/// Parses RON text. `file` is only used to name the source in an error.
pub fn parse_ron<T: DeserializeOwned>(file: &Path, text: &str) -> Result<T, DataError> {
    ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
        .from_str(text)
        .map_err(|e| DataError::Parse {
            file: file.to_path_buf(),
            line: e.span.start.line,
            column: e.span.start.col,
            message: e.code.to_string(),
        })
}

fn read_ron<T: DeserializeOwned>(file: &Path) -> Result<T, DataError> {
    let text = gizmo::core::vfs::read_to_string(file).map_err(|source| DataError::Read {
        file: file.to_path_buf(),
        source,
    })?;
    parse_ron(file, &text)
}

/// The `.ron` files directly in `dir` (on disk or in the mounted pack), sorted; none when `dir`
/// does not exist.
fn ron_files_in(dir: &Path) -> Result<Vec<PathBuf>, DataError> {
    let mut files: Vec<PathBuf> = gizmo::core::vfs::list(dir)
        .into_iter()
        .filter(|n| n.ends_with(".ron"))
        .map(|n| dir.join(n))
        .collect();
    files.sort();
    Ok(files)
}

fn by_id<T>(
    file: &Path,
    items: Vec<T>,
    id: impl Fn(&T) -> &String,
) -> Result<BTreeMap<String, T>, DataError> {
    let mut map = BTreeMap::new();
    for item in items {
        let key = id(&item).clone();
        check_id(file, &key)?;
        if map.insert(key.clone(), item).is_some() {
            return Err(invalid(file, format!("id \"{key}\" appears twice")));
        }
    }
    Ok(map)
}

fn check_id(file: &Path, id: &str) -> Result<(), DataError> {
    let valid = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if valid {
        Ok(())
    } else {
        Err(invalid(
            file,
            format!("id \"{id}\" must be lowercase ASCII letters, digits and '_'"),
        ))
    }
}

fn invalid(file: &Path, message: impl Into<String>) -> DataError {
    DataError::Invalid {
        file: file.to_path_buf(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_repository_data_loads() {
        let data = GameData::load(&default_dir()).unwrap_or_else(|e| panic!("{e}"));
        for id in ["villager", "militia", "archer", "light_cavalry"] {
            assert!(data.units.contains_key(id), "{id}");
        }
        for id in ["town_center", "house", "barracks", "lumber_camp"] {
            assert!(data.buildings.contains_key(id), "{id}");
        }
        // The design document's four nations (section 6), each with its starting bonus.
        assert_eq!(
            data.nations.keys().map(String::as_str).collect::<Vec<_>>(),
            ["byzantine", "england", "mongol", "ottoman"]
        );
        assert_eq!(data.nations["ottoman"].starting_bonus.gold, 50);
        assert_eq!(data.nations["england"].starting_bonus.food, 100);
        let militia = &data.units["militia"];
        assert_eq!(
            militia.cost,
            Cost {
                food: 35,
                wood: 25,
                gold: 0
            }
        );
        assert_eq!(militia.attack.as_ref().unwrap().bonuses[0].amount, 12.0);
    }

    /// A nation is checked against the rest of the data: what it unlocks and calls its own exists,
    /// no two nations claim one thing, it replaces a building only with its own, and a factor stat
    /// is multiplied.
    #[test]
    fn a_nation_names_only_what_is_in_the_data() {
        let data = GameData::load(&default_dir()).unwrap_or_else(|e| panic!("{e}"));
        let nation = |id: &str| NationDef {
            id: id.into(),
            name: id.into(),
            description: None,
            starting_bonus: Cost::default(),
            starting_units: Vec::new(),
            bonuses: Vec::new(),
            age_bonuses: Vec::new(),
            unique_unit: None,
            super_unit: None,
            unique_building: None,
            techs: Vec::new(),
            replaces: BTreeMap::new(),
            packs: None,
        };
        let check = |nations: Vec<NationDef>| {
            let mut d = data.clone();
            let files: BTreeMap<String, PathBuf> = nations
                .iter()
                .map(|n| (n.id.clone(), PathBuf::from(format!("{}.ron", n.id))))
                .collect();
            d.nations = nations.into_iter().map(|n| (n.id.clone(), n)).collect();
            d.check_nations(&files).map_err(|e| e.to_string())
        };
        assert_eq!(check(vec![nation("a")]), Ok(()));
        let mut a = nation("a");
        a.bonuses.push(Effect::Unlock {
            id: "catapult".into(),
            age: Age::Tribal,
        });
        assert!(check(vec![a]).unwrap_err().contains("catapult"));
        let mut a = nation("a");
        a.starting_units.push("dragon".into());
        assert!(check(vec![a]).unwrap_err().contains("dragon"));
        let (mut a, mut b) = (nation("a"), nation("b"));
        a.unique_building = Some("market".into());
        b.unique_building = Some("market".into());
        assert!(check(vec![a, b]).unwrap_err().contains("already"));
        let mut a = nation("a");
        a.replaces.insert("mill".into(), "market".into());
        assert!(check(vec![a])
            .unwrap_err()
            .contains("not its unique_building"));
        let mut a = nation("a");
        a.age_bonuses.push(AgeBonus {
            age: Age::Kingdom,
            effects: vec![Effect::Add {
                tag: "farm".into(),
                stat: Stat::Cost,
                amount: -10.0,
            }],
        });
        assert!(check(vec![a]).unwrap_err().contains("Multiply"));
    }

    #[test]
    fn a_syntax_error_names_file_line_and_column() {
        let err = parse_ron::<Vec<UnitDef>>(Path::new("units.ron"), "[\n  (id: \"x\",, )\n]")
            .unwrap_err();
        let DataError::Parse { line, .. } = &err else {
            panic!("{err}")
        };
        assert_eq!(*line, 2);
        assert!(err.to_string().starts_with("units.ron:2:"), "{err}");
    }

    #[test]
    fn an_unknown_field_is_an_error_not_a_silent_default() {
        let text = r#"(food: 10, stone: 5)"#;
        let err = parse_ron::<Cost>(Path::new("x.ron"), text).unwrap_err();
        assert!(err.to_string().contains("stone"), "{err}");
    }

    #[test]
    fn a_building_training_a_missing_unit_is_rejected() {
        let dir =
            std::env::temp_dir().join(format!("sovereignty-data-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for f in ["palette.ron", "resources.ron"] {
            std::fs::copy(default_dir().join(f), dir.join(f)).unwrap();
        }
        // Rules that name nothing, so the empty units.ron below is the only thing wrong.
        std::fs::write(dir.join("match.ron"), "(starting_stock: (), pop_cap: 1, start_buildings: [], start_units: [], start_nodes: [], build_speedup: 0.75, foundation_hp: 0.1, queue_limit: 5, market: (lot: 100, price: 100, slip: 0.03, recovery: 60, gold_per_metre: 0.4), main_radius: 30, rail_gap: 4, settings: (targets: [6000], pop_caps: [1], mobile_pop_cap: 1, industrial: (on: false, target: 6000)), high_ground: (above: 2.0, attack: 1.25, sight: 2.0), sight: (updates: 5), victory: (keeps: [], not_soldiers: [], wonder_hold: 300), supply: (after: 90, attack: 0.9, exempt: []), sovereignty: (target: 6000, warn_at: 0.75, reveal: 60, resistance_regions: 1, resistance_train: 1.2, age: {Tribal: 1.0, Kingdom: 1.0, Empire: 1.0, Sovereignty: 1.0, Industrial: 1.0}, wonder: 3), regions: (flag_radius: 8.0, value: (start: 0.5, normal: 1.0, rich: 1.5, sea: 1.0, linked: 0.25), capture: (time: 30, refill: 10, most: 3, by: [], never: [], counts: [], sea_by: []), tax: 0.5, linked_tax: 1.25, sea_fishing: 1.25))").unwrap();
        std::fs::write(dir.join("units.ron"), "[]").unwrap();
        std::fs::write(
            dir.join("buildings.ron"),
            r#"[(id: "barracks", name: "Barracks", age: Tribal, cost: (), hp: 1, build_time: 1, trains: ["militia"])]"#,
        )
        .unwrap();
        let err = GameData::load(&dir).unwrap_err();
        std::fs::remove_dir_all(&dir).ok();
        assert!(err.to_string().contains("trains \"militia\""), "{err}");
    }

    #[test]
    fn a_ship_is_trained_only_on_the_shore() {
        let dir =
            std::env::temp_dir().join(format!("sovereignty-data-test-ship-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for f in ["palette.ron", "resources.ron"] {
            std::fs::copy(default_dir().join(f), dir.join(f)).unwrap();
        }
        std::fs::write(dir.join("match.ron"), "(starting_stock: (), pop_cap: 1, start_buildings: [], start_units: [], start_nodes: [], build_speedup: 0.75, foundation_hp: 0.1, queue_limit: 5, market: (lot: 100, price: 100, slip: 0.03, recovery: 60, gold_per_metre: 0.4), main_radius: 30, rail_gap: 4, settings: (targets: [6000], pop_caps: [1], mobile_pop_cap: 1, industrial: (on: false, target: 6000)), high_ground: (above: 2.0, attack: 1.25, sight: 2.0), sight: (updates: 5), victory: (keeps: [], not_soldiers: [], wonder_hold: 300), supply: (after: 90, attack: 0.9, exempt: []), sovereignty: (target: 6000, warn_at: 0.75, reveal: 60, resistance_regions: 1, resistance_train: 1.2, age: {Tribal: 1.0, Kingdom: 1.0, Empire: 1.0, Sovereignty: 1.0, Industrial: 1.0}, wonder: 3), regions: (flag_radius: 8.0, value: (start: 0.5, normal: 1.0, rich: 1.5, sea: 1.0, linked: 0.25), capture: (time: 30, refill: 10, most: 3, by: [], never: [], counts: [], sea_by: []), tax: 0.5, linked_tax: 1.25, sea_fishing: 1.25))").unwrap();
        std::fs::write(dir.join("units.ron"), r#"[(id: "boat", name: "Boat", age: Tribal, cost: (), hp: 1, speed: 1, radius: 1, sight: 1, water: Shallow, train_time: 1)]"#).unwrap();
        let building = |shore: bool| {
            format!(
                r#"[(id: "yard", name: "Yard", age: Tribal, cost: (), hp: 1, build_time: 1, footprint: (4, 4), shore: {shore}, trains: ["boat"])]"#
            )
        };
        std::fs::write(dir.join("buildings.ron"), building(false)).unwrap();
        let err = GameData::load(&dir).unwrap_err();
        std::fs::write(dir.join("buildings.ron"), building(true)).unwrap();
        let ok = GameData::load(&dir);
        std::fs::remove_dir_all(&dir).ok();
        assert!(
            err.to_string().contains("does not stand on the shore"),
            "{err}"
        );
        assert!(ok.is_ok(), "{:?}", ok.err());
    }
}
