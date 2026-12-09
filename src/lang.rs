//! The player's language: everything the game says to them, in English or Turkish (the design
//! document's "Türkçe ve İngilizce", through the engine's `Locale`).
//!
//! - **The interface's words** are keyed strings in `assets/locale/<language>.json`, built into the
//!   game: [`text`], [`text_with`] (`{name}` placeholders) and [`count`] (a string that depends on
//!   a number: English has "1 villager" and "2 villagers", Turkish "1 köylü" and "2 köylü").
//! - **The names of things** — units, buildings, technologies, ages, nations, maps — are the
//!   data's own in English (`data/*.ron`, where they are balanced and checked); another language
//!   has them in its table under `name.<kind>.<id>` ([`name`]).
//!
//! The language in use is the world's [`Locale`] resource, English falling back for a string the
//! other does not have; the player's settings say which ([`follow`]: theirs, or the system's). A
//! world without one (a test, a headless run) speaks English. A string no
//! table has shows its key, where it is noticed, and is remembered: `--test` fails on one
//! ([`missing`]).

use std::sync::LazyLock;

use gizmo::prelude::*;

/// Each language the game speaks, with its table; English, the first, is the fallback.
const TABLES: [(&str, &str); 2] = [
    ("en", include_str!("../assets/locale/en.json")),
    ("tr", include_str!("../assets/locale/tr.json")),
];

/// The languages it speaks, by their codes.
pub const LANGUAGES: [&str; 2] = [TABLES[0].0, TABLES[1].0];

/// English, for a world with no language of its own.
static ENGLISH: LazyLock<Locale> = LazyLock::new(|| locale("en"));

/// The game's tables, `language` in use — English for one it does not speak.
pub fn locale(language: &str) -> Locale {
    let mut locale = Locale::new(TABLES[0].0);
    for (code, json) in TABLES {
        // Built in and checked by the tests: never refused, but said if so.
        if let Err(e) = locale.load_json(code, json) {
            tracing::error!(language = code, %e, "a language's table did not load");
        }
    }
    locale.set_fallback(TABLES[0].0);
    let language = if LANGUAGES.contains(&language) {
        language
    } else {
        TABLES[0].0
    };
    locale.set_language(language);
    locale
}

/// Speaks the language the player's settings ask for (`crate::prefs`), the system's if they ask
/// for none — from this frame, every word on screen being written each frame. A world without the
/// player's settings (a test, the bench) keeps the language it has.
pub fn follow(world: &mut World) {
    let Some(asked) = world
        .get_resource::<crate::prefs::Prefs>()
        .map(|p| p.language.clone())
    else {
        return;
    };
    let wanted: &str = match asked.as_deref() {
        Some(l) if LANGUAGES.contains(&l) => l,
        _ => system(),
    };
    let speaking = world
        .get_resource::<Locale>()
        .map(|l| l.language().to_string());
    if speaking.as_deref() == Some(wanted) {
        return;
    }
    tracing::info!(language = wanted, "the game speaks another language");
    if speaking.is_some() {
        if let Some(mut locale) = world.get_resource_mut::<Locale>() {
            locale.set_language(wanted);
        }
    } else {
        world.insert_resource(locale(wanted));
    }
}

/// The system's language, if the game speaks it; else English.
pub fn system() -> &'static str {
    let wanted = Locale::system_language();
    LANGUAGES
        .into_iter()
        .find(|l| wanted.as_deref() == Some(*l))
        .unwrap_or(LANGUAGES[0])
}

/// `f` under the world's language, or English.
fn with<R>(world: &World, f: impl FnOnce(&Locale) -> R) -> R {
    match world.get_resource::<Locale>() {
        Some(locale) => f(&locale),
        None => f(&ENGLISH),
    }
}

/// The string `key`.
pub fn text(world: &World, key: &str) -> String {
    with(world, |l| l.get(key).to_string())
}

/// The string `key`, each `{name}` in it filled from `args`.
pub fn text_with(world: &World, key: &str, args: &[(&str, &str)]) -> String {
    with(world, |l| l.format(key, args))
}

/// The string `key` for `n` of something, in the form the language asks for (`.one`, `.other`), its
/// `{n}` and `args` filled.
pub fn count(world: &World, key: &str, n: i64, args: &[(&str, &str)]) -> String {
    with(world, |l| l.format_count(key, n, args))
}

/// The kinds of thing the data names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Unit,
    Building,
    Tech,
    Age,
    /// What stands on the map to be gathered: a tree, a gold mine.
    Node,
    /// What is stocked: food, wood, gold.
    Resource,
    Nation,
    Map,
    Level,
    /// A player's colour, by its English name in lower case.
    Colour,
    /// What the data's tags name ("cavalry", "ship"), in lower case: what a bonus counts against.
    Tag,
}

impl Kind {
    fn key(self) -> &'static str {
        match self {
            Kind::Unit => "unit",
            Kind::Building => "building",
            Kind::Tech => "tech",
            Kind::Age => "age",
            Kind::Node => "node",
            Kind::Resource => "resource",
            Kind::Nation => "nation",
            Kind::Map => "map",
            Kind::Level => "level",
            Kind::Colour => "colour",
            Kind::Tag => "tag",
        }
    }
}

/// The name of the `kind` with `id`, whose English name (the data's) is `english`.
pub fn name(world: &World, kind: Kind, id: &str, english: &str) -> String {
    with(world, |l| named(l, kind, id, english))
}

/// An age's name: "Kingdom Age".
pub fn age(world: &World, age: crate::data::Age) -> String {
    name(
        world,
        Kind::Age,
        &format!("{age:?}").to_lowercase(),
        &format!("{age:?} Age"),
    )
}

/// The data's one-line description of the `kind` with `id`, whose English (the data's) is
/// `english`: another language has it under `desc.<kind>.<id>`.
pub fn described(world: &World, kind: Kind, id: &str, english: &str) -> String {
    with(world, |l| {
        translated(l, &format!("desc.{}.{id}", kind.key()), english)
    })
}

fn named(locale: &Locale, kind: Kind, id: &str, english: &str) -> String {
    translated(locale, &format!("name.{}.{id}", kind.key()), english)
}

/// `key` in a language other than English, or `english`.
fn translated(locale: &Locale, key: &str, english: &str) -> String {
    if locale.language() == LANGUAGES[0] {
        return english.to_string();
    }
    match locale.get(key) {
        found if found != key => found.to_string(),
        _ => english.to_string(),
    }
}

/// `s` with its first letter a capital, the Turkish way for `i` and `ı` ("ip" → "İp").
pub fn capital(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some('i') => std::iter::once('İ').chain(chars).collect(),
        Some('ı') => std::iter::once('I').chain(chars).collect(),
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// `x` with the language's decimal mark: "0.5" in English, "0,5" in Turkish.
pub fn number(world: &World, x: impl std::fmt::Display) -> String {
    let written = x.to_string();
    match text(world, "number.decimal") {
        mark if mark == "." => written,
        mark => written.replace('.', &mark),
    }
}

/// `n` with its thousands marked: "6,000" in English, "6.000" in Turkish.
pub fn thousands(world: &World, n: u64) -> String {
    let digits = n.to_string();
    let mark = text(world, "number.thousands");
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(&mark);
        }
        out.push(c);
    }
    out
}

/// `items` as a list in words: "a", "a and b", "a, b and c".
pub fn list(world: &World, items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => text_with(
            world,
            "list.and",
            &[("rest", &rest.join(", ")), ("last", last)],
        ),
    }
}

/// Every key asked for that no table had, in the world's language or in English.
pub fn missing(world: &World) -> Vec<String> {
    let mut keys = with(world, Locale::missing);
    keys.extend(ENGLISH.missing());
    keys.sort();
    keys.dedup();
    keys
}

#[cfg(test)]
mod tests;
