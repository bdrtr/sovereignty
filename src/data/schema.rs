//! The shapes of the RON files under `data/`.
//!
//! Field names are what a designer types, so they are short and plain. Identifiers (`id`) are
//! lowercase ASCII (`light_cavalry`); `name` is the English display name until localisation lands.

use serde::Deserialize;

/// The five ages, in order: `Age::Kingdom > Age::Tribal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Age {
    Tribal,
    Kingdom,
    Empire,
    Sovereignty,
    Industrial,
}

/// The three resources.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Resource {
    Food,
    Wood,
    Gold,
}

/// A price in the three resources. A resource left out is zero: `(wood: 30)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Cost {
    pub food: u32,
    pub wood: u32,
    pub gold: u32,
}

/// Armour against the two kinds of attack. Left out, both are zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Armor {
    pub melee: f32,
    pub pierce: f32,
}

/// Which armour an attack is checked against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum AttackKind {
    /// Swords and spears: the target's melee armour.
    Melee,
    /// Arrows and shot: the target's pierce armour; fires a projectile.
    Pierce,
}

/// Extra damage against targets carrying a tag ("militia: +12 against cavalry").
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bonus {
    pub against: String,
    pub amount: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attack {
    pub damage: f32,
    pub kind: AttackKind,
    /// Metres; zero for melee.
    #[serde(default)]
    pub range: f32,
    #[serde(default)]
    pub bonuses: Vec<Bonus>,
}

/// A unit type.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitDef {
    pub id: String,
    pub name: String,
    pub age: Age,
    pub cost: Cost,
    pub hp: f32,
    /// Left out for units that do not fight (caravans, standard bearers).
    #[serde(default)]
    pub attack: Option<Attack>,
    /// Metres per second.
    pub speed: f32,
    #[serde(default)]
    pub armor: Armor,
    /// Sight radius, metres.
    pub sight: f32,
    /// What bonuses look for: `infantry`, `cavalry`, `archer`, `villager`, `siege`…
    #[serde(default)]
    pub tags: Vec<String>,
    /// Population taken.
    #[serde(default = "one")]
    pub pop: u32,
}

fn one() -> u32 {
    1
}

/// A building type.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildingDef {
    pub id: String,
    pub name: String,
    pub age: Age,
    pub cost: Cost,
    pub hp: f32,
    /// Seconds for one villager.
    pub build_time: f32,
    /// Size on the ground `(x, z)` in metres, a multiple of the 2 m grid. Left out where the
    /// design document does not give one yet.
    #[serde(default)]
    pub footprint: Option<(f32, f32)>,
    /// Population provided.
    #[serde(default)]
    pub pop: u32,
    /// Unit ids trained here.
    #[serde(default)]
    pub trains: Vec<String>,
    /// Resources dropped off here.
    #[serde(default)]
    pub accepts: Vec<Resource>,
    /// Sight radius, metres; left out where the design document's sight table has none.
    #[serde(default)]
    pub sight: Option<f32>,
}

/// What a technology does. The set grows in phase 2.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Effect {
    /// Multiplies a stat of everything carrying a tag: `Multiply(tag: "villager", stat: "speed", by: 1.1)`.
    Multiply { tag: String, stat: String, by: f32 },
    /// Adds to a stat of everything carrying a tag.
    Add { tag: String, stat: String, amount: f32 },
    /// Makes a unit, building or technology available.
    Unlock { id: String },
    /// Turns every unit of one type into another (upgrade lines, the firearms reform).
    Convert { from: String, to: String },
}

/// A technology.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechDef {
    pub id: String,
    pub name: String,
    pub age: Age,
    /// Id of the building that researches it.
    pub building: String,
    pub cost: Cost,
    /// Seconds.
    pub time: f32,
    #[serde(default)]
    pub requires: Vec<String>,
    pub effects: Vec<Effect>,
}

/// A nation. Its full bonus schema arrives in phase 3.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NationDef {
    pub id: String,
    pub name: String,
    /// Added to the starting resources.
    #[serde(default)]
    pub starting_bonus: Cost,
    #[serde(default)]
    pub bonuses: Vec<Effect>,
    #[serde(default)]
    pub unique_unit: Option<String>,
    #[serde(default)]
    pub super_unit: Option<String>,
    #[serde(default)]
    pub unique_building: Option<String>,
}
