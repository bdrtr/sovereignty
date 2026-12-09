//! What a building or a unit is, in a few lines for the command grid's tooltip: its name and cost,
//! the data's one-line description, and what the data says it does — population, what it trains,
//! what it takes in, its hit points and building time; a unit's attack, armour, speed, its bonuses
//! and its training time; a technology's effect and research time. Read from the data each time,
//! so a balance change shows at once; said in the player's language ([`crate::lang`]).

use gizmo::prelude::*;

use crate::data::{Age, AttackKind, BuildingDef, Cost, Effect, GameData, Resource, Stat, UnitDef};
use crate::lang::{self, Kind};

/// The lines for building `id`.
pub(super) fn building(world: &World, data: &GameData, id: &str) -> Vec<String> {
    let Some(def) = data.buildings.get(id) else {
        return Vec::new();
    };
    let mut lines = vec![titled(
        world,
        &lang::name(world, Kind::Building, id, &def.name),
        def.cost,
    )];
    lines.extend(description(
        world,
        Kind::Building,
        id,
        def.description.as_deref(),
    ));
    lines.push(building_facts(world, data, def));
    lines
}

/// The lines for technology `id`: name, cost, what it does, where and how long.
pub(super) fn tech(world: &World, data: &GameData, id: &str) -> Vec<String> {
    let Some(def) = data.techs.get(id) else {
        return Vec::new();
    };
    let mut lines = vec![titled(
        world,
        &lang::name(world, Kind::Tech, id, &def.name),
        def.cost,
    )];
    lines.extend(description(
        world,
        Kind::Tech,
        id,
        def.description.as_deref(),
    ));
    let at = name_of(world, data, &def.building);
    lines.push(lang::text_with(
        world,
        "describe.researched",
        &[("at", &at), ("time", &lang::number(world, def.time))],
    ));
    lines
}

/// The lines for unit `id`.
pub(super) fn unit(world: &World, data: &GameData, id: &str) -> Vec<String> {
    let Some(def) = data.unit(id) else {
        return Vec::new();
    };
    let mut lines = vec![titled(
        world,
        &lang::name(world, Kind::Unit, id, &def.name),
        def.cost,
    )];
    lines.extend(description(
        world,
        Kind::Unit,
        id,
        def.description.as_deref(),
    ));
    lines.extend(unit_facts(world, data, def));
    lines
}

/// The lines for nation `id`, for choosing it: its way of playing, then what it starts with and
/// every bonus, each read from its effects.
pub(super) fn nation(world: &World, data: &GameData, id: &str) -> Vec<String> {
    let Some(def) = data.nations.get(id) else {
        return Vec::new();
    };
    let t = |key: &str, args: &[(&str, &str)]| lang::text_with(world, key, args);
    let mut lines: Vec<String> = description(world, Kind::Nation, id, def.description.as_deref())
        .into_iter()
        .collect();
    if def.starting_bonus != Cost::default() {
        lines.push(t(
            "describe.nation.extra",
            &[("cost", &price(world, def.starting_bonus))],
        ));
    }
    for u in &def.starting_units {
        lines.push(t(
            "describe.nation.one_more",
            &[("unit", &name_of(world, data, u))],
        ));
    }
    let from = |u: &String| {
        data.buildings
            .values()
            .find(|b| b.trains.contains(u))
            .map(|b| name_of(world, data, &b.id))
    };
    if let Some(u) = &def.unique_unit {
        let name = name_of(world, data, u);
        lines.push(match from(u) {
            Some(at) => t(
                "describe.nation.own_soldier_from",
                &[("unit", &name), ("at", &at)],
            ),
            None => t("describe.nation.own_soldier", &[("unit", &name)]),
        });
    }
    if let Some(b) = def
        .unique_building
        .as_ref()
        .and_then(|b| data.buildings.get(b))
    {
        let name = name_of(world, data, &b.id);
        let age = age(world, b.age);
        let instead = def
            .replaces
            .iter()
            .find(|(_, own)| **own == b.id)
            .map(|(common, _)| name_of(world, data, common));
        lines.push(match instead {
            Some(common) => t(
                "describe.nation.own_building_instead",
                &[("building", &name), ("instead", &common), ("age", &age)],
            ),
            None => t(
                "describe.nation.own_building",
                &[("building", &name), ("age", &age)],
            ),
        });
    }
    if let Some(u) = &def.super_unit {
        let (name, age) = (
            name_of(world, data, u),
            data.unit(u).map_or(String::new(), |d| age(world, d.age)),
        );
        lines.push(match from(u) {
            Some(at) => t(
                "describe.nation.super_unit_from",
                &[("unit", &name), ("at", &at), ("age", &age)],
            ),
            None => t(
                "describe.nation.super_unit",
                &[("unit", &name), ("age", &age)],
            ),
        });
    }
    for t_id in def.techs.iter().filter(|t| data.techs.contains_key(*t)) {
        let age = data
            .techs
            .get(t_id)
            .map_or(String::new(), |d| age(world, d.age));
        lines.push(t(
            "describe.nation.own_tech",
            &[("tech", &name_of(world, data, t_id)), ("age", &age)],
        ));
    }
    lines.extend(def.bonuses.iter().map(|e| effect(world, data, e)));
    for b in &def.age_bonuses {
        let age = age(world, b.age);
        lines.extend(b.effects.iter().map(|e| {
            t(
                "describe.from_age",
                &[("age", &age), ("effect", &effect(world, data, e))],
            )
        }));
    }
    lines
}

/// "House — 30 wood".
fn titled(world: &World, name: &str, cost: Cost) -> String {
    lang::text_with(
        world,
        "describe.title",
        &[("name", name), ("cost", &price(world, cost))],
    )
}

/// The data's one-line description of `id`, in the player's language: another language has it in
/// its table under `desc.<kind>.<id>` (the data's English if it has not).
fn description(world: &World, kind: Kind, id: &str, english: Option<&str>) -> Option<String> {
    english.map(|e| lang::described(world, kind, id, e))
}

/// One effect in words: "Cavalry: speed +15%", "Farm: cost -25%", "Ox Cart from the Tribal Age".
fn effect(world: &World, data: &GameData, e: &Effect) -> String {
    let t = |key: &str, args: &[(&str, &str)]| lang::text_with(world, key, args);
    match e {
        Effect::Multiply { tag, stat, by } => {
            let percent = ((by - 1.0) * 100.0).round();
            let sign = if percent >= 0.0 { "+" } else { "-" };
            t(
                "describe.effect.percent",
                &[
                    ("what", &lang::capital(&name_of(world, data, tag))),
                    ("stat", &stat_name(world, *stat)),
                    ("sign", sign),
                    ("percent", &lang::number(world, percent.abs())),
                ],
            )
        }
        Effect::Add { tag, stat, amount } => {
            let change = format!("{}{amount}", if *amount >= 0.0 { "+" } else { "" });
            t(
                "describe.effect.add",
                &[
                    ("what", &lang::capital(&name_of(world, data, tag))),
                    ("stat", &stat_name(world, *stat)),
                    ("change", &change),
                ],
            )
        }
        Effect::Unlock { id, age: a } => t(
            "describe.effect.unlock",
            &[
                ("what", &name_of(world, data, id)),
                ("age", &age(world, *a)),
            ],
        ),
        Effect::Convert { from, to } => t(
            "describe.effect.convert",
            &[
                ("from", &name_of(world, data, from)),
                ("to", &name_of(world, data, to)),
            ],
        ),
    }
}

/// What a tag or id names: a unit's, building's or technology's name, else the tag in words.
fn name_of(world: &World, data: &GameData, tag: &str) -> String {
    if let Some(u) = data.unit(tag) {
        return lang::name(world, Kind::Unit, tag, &u.name);
    }
    if let Some(b) = data.buildings.get(tag) {
        return lang::name(world, Kind::Building, tag, &b.name);
    }
    if let Some(t) = data.techs.get(tag) {
        return lang::name(world, Kind::Tech, tag, &t.name);
    }
    lang::name(world, Kind::Tag, tag, &tag.replace('_', " "))
}

/// "wood_gather_rate" for `Stat::WoodGatherRate`: its key.
fn stat_name(world: &World, stat: Stat) -> String {
    let mut key = String::from("stat.");
    for (i, c) in format!("{stat:?}").chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            key.push('_');
        }
        key.extend(c.to_lowercase());
    }
    lang::text(world, &key)
}

fn age(world: &World, a: Age) -> String {
    crate::lang::age(world, a)
}

fn building_facts(world: &World, data: &GameData, def: &BuildingDef) -> String {
    let t = |key: &str, args: &[(&str, &str)]| lang::text_with(world, key, args);
    let mut facts = Vec::new();
    if def.pop > 0 {
        facts.push(t(
            "describe.building.pop",
            &[("n", &lang::number(world, def.pop))],
        ));
    }
    if !def.trains.is_empty() {
        // A nation's own unit is named as such: the others' are not the viewer's to train.
        let own = |u: &str| {
            data.nations
                .values()
                .any(|n| n.own_things().any(|t| t == u))
        };
        let mut names: Vec<String> = def
            .trains
            .iter()
            .filter(|u| !own(u))
            .map(|u| name_of(world, data, u))
            .collect();
        if def.trains.iter().any(|u| own(u)) {
            names.push(lang::text(world, "describe.building.own_soldier"));
        }
        facts.push(t(
            "describe.building.trains",
            &[("units", &names.join(", "))],
        ));
    }
    if let Some(a) = &def.attack {
        let (damage, range) = (lang::number(world, a.damage), lang::number(world, a.range));
        facts.push(lang::count(
            world,
            "describe.building.shoots",
            i64::from(a.shots),
            &[("damage", &damage), ("range", &range)],
        ));
    }
    if !def.accepts.is_empty() {
        let kinds: Vec<String> = def.accepts.iter().map(|r| resource(world, *r)).collect();
        facts.push(t("describe.building.takes", &[("what", &kinds.join(", "))]));
    }
    if let Some(shelter) = &def.shelter {
        facts.push(t(
            "describe.building.shelters",
            &[("n", &lang::number(world, shelter.capacity))],
        ));
    }
    if let Some(h) = &def.heal {
        let whom = if h.only.is_empty() {
            lang::text(world, "describe.building.unit")
        } else {
            lang::list(
                world,
                &h.only
                    .iter()
                    .map(|tag| name_of(world, data, tag))
                    .collect::<Vec<_>>(),
            )
        };
        facts.push(t(
            "describe.building.mends",
            &[
                ("whom", &whom),
                ("rate", &lang::number(world, h.rate)),
                ("range", &lang::number(world, h.range)),
            ],
        ));
    }
    if let Some(span) = def.span {
        facts.push(t(
            "describe.building.crosses",
            &[("span", &lang::number(world, span))],
        ));
    }
    let hp = lang::number(world, def.hp);
    if def.rail {
        facts.push(lang::text(world, "describe.building.wagon_runs"));
        facts.push(t("describe.building.hp_piece", &[("hp", &hp)]));
    } else {
        facts.push(t("describe.hp", &[("hp", &hp)]));
    }
    if def.armor.melee != 0.0 || def.armor.pierce != 0.0 {
        facts.push(t(
            "describe.armour",
            &[
                ("melee", &lang::number(world, def.armor.melee)),
                ("pierce", &lang::number(world, def.armor.pierce)),
            ],
        ));
    }
    facts.push(t(
        "describe.building.builds",
        &[("time", &lang::number(world, def.build_time))],
    ));
    facts.join(" · ")
}

fn unit_facts(world: &World, data: &GameData, def: &UnitDef) -> Vec<String> {
    let t = |key: &str, args: &[(&str, &str)]| lang::text_with(world, key, args);
    let mut fight = Vec::new();
    if let Some(a) = &def.attack {
        let kind = lang::text(
            world,
            match a.kind {
                AttackKind::Melee => "describe.unit.melee",
                // Stones and iron shot from the siege engines, arrows from the rest.
                AttackKind::Pierce if def.tags.iter().any(|t| t == "siege") => "describe.unit.shot",
                AttackKind::Pierce => "describe.unit.arrows",
            },
        );
        let damage = lang::number(world, a.damage);
        fight.push(if a.range > 0.0 {
            t(
                "describe.unit.attack_ranged",
                &[
                    ("damage", &damage),
                    ("kind", &kind),
                    ("range", &lang::number(world, a.range)),
                ],
            )
        } else {
            t(
                "describe.unit.attack",
                &[("damage", &damage), ("kind", &kind)],
            )
        });
    }
    fight.push(t(
        "describe.armour",
        &[
            ("melee", &lang::number(world, def.armor.melee)),
            ("pierce", &lang::number(world, def.armor.pierce)),
        ],
    ));
    fight.push(t("describe.hp", &[("hp", &lang::number(world, def.hp))]));
    let speed = lang::number(world, def.speed);
    fight.push(t(
        if def.rails {
            "describe.unit.speed_rails"
        } else {
            "describe.unit.speed"
        },
        &[("speed", &speed)],
    ));
    let mut lines = vec![fight.join(" · ")];
    if let Some(haul) = def.haul {
        lines.push(t(
            "describe.unit.hauls",
            &[("n", &lang::number(world, haul))],
        ));
    }
    if let Some(a) = &def.attack {
        if !a.bonuses.is_empty() {
            let bonuses: Vec<String> = a
                .bonuses
                .iter()
                .map(|b| {
                    t(
                        "describe.unit.bonus",
                        &[
                            ("amount", &lang::number(world, b.amount)),
                            ("against", &name_of(world, data, &b.against)),
                        ],
                    )
                })
                .collect();
            lines.push(bonuses.join(", "));
        }
        // What a siege engine does besides.
        let mut siege = Vec::new();
        if let Some(b) = a.building_damage {
            siege.push(t(
                "describe.unit.on_buildings",
                &[("damage", &lang::number(world, b))],
            ));
        }
        if let Some(r) = a.area {
            siege.push(t(
                "describe.unit.area",
                &[("radius", &lang::number(world, r))],
            ));
        }
        if let Some(m) = a.min_range {
            siege.push(t(
                "describe.unit.min_range",
                &[("range", &lang::number(world, m))],
            ));
        }
        if let Some(s) = a.setup {
            siege.push(t(
                "describe.unit.setup",
                &[("time", &lang::number(world, s))],
            ));
        }
        if !siege.is_empty() {
            lines.push(siege.join(" · "));
        }
    }
    if let Some(h) = &def.heal {
        lines.push(t(
            "describe.unit.heals",
            &[
                ("rate", &lang::number(world, h.rate)),
                ("range", &lang::number(world, h.range)),
            ],
        ));
    }
    if let Some(time) = def.train_time {
        lines.push(t(
            "describe.unit.trains",
            &[("time", &lang::number(world, time))],
        ));
    }
    lines
}

/// "175 wood", "50 food, 20 gold", "free".
pub(super) fn price(world: &World, cost: Cost) -> String {
    let parts: Vec<String> = [
        (cost.food, Resource::Food),
        (cost.wood, Resource::Wood),
        (cost.gold, Resource::Gold),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, what)| {
        lang::text_with(
            world,
            "describe.amount",
            &[
                ("n", &lang::number(world, n)),
                ("what", &resource(world, what)),
            ],
        )
    })
    .collect();
    if parts.is_empty() {
        lang::text(world, "describe.free")
    } else {
        parts.join(", ")
    }
}

/// "food", in the player's language.
fn resource(world: &World, r: Resource) -> String {
    lang::text(
        world,
        match r {
            Resource::Food => "stock.food",
            Resource::Wood => "stock.wood",
            Resource::Gold => "stock.gold",
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A nation's bonuses read in words, from its data.
    fn world() -> World {
        let mut world = World::new();
        world.insert_resource(data());
        world
    }

    #[test]
    fn a_nation_is_described_from_its_bonuses() {
        let (world, data) = (World::new(), data());
        let mongols = nation(&world, &data, "mongol");
        assert_eq!(mongols[0], "Speed, raids and a base on the move.");
        assert!(
            mongols.contains(&"Starts with one more Scout".to_string()),
            "{mongols:?}"
        );
        assert!(
            mongols.contains(&"Cavalry: speed +15%".to_string()),
            "{mongols:?}"
        );
        assert!(
            mongols.contains(&"Ox Cart from the Tribal Age".to_string()),
            "{mongols:?}"
        );
        assert!(
            mongols.contains(&"Own soldier: Mangudai, from the Castle".to_string()),
            "{mongols:?}"
        );
        let england = nation(&world, &data, "england");
        assert!(
            england.contains(&"Extra at the start: 100 food".to_string()),
            "{england:?}"
        );
        assert!(
            england.contains(&"Farm: cost -15%".to_string()),
            "{england:?}"
        );
        assert!(
            england.contains(&"From the Kingdom Age: Archer: range +1".to_string()),
            "{england:?}"
        );
    }

    fn data() -> GameData {
        GameData::load(&crate::data::default_dir()).expect("repository data loads")
    }

    /// The playtest's complaint: "it only says House and 30 wood, not what it is for".
    #[test]
    fn a_house_says_what_it_gives() {
        let lines = building(&world(), &data(), "house");
        assert_eq!(lines[0], "House — 30 wood");
        assert!(lines.len() >= 3, "a description and its facts: {lines:?}");
        assert!(
            lines.last().unwrap().starts_with("+5 population"),
            "{lines:?}"
        );
    }

    #[test]
    fn a_mangonel_says_what_siege_it_does() {
        let lines = unit(&world(), &data(), "mangonel");
        assert!(
            lines.iter().any(|l| l.contains("strikes 1.5 m round")
                && l.contains("nothing nearer than 4 m")
                && l.contains("sets up")),
            "{lines:?}"
        );
        assert!(building(&world(), &data(), "stone_wall")
            .iter()
            .any(|l| l.contains("armour 6/10")));
    }

    #[test]
    fn a_militia_says_how_it_fights() {
        let lines = unit(&world(), &data(), "militia");
        assert!(
            lines.iter().any(|l| l.contains("against cavalry")),
            "{lines:?}"
        );
        assert!(
            lines.iter().any(|l| l.starts_with("trains in")),
            "{lines:?}"
        );
    }

    #[test]
    fn a_house_reads_in_turkish() {
        let mut world = world();
        world.insert_resource(lang::locale("tr"));
        let lines = building(&world, &data(), "house");
        assert_eq!(lines[0], "Ev — 30 odun");
        assert!(lines.last().unwrap().starts_with("+5 nüfus"), "{lines:?}");
        let mongols = nation(&world, &data(), "mongol");
        assert!(
            mongols.contains(&"Süvari: hız +%15".to_string()),
            "{mongols:?}"
        );
    }
}
