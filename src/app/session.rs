//! A run of the window, and the matches played in it (roadmap, phase 7: "Ana menü"). What the
//! window's world holds when its first match starts — the models, the HUD's faces and icons, the
//! player's settings and language, the settings menu, the engine's and its plugins' own resources
//! and entities — is the run's; whatever comes after is the match's: its simulation, its views and
//! camera, its HUD, its computer players, the sound that heard it. Going back to the main menu
//! takes all of that away ([`end_match`]), so the next match starts on a world as the first one
//! did.
//!
//! The run is what the world holds when the first match is about to start ([`begin`]); for a match
//! started with the scene, before the engine has put in all of its own, also what the engine adds
//! between the scene's setup ([`built`]) and the first frame ([`settle`]): its asset manager, its
//! debug lines, the host's resources. Resources are told apart by type, so one of the run's
//! replaced in a match (the player's settings, put back whole when changed) is still the run's.

use std::any::TypeId;
use std::collections::BTreeSet;

use gizmo::prelude::*;

use crate::hud;
use crate::sim::MapChoice;

/// What the run holds (a resource, put in by [`begin`]), and what a new match is set up with.
pub(super) struct Run {
    resources: BTreeSet<TypeId>,
    entities: BTreeSet<Entity>,
    /// What the world held when the scene's setup was done, until the first frame adds what the
    /// engine put in after it.
    built: Option<(BTreeSet<TypeId>, BTreeSet<Entity>)>,
    /// The HUD's faces, for the menu and every match's HUD.
    pub(super) fonts: hud::Fonts,
    /// The map the match settings first offer.
    pub(super) map: MapChoice,
}

/// A match is about to start: the first time, what the world holds now is the run's, its menu to
/// be shown again in `fonts` with the match settings' map first picked as `map`. Later calls
/// change nothing.
pub(super) fn begin(world: &mut World, fonts: hud::Fonts, map: &MapChoice) {
    if world.get_resource::<Run>().is_some() {
        return;
    }
    let resources = resource_types(world);
    let entities = world.iter_alive_entities().into_iter().collect();
    world.insert_resource(Run {
        resources,
        entities,
        built: None,
        fonts,
        map: map.clone(),
    });
}

/// The scene's setup is done: if a match was started in it, what the engine adds from here to the
/// first frame is the run's too.
pub(super) fn built(world: &mut World) {
    let now = (
        resource_types(world),
        world.iter_alive_entities().into_iter().collect(),
    );
    if let Some(mut run) = world.get_resource_mut::<Run>() {
        run.built = Some(now);
    }
}

/// At the first frame: what appeared since the scene's setup was done is the run's.
pub(super) fn settle(world: &mut World) {
    if !world
        .get_resource::<Run>()
        .is_some_and(|r| r.built.is_some())
    {
        return;
    }
    let (types, entities) = (resource_types(world), world.iter_alive_entities());
    let Some(mut run) = world.get_resource_mut::<Run>() else {
        return;
    };
    let Some((built_types, built_entities)) = run.built.take() else {
        return;
    };
    let added: Vec<TypeId> = types
        .into_iter()
        .filter(|t| !built_types.contains(t))
        .collect();
    let spawned: Vec<Entity> = entities
        .into_iter()
        .filter(|e| !built_entities.contains(e))
        .collect();
    run.resources.extend(added);
    run.entities.extend(spawned);
}

/// Takes the match off the world: every resource and entity that is not the run's. The run's
/// stay as they are.
pub(super) fn end_match(world: &mut World) {
    let Some(run) = world.remove_resource::<Run>() else {
        tracing::warn!("a match was to be taken off the world, but no run was begun: it stays");
        return;
    };
    let mut gone = 0;
    for e in world.iter_alive_entities() {
        if !run.entities.contains(&e) {
            if let Some(e) = world.live(e) {
                world.despawn(e);
                gone += 1;
            }
        }
    }
    let mut aside = World::new();
    let resources = world
        .move_resources_to(&mut aside, |t| !run.resources.contains(&t))
        .len();
    drop(aside);
    world.insert_resource(run);
    tracing::info!(
        resources,
        entities = gone,
        "the match was taken off the world"
    );
}

/// The types of the resources `world` holds (the engine has no list of them: they are moved to
/// a world aside and back, which leaves them as they were).
fn resource_types(world: &mut World) -> BTreeSet<TypeId> {
    let mut aside = World::new();
    let types = world.move_resources_to(&mut aside, |_| true);
    aside.move_resources_to(world, |_| true);
    types.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lasting(u32);
    struct OfTheMatch;

    #[test]
    fn a_match_taken_off_leaves_the_runs_resources_and_entities_as_they_were() {
        let mut world = World::new();
        world.insert_resource(Lasting(1));
        let kept = world.spawn_bundle((Transform::new(Vec3::ZERO),));
        begin(
            &mut world,
            hud::Fonts::NONE,
            &MapChoice::Test("duel".into()),
        );
        // The match: a resource of its own, one of the run's changed, entities of its own.
        world.insert_resource(OfTheMatch);
        world.insert_resource(Lasting(2));
        let spawned: Vec<Entity> = (0..3)
            .map(|i| world.spawn_bundle((Transform::new(Vec3::splat(i as f32)),)))
            .collect();
        end_match(&mut world);
        assert!(
            world.get_resource::<OfTheMatch>().is_none(),
            "the match's resource is gone"
        );
        assert_eq!(
            world.get_resource::<Lasting>().map(|l| l.0),
            Some(2),
            "the run's stays, as the match left it"
        );
        assert!(world.live(kept).is_some(), "the run's entity stays");
        assert!(
            spawned.iter().all(|&e| world.live(e).is_none()),
            "the match's entities are gone"
        );
        assert!(
            world.get_resource::<Run>().is_some(),
            "the run goes on, for the next match"
        );
        // And again, for a second match.
        world.insert_resource(OfTheMatch);
        end_match(&mut world);
        assert!(world.get_resource::<OfTheMatch>().is_none());
    }

    #[test]
    fn what_appears_between_the_setup_and_the_first_frame_is_the_runs() {
        let mut world = World::new();
        begin(
            &mut world,
            hud::Fonts::NONE,
            &MapChoice::Test("duel".into()),
        );
        world.insert_resource(OfTheMatch);
        built(&mut world);
        // The engine's, after the game's setup.
        world.insert_resource(Lasting(7));
        let engine = world.spawn_bundle((Transform::new(Vec3::ZERO),));
        settle(&mut world);
        end_match(&mut world);
        assert!(
            world.get_resource::<OfTheMatch>().is_none(),
            "what the setup started is the match's"
        );
        assert!(
            world.get_resource::<Lasting>().is_some() && world.live(engine).is_some(),
            "the engine's is the run's"
        );
    }
}
