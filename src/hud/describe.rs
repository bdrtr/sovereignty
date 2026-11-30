//! What a building or a unit is, in a few lines for the command grid's tooltip: its name and cost,
//! the data's one-line description, and what the data says it does — population, what it trains,
//! what it takes in, its hit points and building time; a unit's attack, armour, speed, its bonuses
//! and its training time; a technology's effect and research time. Read from the data each time,
//! so a balance change shows at once.

use crate::data::{AttackKind, BuildingDef, Cost, GameData, Resource, UnitDef};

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

fn building_facts(data: &GameData, def: &BuildingDef) -> String {
    let mut facts = Vec::new();
    if def.pop > 0 {
        facts.push(format!("+{} population", def.pop));
    }
    if !def.trains.is_empty() {
        let names: Vec<String> = def.trains.iter().map(|u| data.unit(u).map_or(u.clone(), |d| d.name.clone())).collect();
        facts.push(format!("trains {}", names.join(", ")));
    }
    if !def.accepts.is_empty() {
        let kinds: Vec<&str> = def.accepts.iter().map(|r| resource(*r)).collect();
        facts.push(format!("takes {}", kinds.join(", ")));
    }
    facts.push(format!("{} HP", def.hp));
    facts.push(format!("builds in {} s", def.build_time));
    facts.join(" · ")
}

fn unit_facts(def: &UnitDef) -> Vec<String> {
    let mut fight = Vec::new();
    if let Some(a) = &def.attack {
        let reach = if a.range > 0.0 { format!(", range {} m", a.range) } else { String::new() };
        let kind = match a.kind {
            AttackKind::Melee => "melee",
            AttackKind::Pierce => "arrows",
        };
        fight.push(format!("attack {} ({kind}{reach})", a.damage));
    }
    fight.push(format!("armour {}/{}", def.armor.melee, def.armor.pierce));
    fight.push(format!("{} HP", def.hp));
    fight.push(format!("speed {}", def.speed));
    let mut lines = vec![fight.join(" · ")];
    if let Some(a) = &def.attack {
        if !a.bonuses.is_empty() {
            let bonuses: Vec<String> = a.bonuses.iter().map(|b| format!("+{} against {}", b.amount, b.against)).collect();
            lines.push(bonuses.join(", "));
        }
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
    fn a_militia_says_how_it_fights() {
        let lines = unit(&data(), "militia");
        assert!(lines.iter().any(|l| l.contains("against cavalry")), "{lines:?}");
        assert!(lines.iter().any(|l| l.starts_with("trains in")), "{lines:?}");
    }
}
