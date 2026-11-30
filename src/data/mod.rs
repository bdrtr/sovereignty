//! Game data: units, buildings, technologies and nations, read from the RON files under `data/`.
//!
//! Every balance value lives there, never in code (design document, section 13): a designer changes
//! a number without touching Rust. This module reads the files, parses them against [`schema`],
//! and checks them against each other — a duplicate id, a building that trains a unit that does
//! not exist. A bad file fails with its path, line and column.

mod error;
pub mod palette;
pub mod schema;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;

pub use error::DataError;
pub use palette::{Colour, Palette};
pub use schema::*;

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
}

impl GameData {
    /// Reads `units.ron`, `buildings.ron`, `resources.ron`, `match.ron` and `palette.ron`
    /// (required), `techs.ron` and `nations/*.ron` (when present) from `dir`.
    pub fn load(dir: &Path) -> Result<Self, DataError> {
        let units_file = dir.join("units.ron");
        let buildings_file = dir.join("buildings.ron");
        let techs_file = dir.join("techs.ron");
        let palette_file = dir.join("palette.ron");
        let resources_file = dir.join("resources.ron");
        let rules_file = dir.join("match.ron");
        let ages_file = dir.join("ages.ron");

        let units: Vec<UnitDef> = read_ron(&units_file)?;
        let buildings: Vec<BuildingDef> = read_ron(&buildings_file)?;
        let techs: Vec<TechDef> = if techs_file.exists() { read_ron(&techs_file)? } else { Vec::new() };
        let resources: Vec<ResourceDef> = read_ron(&resources_file)?;
        let rules: MatchRules = read_ron(&rules_file)?;
        let ages: Vec<AgeDef> = if ages_file.exists() { read_ron(&ages_file)? } else { Vec::new() };
        let palette: Palette = read_ron(&palette_file)?;
        if let Some(problem) = palette.problem() {
            return Err(invalid(&palette_file, problem));
        }

        let mut nations = BTreeMap::new();
        for file in ron_files_in(&dir.join("nations"))? {
            let nation: NationDef = read_ron(&file)?;
            check_id(&file, &nation.id)?;
            if nations.insert(nation.id.clone(), nation).is_some() {
                return Err(invalid(&file, "this nation id is already used by another file"));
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
                        return Err(invalid(&ages_file, "the first age is where every player starts; nothing advances into it"));
                    }
                    if by_age.insert(a.age, a).is_some() {
                        return Err(invalid(&ages_file, "an age is given twice"));
                    }
                }
                by_age
            },
            rules,
            palette,
        };
        data.check_units(&units_file)?;
        data.check_resources(&resources_file)?;
        data.check_rules(&rules_file)?;
        data.check_buildings(&buildings_file)?;
        data.check_techs(&techs_file)?;
        data.check_ages(&ages_file)?;
        Ok(data)
    }

    pub fn unit(&self, id: &str) -> Option<&UnitDef> {
        self.units.get(id)
    }

    fn check_units(&self, file: &Path) -> Result<(), DataError> {
        for u in self.units.values() {
            if u.hp <= 0.0 || u.speed <= 0.0 || u.sight <= 0.0 || u.radius <= 0.0 {
                return Err(invalid(file, format!("\"{}\": hp, speed, sight and radius must be above zero", u.id)));
            }
            if u.aura.is_some_and(|a| a.radius <= 0.0 || a.radius > MAX_AURA_RADIUS) {
                return Err(invalid(file, format!("\"{}\": an aura reaches above zero and at most {MAX_AURA_RADIUS} m", u.id)));
            }
            if let Some(attack) = &u.attack {
                if attack.kind == AttackKind::Pierce && attack.range <= 0.0 {
                    return Err(invalid(file, format!("\"{}\": a pierce attack needs a range", u.id)));
                }
                if attack.kind == AttackKind::Pierce && !attack.projectile_speed.is_some_and(|s| s > 0.0) {
                    return Err(invalid(file, format!("\"{}\": a pierce attack needs a projectile_speed above zero", u.id)));
                }
                if attack.interval <= 0.0 || attack.damage < 0.0 {
                    return Err(invalid(file, format!("\"{}\": an attack needs an interval above zero and no negative damage", u.id)));
                }
            }
        }
        Ok(())
    }

    fn check_resources(&self, file: &Path) -> Result<(), DataError> {
        for r in self.resources.values() {
            if r.amount == 0 || r.rate <= 0.0 || r.radius <= 0.0 {
                return Err(invalid(file, format!("\"{}\": amount, rate and radius must be above zero", r.id)));
            }
        }
        Ok(())
    }

    fn check_rules(&self, file: &Path) -> Result<(), DataError> {
        let r = &self.rules;
        if let Some(b) = r.start_buildings.iter().find(|b| !self.buildings.contains_key(*b)) {
            return Err(invalid(file, format!("starts with building \"{b}\", which is not in buildings.ron")));
        }
        if let Some(u) = r.start_units.iter().find(|u| !self.units.contains_key(*u)) {
            return Err(invalid(file, format!("starts with unit \"{u}\", which is not in units.ron")));
        }
        if let Some(n) = r.start_nodes.iter().find(|n| self.resources.get(&n.kind).is_some_and(|d| d.field)) {
            return Err(invalid(file, format!("starts with \"{}\" on the map, but it is a field that only grows on a farm", n.kind)));
        }
        if let Some(n) = r.start_nodes.iter().find(|n| !self.resources.contains_key(&n.kind)) {
            return Err(invalid(file, format!("lays out \"{}\", which is not in resources.ron", n.kind)));
        }
        if !(r.build_speedup > 0.0 && r.build_speedup <= 1.0) {
            return Err(invalid(file, format!("build_speedup {} must be above 0 and at most 1", r.build_speedup)));
        }
        if let Some((u, _)) = r.waves.iter().flat_map(|w| w.units.iter()).find(|(u, _)| !self.units.contains_key(u)) {
            return Err(invalid(file, format!("a wave sends \"{u}\", which is not in units.ron")));
        }
        if r.queue_limit == 0 {
            return Err(invalid(file, "queue_limit must be at least 1".to_string()));
        }
        if !(r.foundation_hp > 0.0 && r.foundation_hp <= 1.0) {
            return Err(invalid(file, format!("foundation_hp {} must be above 0 and at most 1", r.foundation_hp)));
        }
        if let Some(n) = r.start_nodes.iter().find(|n| n.distance.0 <= 0.0 || n.distance.1 < n.distance.0) {
            return Err(invalid(file, format!("\"{}\": distance must be (nearest, farthest) with 0 < nearest <= farthest", n.kind)));
        }
        Ok(())
    }

    fn check_buildings(&self, file: &Path) -> Result<(), DataError> {
        for b in self.buildings.values() {
            if b.hp <= 0.0 || b.build_time <= 0.0 {
                return Err(invalid(file, format!("\"{}\": hp and build_time must be above zero", b.id)));
            }
            if let Some((x, z)) = b.footprint {
                let on_grid = |v: f32| v > 0.0 && v % crate::grid::CELL_SIZE == 0.0;
                if !on_grid(x) || !on_grid(z) {
                    return Err(invalid(file, format!("\"{}\": footprint {x} × {z} is not a multiple of the 2 m grid", b.id)));
                }
            }
            if let Some(place) = b.menu {
                if place.slot >= MenuPlace::SLOTS {
                    return Err(invalid(file, format!("\"{}\": menu slot {} past the page's {}", b.id, place.slot, MenuPlace::SLOTS)));
                }
                if b.footprint.is_none() {
                    return Err(invalid(file, format!("\"{}\" is in a build menu but has no footprint to place", b.id)));
                }
                if let Some(other) = self.buildings.values().find(|o| o.id != b.id && o.menu == Some(place)) {
                    return Err(invalid(file, format!("\"{}\" and \"{}\" share a menu slot", b.id, other.id)));
                }
            }
            if b.ground_speed.is_some_and(|s| !(0.1..=10.0).contains(&s)) || (b.ground_speed.is_some() && !(b.line && b.walkable)) {
                return Err(invalid(file, format!("\"{}\": a road is laid as a line, walked over, at a speed of 0.1 to 10", b.id)));
            }
            if b.line && b.footprint.is_some_and(|(x, z)| x != crate::grid::CELL_SIZE || z != crate::grid::CELL_SIZE) {
                return Err(invalid(file, format!("\"{}\" is laid as a line, so its footprint is one cell", b.id)));
            }
            if let Some(to) = &b.upgrades_to {
                match self.buildings.get(to) {
                    None => return Err(invalid(file, format!("\"{}\" upgrades to \"{to}\", which is not in buildings.ron", b.id))),
                    Some(t) if t.footprint != b.footprint => {
                        return Err(invalid(file, format!("\"{}\" upgrades to \"{to}\", whose footprint differs", b.id)));
                    }
                    _ => {}
                }
            }
            if b.attack.as_ref().is_some_and(|a| a.kind == AttackKind::Pierce && a.projectile_speed.is_none()) {
                return Err(invalid(file, format!("\"{}\" shoots without a projectile_speed", b.id)));
            }
            if let Some(field) = &b.field {
                if !self.resources.get(field).is_some_and(|r| r.field) {
                    return Err(invalid(file, format!("\"{}\" grows \"{field}\", which is not a field in resources.ron", b.id)));
                }
            }
            if let Some(unit) = b.trains.iter().find(|u| !self.units.contains_key(*u)) {
                return Err(invalid(file, format!("\"{}\" trains \"{unit}\", which is not in units.ron", b.id)));
            }
            if let Some(unit) = b.trains.iter().find(|u| self.units.get(*u).is_some_and(|d| !d.train_time.is_some_and(|s| s > 0.0))) {
                return Err(invalid(file, format!("\"{}\" trains \"{unit}\", which has no train_time above zero in units.ron", b.id)));
            }
        }
        Ok(())
    }

    fn check_ages(&self, file: &Path) -> Result<(), DataError> {
        for a in self.ages.values() {
            for r in &a.requires {
                match r {
                    AgeRequirement::Buildings(kinds) => {
                        if let Some(k) = kinds.iter().find(|k| !self.buildings.contains_key(*k)) {
                            return Err(invalid(file, format!("{} requires \"{k}\", which is not in buildings.ron", a.name)));
                        }
                    }
                    AgeRequirement::Tech(t) if !self.techs.contains_key(t) => {
                        return Err(invalid(file, format!("{} requires \"{t}\", which is not in techs.ron", a.name)));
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
                return Err(invalid(file, format!("\"{}\" is researched at \"{}\", which is not in buildings.ron", t.id, t.building)));
            }
            for e in &t.effects {
                if let Effect::Convert { from, to } = e {
                    if let Some(u) = [from, to].into_iter().find(|u| !self.units.contains_key(*u)) {
                        return Err(invalid(file, format!("\"{}\" converts \"{u}\", which is not in units.ron", t.id)));
                    }
                }
            }
            if let Some(req) = t.requires.iter().find(|r| !self.techs.contains_key(*r)) {
                return Err(invalid(file, format!("\"{}\" requires \"{req}\", which is not in techs.ron", t.id)));
            }
        }
        Ok(())
    }
}

/// Every file [`GameData::load`] reads from `dir`, as it stands now: what to watch for changes.
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = ["units.ron", "buildings.ron", "resources.ron", "techs.ron", "ages.ron", "match.ron", "palette.ron"].iter().map(|f| dir.join(f)).filter(|p| p.exists()).collect();
    files.extend(ron_files_in(&dir.join("nations")).unwrap_or_default());
    files
}

/// The game's `data/` directory: `SOVEREIGNTY_DATA` when set, else the one under [`root`].
pub fn default_dir() -> PathBuf {
    std::env::var_os("SOVEREIGNTY_DATA").map(PathBuf::from).unwrap_or_else(|| root().join("data"))
}

/// Where the game's files are — `data/` and `assets/`: beside the executable when they were
/// shipped there (`tools/package.sh`), else the repository it was built from.
pub fn root() -> PathBuf {
    let beside = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
    match beside {
        Some(dir) if dir.join("data").is_dir() => dir,
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")),
    }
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
    let text = std::fs::read_to_string(file).map_err(|source| DataError::Read { file: file.to_path_buf(), source })?;
    parse_ron(file, &text)
}

/// The `.ron` files directly in `dir`, sorted; none when `dir` does not exist.
fn ron_files_in(dir: &Path) -> Result<Vec<PathBuf>, DataError> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let entries = std::fs::read_dir(dir).map_err(|source| DataError::Read { file: dir.to_path_buf(), source })?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "ron"))
        .collect();
    files.sort();
    Ok(files)
}

fn by_id<T>(file: &Path, items: Vec<T>, id: impl Fn(&T) -> &String) -> Result<BTreeMap<String, T>, DataError> {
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
    let valid = !id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if valid {
        Ok(())
    } else {
        Err(invalid(file, format!("id \"{id}\" must be lowercase ASCII letters, digits and '_'")))
    }
}

fn invalid(file: &Path, message: impl Into<String>) -> DataError {
    DataError::Invalid { file: file.to_path_buf(), message: message.into() }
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
        let militia = &data.units["militia"];
        assert_eq!(militia.cost, Cost { food: 35, wood: 25, gold: 0 });
        assert_eq!(militia.attack.as_ref().unwrap().bonuses[0].amount, 12.0);
    }

    #[test]
    fn a_syntax_error_names_file_line_and_column() {
        let err = parse_ron::<Vec<UnitDef>>(Path::new("units.ron"), "[\n  (id: \"x\",, )\n]").unwrap_err();
        let DataError::Parse { line, .. } = &err else { panic!("{err}") };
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
        let dir = std::env::temp_dir().join(format!("sovereignty-data-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for f in ["palette.ron", "resources.ron"] {
            std::fs::copy(default_dir().join(f), dir.join(f)).unwrap();
        }
        // Rules that name nothing, so the empty units.ron below is the only thing wrong.
        std::fs::write(dir.join("match.ron"), "(starting_stock: (), pop_cap: 1, start_buildings: [], start_units: [], start_nodes: [], build_speedup: 0.75, foundation_hp: 0.1, queue_limit: 5, market: (lot: 100, price: 100, slip: 0.03, recovery: 60, gold_per_metre: 0.4), main_radius: 30)").unwrap();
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
}
