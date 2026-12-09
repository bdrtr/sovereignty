//! Nations (design document, section 6): what a player's nation gives them at the start and as
//! they advance, and what is theirs alone.
//!
//! A nation's bonuses are effects, as a technology's are ([`super::modifiers::apply`]): its
//! `bonuses` hold from the start, its `age_bonuses` from the age each names. Its unique unit, super
//! unit and unique building are offered to its players alone, and a building of everyone's it
//! `replaces` is not offered to them — its own stands in its place ([`opens`]).

use gizmo::prelude::*;

use super::{Nations, PlayerId};
use crate::data::{Age, Cost, GameData, NationDef};

/// The nation `player` plays, from the data; `None` for a player with none (a test's world).
fn of(world: &World, player: PlayerId) -> Option<NationDef> {
    let id = world.get_resource::<Nations>()?.0.get(&player)?.clone();
    world.get_resource::<GameData>()?.nations.get(&id).cloned()
}

/// What `player`'s nation has instead of `common`, if anything (the Ottomans' külliye for the
/// temple).
pub fn stands_in(world: &World, player: PlayerId, common: &str) -> Option<String> {
    of(world, player)?.replaces.get(common).cloned()
}

/// How `player`'s nation packs its buildings up, if it does (the Mongols).
pub fn packs(world: &World, player: PlayerId) -> Option<crate::data::Packing> {
    of(world, player)?.packs
}

/// What a player of `nation` starts with: the match's stock and the nation's bonus.
pub(super) fn starting_stock(start: Cost, nation: &NationDef) -> Cost {
    let more = nation.starting_bonus;
    Cost {
        food: start.food + more.food,
        wood: start.wood + more.wood,
        gold: start.gold + more.gold,
    }
}

/// `player`'s nation's bonuses that hold from the start take hold — before anything of theirs is
/// spawned, which then reads them.
pub(super) fn start(world: &mut World, player: PlayerId) {
    let Some(nation) = of(world, player) else {
        return;
    };
    for effect in &nation.bonuses {
        super::modifiers::apply(world, player, effect);
    }
    if let Some(b) = nation.age_bonuses.iter().find(|b| b.age == Age::Tribal) {
        for effect in &b.effects {
            super::modifiers::apply(world, player, effect);
        }
    }
    tracing::debug!(player = player.0, nation = %nation.id, bonuses = nation.bonuses.len(), "nation's bonuses applied");
}

/// `player` is in `age` now: their nation's bonuses from that age take hold.
pub(super) fn reach(world: &mut World, player: PlayerId, age: Age) {
    let Some(nation) = of(world, player) else {
        return;
    };
    for b in nation.age_bonuses.iter().filter(|b| b.age == age) {
        for effect in &b.effects {
            super::modifiers::apply(world, player, effect);
        }
    }
}

/// The age from which `player` may have `id` — a unit, a building or a technology: its own age,
/// or an earlier one where something opened it for them. `None` where it is never theirs: another
/// nation's own, a building their nation replaces with its own, or not in the data.
pub fn opens(world: &World, player: PlayerId, id: &str) -> Option<Age> {
    let data = world.get_resource::<GameData>()?;
    let age = data
        .unit(id)
        .map(|u| u.age)
        .or_else(|| data.buildings.get(id).map(|b| b.age))
        .or_else(|| data.techs.get(id).map(|t| t.age))?;
    let mine = of(world, player);
    let someone_elses = data
        .nations
        .values()
        .filter(|n| mine.as_ref().is_none_or(|m| m.id != n.id))
        .any(|n| n.own_things().any(|t| t == id));
    let replaced = mine.as_ref().is_some_and(|m| m.replaces.contains_key(id));
    if someone_elses || replaced {
        return None;
    }
    let earlier = world
        .get_resource::<super::Modifiers>()
        .and_then(|m| m.opened(player, id));
    Some(earlier.map_or(age, |e| e.min(age)))
}

/// Whether `player` may have `id` now: it opens for them at their age or before, and a unit that
/// requires a technology has it.
pub fn open_now(world: &World, player: PlayerId, id: &str) -> bool {
    opens(world, player, id).is_some_and(|age| age <= super::age::of(world, player))
        && has_required(world, player, id)
}

/// Whether `player` has the technology unit `id` requires, or it requires none.
pub fn has_required(world: &World, player: PlayerId, id: &str) -> bool {
    let Some(data) = world.get_resource::<GameData>() else {
        return true;
    };
    data.unit(id)
        .and_then(|u| u.requires.as_ref())
        .is_none_or(|t| {
            world
                .get_resource::<super::tech::Researched>()
                .is_some_and(|r| r.has(player, t))
        })
}
