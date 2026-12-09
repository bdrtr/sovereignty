//! A match recorded and watched again (`sim::replay`): the same match to the last bit, the
//! watcher's own orders not taken, and a replay that plays differently stopped where it does.

use gizmo::prelude::*;

use super::replay::{self, MatchReplay, CHECK_EVERY};
use super::resource::SimResource;
use super::*;

const PLAYERS: [PlayerId; 2] = [PlayerId(0), PlayerId(1)];
/// Two and a half minutes.
const STEPS: u64 = 150 * HZ as u64;

fn data() -> GameData {
    GameData::load(&crate::data::default_dir()).expect("repository data loads")
}

fn order(world: &mut World, player: PlayerId, kind: CommandKind) {
    let step = world.get_resource::<SimClock>().unwrap().step;
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command { player, step, kind });
}

/// `player`'s units of `kind`, by id.
fn units(world: &World, player: PlayerId, kind: &str) -> Vec<SimId> {
    let mut ids: Vec<SimId> = world
        .query::<&SimUnit>()
        .iter()
        .filter(|u| u.owner == player && u.kind == kind)
        .map(|u| u.id)
        .collect();
    ids.sort();
    ids
}

fn town_center(world: &World, player: PlayerId) -> Option<SimId> {
    world
        .query::<&SimBuilding>()
        .iter()
        .find(|b| b.owner == player && b.kind == TOWN_CENTER)
        .map(|b| b.id)
}

/// The node of `resource` nearest `player`'s base.
fn nearest(world: &World, player: PlayerId, resource: crate::data::Resource) -> Option<SimId> {
    let base = Scenario::test_duel().players[player.0 as usize].base;
    let index = world.get_resource::<SimIndex>()?;
    let transforms = world.query::<&Transform>();
    let nodes = world.query::<&SimResource>();
    nodes
        .iter()
        .filter(|n| n.resource == resource && !n.afloat && n.farm.is_none())
        .filter_map(|n| {
            index
                .entity(n.id)
                .and_then(|e| transforms.get(e))
                .map(|t| (n.id, Vec2::new(t.position.x, t.position.z).distance(base)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// A played match's orders: villagers to work, more of them trained, the scouts sent about, and
/// the second player's army at the first's town center.
fn orders(world: &mut World) {
    let step = world.get_resource::<SimClock>().unwrap().step;
    for (k, &player) in PLAYERS.iter().enumerate() {
        let villagers = units(world, player, "villager");
        if step.is_multiple_of(20 * u64::from(HZ)) {
            let resource = [
                crate::data::Resource::Food,
                crate::data::Resource::Wood,
                crate::data::Resource::Gold,
            ][(step / (20 * u64::from(HZ))) as usize % 3];
            if let (Some(node), false) = (nearest(world, player, resource), villagers.is_empty()) {
                order(
                    world,
                    player,
                    CommandKind::Gather {
                        units: villagers.clone(),
                        node,
                    },
                );
            }
            if let Some(tc) = town_center(world, player) {
                order(
                    world,
                    player,
                    CommandKind::Train {
                        building: tc,
                        unit: "villager".into(),
                    },
                );
            }
        }
        if step % (7 * u64::from(HZ)) == k as u64 {
            let scouts = units(world, player, "scout");
            let to = Vec2::new(
                ((step * 37) % 120) as f32 - 60.0,
                ((step * 53) % 120) as f32 - 60.0,
            );
            if !scouts.is_empty() {
                order(world, player, CommandKind::Move { units: scouts, to });
            }
        }
    }
    if step == 100 * u64::from(HZ) {
        if let Some(target) = town_center(world, PLAYERS[0]) {
            let army: Vec<SimId> = units(world, PLAYERS[1], "scout")
                .into_iter()
                .chain(units(world, PLAYERS[1], "villager").into_iter().take(2))
                .collect();
            order(
                world,
                PLAYERS[1],
                CommandKind::Attack {
                    units: army,
                    target,
                },
            );
        }
    }
}

/// The match played and recorded: its replay and its end's state hash.
fn recorded() -> (MatchReplay, u64) {
    let mut world = World::new();
    let scenario = Scenario::test_duel();
    setup(&mut world, data(), &scenario).expect("the duel sets up");
    replay::record(&mut world, &scenario, PLAYERS[0]);
    for _ in 0..STEPS {
        orders(&mut world);
        step(&mut world);
    }
    (
        replay::finish(&mut world).expect("the match was recorded"),
        state_hash(&world),
    )
}

/// `replay` watched to its end, the watcher pressing orders all the while: the world.
fn watched(replay: MatchReplay) -> World {
    let mut world = World::new();
    replay::watch(&mut world, data(), replay).expect("the replay sets up");
    while replay::steps_left(&world).is_some_and(|left| left > 0) {
        orders(&mut world);
        step(&mut world);
    }
    world
}

#[test]
fn a_match_watched_again_is_the_same_match_to_the_last_bit_whatever_the_watcher_presses() {
    let (replay, end) = recorded();
    assert_eq!(replay.last_step, STEPS);
    assert_eq!(replay.checkpoints.len() as u64, STEPS / CHECK_EVERY);
    assert!(
        replay.commands.len() > 40,
        "{} orders",
        replay.commands.len()
    );
    assert_eq!(replay.header.viewer, PLAYERS[0]);
    let commands = replay.commands.len();
    let world = watched(replay);
    let watching = world.get_resource::<replay::Watching>().unwrap();
    assert_eq!(watching.diverged(), None);
    assert_eq!(state_hash(&world), end);
    // Only the replay's orders were applied: the watcher's were not taken.
    assert_eq!(
        world.get_resource::<CommandQueue>().unwrap().log.len(),
        commands
    );
}

#[test]
fn a_replay_kept_as_text_is_read_back_the_same() {
    let (replay, _) = recorded();
    let text = replay::to_text(&replay).unwrap();
    assert_eq!(replay::from_text(&text).unwrap(), replay);
}

#[test]
fn a_replay_changed_by_one_order_stops_at_the_first_checkpoint_after_it() {
    let (mut replay, _) = recorded();
    let i = replay
        .commands
        .iter()
        .position(|c| {
            c.step > 30 * u64::from(HZ) && matches!(c.command.kind, CommandKind::Move { .. })
        })
        .expect("a scout sent");
    let at = replay.commands[i].step;
    if let CommandKind::Move { to, .. } = &mut replay.commands[i].command.kind {
        to.x += 4.0;
    }
    let world = watched(replay);
    let wrong = world
        .get_resource::<replay::Watching>()
        .unwrap()
        .diverged()
        .expect("it went another way");
    assert!(
        wrong.step > at && wrong.step <= at.div_ceil(CHECK_EVERY) * CHECK_EVERY + CHECK_EVERY,
        "changed at {at}, caught at {}",
        wrong.step
    );
    assert_eq!(replay::steps_left(&world), Some(0), "it stopped");
}

#[test]
fn a_data_file_reloaded_mid_match_gives_the_recording_up() {
    let mut world = World::new();
    let scenario = Scenario::test_duel();
    setup(&mut world, data(), &scenario).unwrap();
    replay::record(&mut world, &scenario, PLAYERS[0]);
    step(&mut world);
    assert!(replay::recorded(&world).is_some());
    replay::abandon(&mut world, "a data file was reloaded");
    assert!(replay::finish(&mut world).is_none());
}
