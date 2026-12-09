//! Winning and losing (design document, section 8, "Kazanma koşulları").

use gizmo::prelude::*;

use super::sovereignty::Sovereignty;
use super::*;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
    world
}

fn outcome(world: &World) -> Outcome {
    world.get_resource::<Outcome>().unwrap().clone()
}

fn despawn_all(world: &mut World, which: impl Fn(&World, Entity) -> bool) {
    let all: Vec<Entity> = world
        .get_resource::<SimIndex>()
        .unwrap()
        .iter()
        .map(|(_, e)| e)
        .collect();
    for e in all {
        if which(world, e) {
            world.despawn(e);
        }
    }
}

#[test]
fn conquest_takes_every_town_center_and_every_soldier() {
    let mut world = duel();
    // Their town center gone: their scout still stands.
    despawn_all(&mut world, |w, e| {
        w.query::<&building::SimBuilding>()
            .get(e)
            .is_some_and(|b| b.owner == THEM && b.kind == building::TOWN_CENTER)
    });
    step(&mut world);
    assert!(
        outcome(&world).defeated.is_empty(),
        "a soldier keeps them in"
    );
    // Their soldiers too: villagers do not count.
    let soldier = |w: &World, e: Entity| {
        let data = w.get_resource::<GameData>().unwrap();
        w.query::<&SimUnit>().get(e).is_some_and(|u| {
            u.owner == THEM
                && data.units[&u.kind].attack.is_some()
                && !data.units[&u.kind].tags.iter().any(|t| t == "villager")
        })
    };
    despawn_all(&mut world, soldier);
    step(&mut world);
    let o = outcome(&world);
    assert!(o.defeated.contains(&THEM));
    assert_eq!((o.winner, o.how), (Some(ME), Some(Victory::Conquest)));
}

#[test]
fn the_first_to_the_target_wins_on_sovereignty() {
    let mut world = duel();
    let target = f64::from(
        world
            .get_resource::<GameData>()
            .unwrap()
            .rules
            .sovereignty
            .target,
    );
    world
        .get_resource_mut::<Sovereignty>()
        .unwrap()
        .0
        .insert(THEM, target - 0.01);
    step(&mut world);
    assert_eq!(outcome(&world).winner, None);
    // Half a point a second from the start region: a twentieth of it a step.
    for _ in 0..2 {
        step(&mut world);
    }
    let o = outcome(&world);
    assert_eq!((o.winner, o.how), (Some(THEM), Some(Victory::Sovereignty)));
    // Over: nothing changes it again.
    world
        .get_resource_mut::<Sovereignty>()
        .unwrap()
        .0
        .insert(ME, target + 3000.0);
    step(&mut world);
    assert_eq!(outcome(&world).winner, Some(THEM));
}

#[test]
fn a_wonder_standing_five_minutes_wins_and_everyone_is_told() {
    let mut world = duel();
    let def = world.get_resource::<GameData>().unwrap().buildings["wonder"].clone();
    let (_, wonder) =
        building::spawn(&mut world, &def, ME, Vec3::new(0.0, 0.0, 20.0)).expect("open ground");
    step(&mut world);
    assert_eq!(
        world
            .get_resource::<Notices>()
            .unwrap()
            .latest(THEM)
            .map(|n| n.kind),
        Some(NoticeKind::WonderStanding { who: ME })
    );
    let hold = world
        .get_resource::<GameData>()
        .unwrap()
        .rules
        .victory
        .wonder_hold;
    let now = world.get_resource::<SimClock>().unwrap().step;
    assert_eq!(
        outcome(&world).wonder_countdown(now, hold),
        Some((ME, (hold as u64) * u64::from(HZ) - 1))
    );
    // Pulled down at four minutes: the count is gone, and a new one starts over.
    for _ in 0..240 * HZ {
        step(&mut world);
    }
    world.despawn(wonder);
    step(&mut world);
    assert!(outcome(&world).wonders.is_empty());
    // Elsewhere: a despawned building leaves its ground marked in a test.
    building::spawn(&mut world, &def, ME, Vec3::new(0.0, 0.0, -20.0)).expect("open ground");
    for _ in 0..(hold as u32) * HZ {
        step(&mut world);
    }
    assert_eq!(outcome(&world).winner, None, "not before five minutes");
    step(&mut world);
    let o = outcome(&world);
    assert_eq!((o.winner, o.how), (Some(ME), Some(Victory::Wonder)));
}

#[test]
fn a_wonder_going_up_counts_nothing() {
    let mut world = duel();
    let def = world.get_resource::<GameData>().unwrap().buildings["wonder"].clone();
    let (_, wonder) =
        building::spawn(&mut world, &def, ME, Vec3::new(0.0, 0.0, 20.0)).expect("open ground");
    world.add_component(
        wonder,
        construction::Construction {
            work_done: 0,
            work_total: 100,
        },
    );
    step(&mut world);
    assert!(outcome(&world).wonders.is_empty());
}

#[test]
fn a_player_who_surrenders_is_defeated_at_once_and_everyone_is_told() {
    let mut world = duel();
    let step_now = world.get_resource::<SimClock>().unwrap().step;
    world
        .get_resource_mut::<CommandQueue>()
        .unwrap()
        .push(Command {
            player: THEM,
            step: step_now,
            kind: CommandKind::Surrender,
        });
    step(&mut world);
    let o = outcome(&world);
    assert!(o.defeated.contains(&THEM) && o.surrendered.contains(&THEM));
    assert_eq!((o.winner, o.how), (Some(ME), Some(Victory::Surrender)));
    assert_eq!(
        world
            .get_resource::<Notices>()
            .unwrap()
            .latest(ME)
            .map(|n| n.kind),
        Some(NoticeKind::Surrendered { who: THEM })
    );
}

#[test]
fn three_quarters_of_the_target_warns_everyone_once_and_shows_the_town_center_a_minute() {
    let mut world = duel();
    let rules = world
        .get_resource::<GameData>()
        .unwrap()
        .rules
        .sovereignty
        .clone();
    let near = f64::from(rules.target) * f64::from(rules.warn_at);
    world
        .get_resource_mut::<Sovereignty>()
        .unwrap()
        .0
        .insert(ME, near - 0.01);
    step(&mut world);
    assert!(outcome(&world).revealed.is_empty());
    step(&mut world);
    let now = world.get_resource::<SimClock>().unwrap().step;
    // Revealed from the step it got there, a minute on.
    let until = outcome(&world).revealed[&ME];
    assert_eq!(until, now - 1 + (rules.reveal as u64) * u64::from(HZ));
    assert_eq!(
        world
            .get_resource::<Notices>()
            .unwrap()
            .latest(THEM)
            .map(|n| n.kind),
        Some(NoticeKind::NearSovereignty { who: ME })
    );
    // Once: not again the next step.
    let told = world
        .get_resource::<Notices>()
        .unwrap()
        .latest(THEM)
        .unwrap()
        .step;
    step(&mut world);
    assert_eq!(outcome(&world).revealed[&ME], until);
    assert_eq!(
        world
            .get_resource::<Notices>()
            .unwrap()
            .latest(THEM)
            .unwrap()
            .step,
        told
    );
}

#[test]
fn one_left_with_a_region_while_another_holds_more_trains_a_fifth_faster() {
    let world = duel();
    assert_eq!(
        victory::resistance(&world, ME),
        1.0,
        "one each at the start"
    );
    {
        let mut regions = world.get_resource_mut::<region::Regions>().unwrap();
        let r = regions.list.iter_mut().find(|r| r.owner.is_none()).unwrap();
        r.owner = Some(THEM);
    }
    assert!((victory::resistance(&world, ME) - 1.2).abs() < 1e-6);
    assert_eq!(victory::resistance(&world, THEM), 1.0);
    let base = production::job_steps(&world, THEM, &production::Job::Unit("militia".into()));
    let faster = production::job_steps(&world, ME, &production::Job::Unit("militia".into()));
    assert_eq!(faster, (base as f64 / 1.2).round() as u64);
}
