//! A haul line given in two picks (roadmap, phase 6: the "Line" button and two stores). The mouse
//! has its own way — a right click on the store to load at, Shift + right click on the one to
//! unload at (design document, section 9) — but a touch screen has no Shift. So the command grid's
//! Line button arms `gizmo::rts`'s next click or tap: the first store picked is where the selected
//! carriers load, the second where they unload, and that is one [`CommandKind::Haul`]. A pick on
//! anything else, or the same store twice, waits for a store; the cancel key, or the HUD's Cancel,
//! gives up.

use gizmo::prelude::*;
use gizmo::rts::ArmedCommand;

use crate::sim::{CommandKind, Construction, SimBuilding, SimId, SimIndex};
use crate::view::Viewer;

/// The armed command picking the store the carriers load at.
pub const LOAD: u32 = 1;
/// The armed command picking the store they unload at.
pub const UNLOAD: u32 = 2;

/// The line being given (a resource): the store picked first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineDraft {
    pub from: Option<SimId>,
}

/// Arms the next pick for the store to load at.
pub fn start(world: &mut World) {
    world.insert_resource(ArmedCommand(Some(LOAD)));
    world.insert_resource(LineDraft::default());
    tracing::debug!("haul line: pick the store to load at");
}

/// Gives the line up.
pub fn cancel(world: &mut World) {
    if stage(world).is_some() {
        world.insert_resource(ArmedCommand(None));
    }
    world.remove_resource::<LineDraft>();
}

/// Which store a line being given waits for: [`LOAD`] or [`UNLOAD`]; `None` when none is.
pub fn stage(world: &World) -> Option<u32> {
    world
        .get_resource::<ArmedCommand>()
        .and_then(|a| a.0)
        .filter(|c| *c == LOAD || *c == UNLOAD)
}

/// Whether `code`, an armed command's, is one of the line's.
pub fn is_line(code: u32) -> bool {
    code == LOAD || code == UNLOAD
}

/// A pick of `picked` (a building's id, or nothing that is one) for the line's `code` step, with
/// `units` selected. The second store makes the line: its command. Until then the next pick is
/// armed again — the same step after a pick that was not a store, the next one after the first.
pub fn pick(
    world: &mut World,
    code: u32,
    units: Vec<SimId>,
    picked: Option<SimId>,
) -> Option<CommandKind> {
    let store = picked.filter(|&id| is_store(world, id));
    let from = world.get_resource::<LineDraft>().and_then(|d| d.from);
    let (next, out) = match (code, store) {
        (LOAD, Some(store)) => {
            world.insert_resource(LineDraft { from: Some(store) });
            (Some(UNLOAD), None)
        }
        (UNLOAD, Some(store)) => match from.filter(|&f| f != store) {
            Some(from) => (
                None,
                Some(CommandKind::Haul {
                    units,
                    from,
                    to: Some(store),
                }),
            ),
            None => (Some(UNLOAD), None),
        },
        (code, _) => (Some(code), None),
    };
    tracing::debug!(
        code,
        store = store.map(|s| s.0),
        done = out.is_some(),
        "haul line pick"
    );
    world.insert_resource(ArmedCommand(next));
    if next.is_none() {
        world.remove_resource::<LineDraft>();
    }
    out
}

/// Whether `id` is one of the viewer's finished buildings that takes goods in.
fn is_store(world: &World, id: SimId) -> bool {
    let Some(e) = world.get_resource::<SimIndex>().and_then(|i| i.entity(id)) else {
        return false;
    };
    let viewer = world.get_resource::<Viewer>().map(|v| v.player);
    world.query::<&Construction>().get(e).is_none()
        && world
            .query::<&SimBuilding>()
            .get(e)
            .is_some_and(|b| Some(b.owner) == viewer && !b.accepts.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{self, PlayerId, Scenario};

    const ME: PlayerId = PlayerId(0);

    /// A started duel for the viewer, with two camps of theirs and one ox cart.
    fn duel() -> (World, Vec<SimId>, SimId, SimId) {
        let mut world = World::new();
        let data = crate::data::GameData::load(&crate::data::default_dir())
            .expect("repository data loads");
        let scenario = Scenario::test_duel();
        sim::setup(&mut world, data, &scenario).expect("the duel sets up");
        world.insert_resource(Viewer { player: ME });
        let base = scenario
            .players
            .iter()
            .find(|p| p.player == ME)
            .expect("the viewer plays")
            .base;
        let camp =
            sim::raise_for_test(&mut world, "lumber_camp", ME, base + Vec2::new(-20.0, 16.0));
        let mine = sim::raise_for_test(&mut world, "mining_camp", ME, base + Vec2::new(20.0, 16.0));
        let cart = sim::spawn_for_test(&mut world, "ox_cart", ME, base + Vec2::new(0.0, 14.0));
        (world, vec![cart], camp, mine)
    }

    #[test]
    fn two_stores_picked_make_one_line_and_anything_else_waits() {
        let (mut world, units, camp, mine) = duel();
        start(&mut world);
        assert_eq!(stage(&world), Some(LOAD));
        // Nothing that is a store: still waiting for the first.
        assert_eq!(pick(&mut world, LOAD, units.clone(), None), None);
        assert_eq!(
            pick(&mut world, LOAD, units.clone(), Some(units[0])),
            None,
            "a cart is no store"
        );
        assert_eq!(stage(&world), Some(LOAD));
        assert_eq!(pick(&mut world, LOAD, units.clone(), Some(camp)), None);
        assert_eq!(stage(&world), Some(UNLOAD));
        // The same store again is no line.
        assert_eq!(pick(&mut world, UNLOAD, units.clone(), Some(camp)), None);
        assert_eq!(stage(&world), Some(UNLOAD));
        assert_eq!(
            pick(&mut world, UNLOAD, units.clone(), Some(mine)),
            Some(CommandKind::Haul {
                units,
                from: camp,
                to: Some(mine)
            })
        );
        assert_eq!(
            (stage(&world), world.get_resource::<LineDraft>().is_some()),
            (None, false),
            "done"
        );
    }

    #[test]
    fn cancel_gives_the_line_up() {
        let (mut world, units, camp, _) = duel();
        start(&mut world);
        pick(&mut world, LOAD, units, Some(camp));
        cancel(&mut world);
        assert_eq!(
            (stage(&world), world.get_resource::<LineDraft>().is_some()),
            (None, false)
        );
    }
}
