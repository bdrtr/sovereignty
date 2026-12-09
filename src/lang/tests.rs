use std::collections::{BTreeMap, BTreeSet};

use super::*;

/// A table's strings by their dotted keys.
fn flat(json: &str) -> BTreeMap<String, String> {
    fn walk(prefix: &str, value: &serde_json::Value, out: &mut BTreeMap<String, String>) {
        match value {
            serde_json::Value::Object(map) => {
                for (k, v) in map {
                    walk(
                        &if prefix.is_empty() {
                            k.clone()
                        } else {
                            format!("{prefix}.{k}")
                        },
                        v,
                        out,
                    );
                }
            }
            serde_json::Value::String(s) => {
                out.insert(prefix.to_string(), s.clone());
            }
            other => panic!("{prefix}: {other} is not a string"),
        }
    }
    let mut out = BTreeMap::new();
    walk(
        "",
        &serde_json::from_str(json).expect("a table is JSON"),
        &mut out,
    );
    out
}

/// A key without its plural form: `"villagers.one"` → `"villagers"`.
fn stem(key: &str) -> &str {
    ["zero", "one", "two", "few", "many", "other"]
        .iter()
        .find_map(|f| key.strip_suffix(&format!(".{f}")))
        .unwrap_or(key)
}

/// The `{name}`s in a string.
fn holes(s: &str) -> BTreeSet<&str> {
    s.split('{')
        .skip(1)
        .filter_map(|p| p.split_once('}').map(|(name, _)| name))
        .collect()
}

#[test]
fn every_string_is_in_both_languages_with_the_same_places_to_fill() {
    let (en, tr) = (flat(TABLES[0].1), flat(TABLES[1].1));
    // The names and descriptions of things are the data's in English, the table's in another.
    let data_s = |k: &str| k.starts_with("name.") || k.starts_with("desc.");
    let names = |t: &BTreeMap<String, String>| {
        t.keys()
            .filter(|k| !data_s(k))
            .map(|k| stem(k).to_string())
            .collect::<BTreeSet<_>>()
    };
    let (en_keys, tr_keys) = (names(&en), names(&tr));
    assert_eq!(
        en_keys.difference(&tr_keys).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "in English, not in Turkish"
    );
    assert_eq!(
        tr_keys.difference(&en_keys).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "in Turkish, not in English"
    );
    // The same placeholders, form by form against the English's `other` (or only) form.
    for (key, turkish) in tr.iter().filter(|(k, _)| !data_s(k)) {
        let english = en
            .get(key)
            .or_else(|| en.get(&format!("{}.other", stem(key))))
            .unwrap_or_else(|| panic!("{key} has no English"));
        assert_eq!(
            holes(turkish),
            holes(english),
            "{key}: \"{turkish}\" against \"{english}\""
        );
    }
    assert!(
        en.keys().all(|k| !data_s(k)),
        "English names and descriptions are the data's"
    );
}

#[test]
fn a_world_speaks_its_language_and_english_for_what_another_lacks() {
    let mut world = World::new();
    assert_eq!(
        text(&world, "player.you"),
        "You",
        "no language of its own: English"
    );
    world.insert_resource(locale("tr"));
    assert_eq!(text(&world, "player.you"), "Sen");
    assert_eq!(name(&world, Kind::Colour, "red", "Red"), "Kırmızı");
    assert_eq!(
        list(&world, &["a".into(), "b".into(), "c".into()]),
        "a, b ve c"
    );
    world.insert_resource(locale("de"));
    assert_eq!(
        text(&world, "player.you"),
        "You",
        "a language it does not speak: English"
    );
}

#[test]
fn everything_the_data_names_has_its_turkish_name() {
    let data =
        crate::data::GameData::load(&crate::data::default_dir()).expect("repository data loads");
    let tr = flat(TABLES[1].1);
    let mut wanted: Vec<(Kind, String)> = Vec::new();
    wanted.extend(data.units.keys().map(|id| (Kind::Unit, id.clone())));
    wanted.extend(data.buildings.keys().map(|id| (Kind::Building, id.clone())));
    wanted.extend(data.techs.keys().map(|id| (Kind::Tech, id.clone())));
    use crate::data::Age;
    wanted.extend(
        [
            Age::Tribal,
            Age::Kingdom,
            Age::Empire,
            Age::Sovereignty,
            Age::Industrial,
        ]
        .map(|a| (Kind::Age, format!("{a:?}").to_lowercase())),
    );
    wanted.extend(data.resources.keys().map(|id| (Kind::Node, id.clone())));
    wanted.extend(["food", "wood", "gold"].map(|id| (Kind::Resource, id.to_string())));
    wanted.extend(data.nations.keys().map(|id| (Kind::Nation, id.clone())));
    wanted.extend(data.maps.templates.keys().map(|id| (Kind::Map, id.clone())));
    wanted.extend(
        data.difficulty
            .levels
            .keys()
            .map(|id| (Kind::Level, id.clone())),
    );
    wanted.extend(
        data.palette
            .players
            .iter()
            .map(|p| (Kind::Colour, p.name.to_lowercase())),
    );
    // Every tag an effect or a bonus names, as `describe` says it.
    let mut tags: BTreeSet<String> = data
        .units
        .values()
        .flat_map(|u| u.tags.iter().cloned())
        .collect();
    tags.extend(data.buildings.values().flat_map(|b| b.tags.iter().cloned()));
    let things: BTreeSet<&String> = data
        .units
        .keys()
        .chain(data.buildings.keys())
        .chain(data.techs.keys())
        .collect();
    wanted.extend(
        tags.into_iter()
            .filter(|t| !things.contains(t))
            .map(|t| (Kind::Tag, t)),
    );
    let lacking: Vec<String> = wanted
        .iter()
        .map(|(k, id)| format!("name.{}.{id}", k.key()))
        .filter(|key| !tr.contains_key(key))
        .collect();
    assert_eq!(lacking, Vec::<String>::new(), "names with no Turkish");
    // And every one-line description.
    let mut described: Vec<String> = Vec::new();
    described.extend(
        data.units
            .iter()
            .filter(|(_, d)| d.description.is_some())
            .map(|(id, _)| format!("desc.unit.{id}")),
    );
    described.extend(
        data.buildings
            .iter()
            .filter(|(_, d)| d.description.is_some())
            .map(|(id, _)| format!("desc.building.{id}")),
    );
    described.extend(
        data.techs
            .iter()
            .filter(|(_, d)| d.description.is_some())
            .map(|(id, _)| format!("desc.tech.{id}")),
    );
    described.extend(
        data.nations
            .iter()
            .filter(|(_, d)| d.description.is_some())
            .map(|(id, _)| format!("desc.nation.{id}")),
    );
    let lacking: Vec<&String> = described
        .iter()
        .filter(|key| !tr.contains_key(*key))
        .collect();
    assert_eq!(
        lacking,
        Vec::<&String>::new(),
        "descriptions with no Turkish"
    );
    assert_eq!(
        described.len(),
        tr.keys().filter(|k| k.starts_with("desc.")).count(),
        "no Turkish for a description the data has not"
    );
}
