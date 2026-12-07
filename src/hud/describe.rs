//! What a building or a unit is, in a few lines for the command grid's tooltip: its name and cost,
//! the data's one-line description, and what the data says it does — population, what it trains,
//! what it takes in, its hit points and building time; a unit's attack, armour, speed, its bonuses
//! and its training time; a technology's effect and research time. Read from the data each time,
//! so a balance change shows at once.

use crate::data::{Age, AttackKind, BuildingDef, Cost, Effect, GameData, Resource, Stat, UnitDef};

/// The lines for building `id`.
pub(super) fn building(data: &GameData, id: &str) -> Vec<String> {
    let Some(def) = data.buildings.get(id) else { return Vec::new() };
    let mut lines = vec![format!("{} — {}", def.name, price(def.cost))];
    lines.extend(def.description.clone());
    lines.push(building_facts(data, def));
    lines
}

/// The lines for technology `id`: name, cost, what it does, where and how long.
pub(super) fn tech(data: &GameData, id: &str) -> Vec<String> {
    let Some(def) = data.techs.get(id) else { return Vec::new() };
    let mut lines = vec![format!("{} — {}", def.name, price(def.cost))];
    lines.extend(def.description.clone());
    let at = data.buildings.get(&def.building).map_or(def.building.clone(), |b| b.name.clone());
    lines.push(format!("researched at the {at} in {} s", def.time));
    lines
}

/// The lines for unit `id`.
pub(super) fn unit(data: &GameData, id: &str) -> Vec<String> {
    let Some(def) = data.unit(id) else { return Vec::new() };
    let mut lines = vec![format!("{} — {}", def.name, price(def.cost))];
    lines.extend(def.description.clone());
    lines.extend(unit_facts(def));
    lines
}

/// The lines for nation `id`, for choosing it: its way of playing, then what it starts with and
/// every bonus, each read from its effects.
pub(super) fn nation(data: &GameData, id: &str) -> Vec<String> {
    let Some(def) = data.nations.get(id) else { return Vec::new() };
    let mut lines: Vec<String> = def.description.iter().cloned().collect();
    if def.starting_bonus != Cost::default() {
        lines.push(format!("Extra at the start: {}", price(def.starting_bonus)));
    }
    for u in &def.starting_units {
        lines.push(format!("Starts with one more {}", name_of(data, u)));
    }
    let from = |u: &String| data.buildings.values().find(|b| b.trains.contains(u)).map_or(String::new(), |b| format!(", from the {}", b.name));
    if let Some(u) = &def.unique_unit {
        lines.push(format!("Own soldier: {}{}", name_of(data, u), from(u)));
    }
    if let Some(b) = def.unique_building.as_ref().and_then(|b| data.buildings.get(b)) {
        let instead = def.replaces.iter().find(|(_, own)| **own == b.id).and_then(|(common, _)| data.buildings.get(common)).map_or(String::new(), |c| format!(" instead of the {}", c.name));
        lines.push(format!("Own building: {}{instead}, from the {}", b.name, age(b.age)));
    }
    if let Some(u) = &def.super_unit {
        lines.push(format!("Super unit: {}{}, in the {}", name_of(data, u), from(u), data.unit(u).map_or(String::new(), |d| age(d.age))));
    }
    for t in def.techs.iter().filter_map(|t| data.techs.get(t)) {
        lines.push(format!("Own technology: {}, in the {}", t.name, age(t.age)));
    }
    lines.extend(def.bonuses.iter().map(|e| effect(data, e)));
    for b in &def.age_bonuses {
        lines.extend(b.effects.iter().map(|e| format!("From the {}: {}", age(b.age), effect(data, e))));
    }
    lines
}

/// One effect in words: "Cavalry: speed +15%", "Farm: cost -25%", "Ox Cart from the Tribal Age".
fn effect(data: &GameData, e: &Effect) -> String {
    match e {
        Effect::Multiply { tag, stat, by } => {
            let percent = ((by - 1.0) * 100.0).round();
            format!("{}: {} {}{percent}%", name_of(data, tag), stat_name(*stat), if percent >= 0.0 { "+" } else { "" })
        }
        Effect::Add { tag, stat, amount } => format!("{}: {} {}{amount}", name_of(data, tag), stat_name(*stat), if *amount >= 0.0 { "+" } else { "" }),
        Effect::Unlock { id, age: a } => format!("{} from the {}", name_of(data, id), age(*a)),
        Effect::Convert { from, to } => format!("{} become {}", name_of(data, from), name_of(data, to)),
    }
}

/// What a tag or id names: a unit's, building's or technology's name, else the tag in words.
fn name_of(data: &GameData, tag: &str) -> String {
    let named = data.unit(tag).map(|u| u.name.clone()).or_else(|| data.buildings.get(tag).map(|b| b.name.clone())).or_else(|| data.techs.get(tag).map(|t| t.name.clone()));
    named.unwrap_or_else(|| {
        let words = tag.replace('_', " ");
        let mut chars = words.chars();
        chars.next().map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
    })
}

fn stat_name(stat: Stat) -> &'static str {
    match stat {
        Stat::Speed => "speed",
        Stat::Carry => "carries",
        Stat::TrainSpeed => "training speed",
        Stat::WoodGatherRate => "woodcutting",
        Stat::GoldGatherRate => "gold mining",
        Stat::FarmGatherRate => "farming",
        Stat::HuntGatherRate => "hunting",
        Stat::Amount => "holds",
        Stat::Attack => "attack",
        Stat::AttackSpeed => "attack speed",
        Stat::BuildingAttack => "damage to buildings",
        Stat::Range => "range",
        Stat::MeleeArmor => "melee armour",
        Stat::PierceArmor => "pierce armour",
        Stat::TradeGold => "trade gold",
        Stat::Capacity => "capacity",
        Stat::Cost => "cost",
        Stat::Hp => "hit points",
        Stat::Sight => "sight",
        Stat::BuildSpeed => "building speed",
        Stat::Shots => "arrows",
        Stat::PierceAttack => "pierce attack",
        Stat::HealRate => "healing",
        Stat::MeleeRecoil => "melee attackers hurt",
        Stat::SiegeDamageTaken => "damage taken from siege",
        Stat::GatherRate => "gathering",
        Stat::Population => "population taken",
        Stat::Leads => "shots aimed ahead",
        Stat::Homing => "arrows that never miss",
        Stat::Passes => "passing on a single line",
        Stat::RoadSpeed => "speed on roads",
        Stat::Tax => "tax",
        Stat::RegionPoints => "sovereignty",
        Stat::CaptureSpeed => "taking flag points",
        Stat::LinkedSpeed => "speed in linked regions",
        Stat::Slip => "price slip",
        Stat::Production => "production",
        Stat::Wired => "regions wired",
        Stat::Haul => "hauls",
    }
}

fn age(a: Age) -> String {
    super::notice::age_name(a)
}

fn building_facts(data: &GameData, def: &BuildingDef) -> String {
    let mut facts = Vec::new();
    if def.pop > 0 {
        facts.push(format!("+{} population", def.pop));
    }
    if !def.trains.is_empty() {
        // A nation's own unit is named as such: the others' are not the viewer's to train.
        let own = |u: &str| data.nations.values().any(|n| n.own_things().any(|t| t == u));
        let mut names: Vec<String> = def.trains.iter().filter(|u| !own(u)).map(|u| data.unit(u).map_or(u.clone(), |d| d.name.clone())).collect();
        if def.trains.iter().any(|u| own(u)) {
            names.push("your nation's own soldier".into());
        }
        facts.push(format!("trains {}", names.join(", ")));
    }
    if let Some(a) = &def.attack {
        let arrows = if a.shots > 1 { format!("{} arrows", a.shots) } else { "arrows".into() };
        facts.push(format!("shoots {arrows} of {} at {} m", a.damage, a.range));
    }
    if !def.accepts.is_empty() {
        let kinds: Vec<&str> = def.accepts.iter().map(|r| resource(*r)).collect();
        facts.push(format!("takes {}", kinds.join(", ")));
    }
    if let Some(shelter) = &def.shelter {
        facts.push(format!("shelters {}", shelter.capacity));
    }
    if let Some(h) = &def.heal {
        let whom = if h.only.is_empty() { "units".to_string() } else { h.only.iter().map(|t| format!("{}s", t.replace('_', " "))).collect::<Vec<_>>().join(", ") };
        facts.push(format!("mends {whom} {} HP a second within {} m", h.rate, h.range));
    }
    if let Some(span) = def.span {
        facts.push(format!("crosses up to {span} m of water"));
    }
    if def.rail {
        facts.push("a horse wagon runs on it".into());
        facts.push(format!("{} HP a piece", def.hp));
    } else {
        facts.push(format!("{} HP", def.hp));
    }
    if def.armor.melee != 0.0 || def.armor.pierce != 0.0 {
        facts.push(format!("armour {}/{}", def.armor.melee, def.armor.pierce));
    }
    facts.push(format!("builds in {} s", def.build_time));
    facts.join(" · ")
}

fn unit_facts(def: &UnitDef) -> Vec<String> {
    let mut fight = Vec::new();
    if let Some(a) = &def.attack {
        let reach = if a.range > 0.0 { format!(", range {} m", a.range) } else { String::new() };
        let kind = match a.kind {
            AttackKind::Melee => "melee",
            // Stones and iron shot from the siege engines, arrows from the rest.
            AttackKind::Pierce if def.tags.iter().any(|t| t == "siege") => "shot",
            AttackKind::Pierce => "arrows",
        };
        fight.push(format!("attack {} ({kind}{reach})", a.damage));
    }
    fight.push(format!("armour {}/{}", def.armor.melee, def.armor.pierce));
    fight.push(format!("{} HP", def.hp));
    fight.push(if def.rails { format!("speed {} on rails, nowhere else", def.speed) } else { format!("speed {}", def.speed) });
    let mut lines = vec![fight.join(" · ")];
    if let Some(haul) = def.haul {
        lines.push(format!("hauls {haul}"));
    }
    if let Some(a) = &def.attack {
        if !a.bonuses.is_empty() {
            let bonuses: Vec<String> = a.bonuses.iter().map(|b| format!("+{} against {}", b.amount, b.against)).collect();
            lines.push(bonuses.join(", "));
        }
        // What a siege engine does besides.
        let mut siege = Vec::new();
        if let Some(b) = a.building_damage {
            siege.push(format!("{b} on buildings"));
        }
        if let Some(r) = a.area {
            siege.push(format!("strikes {r} m round"));
        }
        if let Some(m) = a.min_range {
            siege.push(format!("nothing nearer than {m} m"));
        }
        if let Some(t) = a.setup {
            siege.push(format!("sets up and packs in {t} s"));
        }
        if !siege.is_empty() {
            lines.push(siege.join(" · "));
        }
    }
    if let Some(h) = &def.heal {
        lines.push(format!("heals {} HP a second within {} m", h.rate, h.range));
    }
    if let Some(t) = def.train_time {
        lines.push(format!("trains in {t} s"));
    }
    lines
}

/// "175 wood", "50 food, 20 gold", "free".
pub(super) fn price(cost: Cost) -> String {
    let parts: Vec<String> =
        [(cost.food, "food"), (cost.wood, "wood"), (cost.gold, "gold")].into_iter().filter(|(n, _)| *n > 0).map(|(n, what)| format!("{n} {what}")).collect();
    if parts.is_empty() { "free".into() } else { parts.join(", ") }
}

fn resource(r: Resource) -> &'static str {
    match r {
        Resource::Food => "food",
        Resource::Wood => "wood",
        Resource::Gold => "gold",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A nation's bonuses read in words, from its data.
    #[test]
    fn a_nation_is_described_from_its_bonuses() {
        let data = GameData::load(&crate::data::default_dir()).unwrap();
        let mongols = nation(&data, "mongol");
        assert_eq!(mongols[0], "Speed, raids and a base on the move.");
        assert!(mongols.contains(&"Starts with one more Scout".to_string()), "{mongols:?}");
        assert!(mongols.contains(&"Cavalry: speed +15%".to_string()), "{mongols:?}");
        assert!(mongols.contains(&"Ox Cart from the Tribal Age".to_string()), "{mongols:?}");
        assert!(mongols.contains(&"Own soldier: Mangudai, from the Castle".to_string()), "{mongols:?}");
        let england = nation(&data, "england");
        assert!(england.contains(&"Extra at the start: 100 food".to_string()), "{england:?}");
        assert!(england.contains(&"Farm: cost -15%".to_string()), "{england:?}");
        assert!(england.contains(&"From the Kingdom Age: Archer: range +1".to_string()), "{england:?}");
    }

    fn data() -> GameData {
        GameData::load(&crate::data::default_dir()).expect("repository data loads")
    }

    /// The playtest's complaint: "it only says House and 30 wood, not what it is for".
    #[test]
    fn a_house_says_what_it_gives() {
        let lines = building(&data(), "house");
        assert_eq!(lines[0], "House — 30 wood");
        assert!(lines.len() >= 3, "a description and its facts: {lines:?}");
        assert!(lines.last().unwrap().starts_with("+5 population"), "{lines:?}");
    }

    #[test]
    fn a_mangonel_says_what_siege_it_does() {
        let lines = unit(&data(), "mangonel");
        assert!(lines.iter().any(|l| l.contains("strikes 1.5 m round") && l.contains("nothing nearer than 4 m") && l.contains("sets up")), "{lines:?}");
        assert!(building(&data(), "stone_wall").iter().any(|l| l.contains("armour 6/10")));
    }

    #[test]
    fn a_militia_says_how_it_fights() {
        let lines = unit(&data(), "militia");
        assert!(lines.iter().any(|l| l.contains("against cavalry")), "{lines:?}");
        assert!(lines.iter().any(|l| l.starts_with("trains in")), "{lines:?}");
    }
}
