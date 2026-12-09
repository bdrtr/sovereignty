//! The nations' own technologies (design document, section 6, the table approved on 2026-12-03):
//! each researched at the castle by its nation's players alone, from its age, and what each does.

use gizmo::prelude::*;

use super::*;
use crate::data::{Age, Cost, Resource};

const ME: PlayerId = PlayerId(0);

/// The test duel, its raids off, the first player playing `nation`.
fn duel_as(nation: &str) -> World {
    let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
    data.rules.waves.clear();
    let mut scenario = Scenario::test_duel();
    scenario.players[0].nation = nation.into();
    let mut world = World::new();
    setup(&mut world, data, &scenario).expect("the test duel sets up");
    world
}

fn data(world: &World) -> GameData {
    world.get_resource::<GameData>().unwrap().clone()
}

fn put(world: &mut World, kind: &str) -> Entity {
    let def = data(world).units[kind].clone();
    let id = unit::spawn(world, &def, ME, Vec3::new(0.0, 0.0, 0.0));
    world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap()
}

fn offered(world: &World, tech: &str) -> bool {
    tech::available(world, ME, "castle", &data(world).techs[tech])
}

#[test]
fn each_nation_researches_its_own_at_the_castle_from_their_age() {
    let own = [
        ("ottoman", ["devshirme", "imperial_gunners"].as_slice()),
        ("mongol", &["tumen"]),
        ("byzantine", &["theodosian_walls"]),
        ("england", &["statute_of_archery", "magna_carta"]),
    ];
    let all: Vec<&str> = own.iter().flat_map(|(_, t)| t.iter().copied()).collect();
    for (nation, techs) in own {
        let world = duel_as(nation);
        assert_eq!(data(&world).nations[nation].techs, techs, "{nation}");
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(ME, Age::Sovereignty);
        for tech in &all {
            assert_eq!(
                offered(&world, tech),
                techs.contains(tech),
                "{nation}: {tech}"
            );
        }
        // Age III's from Age III, Age IV's only from Age IV.
        world
            .get_resource_mut::<Ages>()
            .unwrap()
            .0
            .insert(ME, Age::Empire);
        for tech in techs {
            assert_eq!(
                offered(&world, tech),
                data(&world).techs[*tech].age == Age::Empire,
                "{nation} in the Empire Age: {tech}"
            );
        }
    }
}

#[test]
fn devshirme_frees_the_janissaries_population() {
    let mut world = duel_as("ottoman");
    let before = economy::population(&world, ME).used;
    put(&mut world, "janissary");
    put(&mut world, "janissary");
    assert_eq!(economy::population(&world, ME).used, before + 2);
    tech::complete(&mut world, ME, "devshirme");
    assert_eq!(
        economy::population(&world, ME).used,
        before,
        "janissaries take none"
    );
    put(&mut world, "militia");
    assert_eq!(
        economy::population(&world, ME).used,
        before + 1,
        "a militiaman still takes one"
    );
}

#[test]
fn imperial_gunners_train_siege_faster_and_reach_farther() {
    let mut world = duel_as("ottoman");
    let d = data(&world);
    let steps = |w: &World, u: &str| production::job_steps(w, ME, &Job::Unit(u.into()));
    let range = |w: &World, u: &str| combat::attack_of(w, ME, &d.units[u]).unwrap().range;
    let (cannon, mangonel, janissary) = (
        steps(&world, "cannon"),
        steps(&world, "mangonel"),
        steps(&world, "janissary"),
    );
    let reach = range(&world, "cannon");
    tech::complete(&mut world, ME, "imperial_gunners");
    assert_eq!(
        steps(&world, "cannon"),
        (cannon as f64 / 1.33).round() as u64
    );
    assert_eq!(
        steps(&world, "mangonel"),
        (mangonel as f64 / 1.33).round() as u64
    );
    assert_eq!(
        steps(&world, "janissary"),
        janissary,
        "gunpowder infantry is no siege"
    );
    assert_eq!(range(&world, "cannon"), reach + 1.0);
}

#[test]
fn tumen_makes_cavalry_harder_and_tougher() {
    let mut world = duel_as("mongol");
    let d = data(&world);
    let rider = put(&mut world, "mangudai");
    let max = world.query::<&Health>().get(rider).unwrap().max;
    let damage = |w: &World, u: &str| combat::attack_of(w, ME, &d.units[u]).unwrap().damage;
    let (mangudai, archer) = (damage(&world, "mangudai"), damage(&world, "archer"));
    tech::complete(&mut world, ME, "tumen");
    assert_eq!(damage(&world, "mangudai"), mangudai + 1.0);
    assert_eq!(
        damage(&world, "archer"),
        archer,
        "foot archers are no cavalry"
    );
    assert_eq!(
        world.query::<&Health>().get(rider).unwrap().max,
        max * 1.1,
        "the riders in the field too"
    );
}

#[test]
fn theodosian_walls_take_less_from_siege_only() {
    let mut world = duel_as("byzantine");
    let d = data(&world);
    let wall = building::spawn(
        &mut world,
        &d.buildings["stone_wall"],
        ME,
        Vec3::new(20.0, 0.0, 0.0),
    )
    .expect("open ground")
    .1;
    let cannon = d.units["cannon"].attack.clone().unwrap();
    let sword = d.units["militia"].attack.clone().unwrap();
    let siege = vec!["siege".to_string()];
    let (shot, blow) = (
        combat::damage(&world, &cannon, &siege, wall),
        combat::damage(&world, &sword, &[], wall),
    );
    tech::complete(&mut world, ME, "theodosian_walls");
    assert_eq!(combat::damage(&world, &cannon, &siege, wall), shot * 0.75);
    assert_eq!(
        combat::damage(&world, &sword, &[], wall),
        blow,
        "a sword's blow as before"
    );
}

#[test]
fn the_statute_of_archery_makes_longbowmen_cheaper() {
    let mut world = duel_as("england");
    let before = modifiers::price(&world, ME, "longbowman");
    tech::complete(&mut world, ME, "statute_of_archery");
    let after = modifiers::price(&world, ME, "longbowman");
    assert_eq!(
        after,
        Cost {
            food: 0,
            wood: (f64::from(before.wood) * 0.8).round() as u32,
            gold: (f64::from(before.gold) * 0.8).round() as u32
        }
    );
}

#[test]
fn magna_carta_speeds_every_kind_of_gathering() {
    let mut world = duel_as("england");
    let villager = modifiers::unit_tags(&data(&world).units["villager"]);
    let node = world
        .query::<&SimResource>()
        .iter()
        .next()
        .cloned()
        .expect("the map has resources");
    // Every kind of work: a tree, gold, a berry bush (no stat of its own), a hunt, a farm.
    let nodes: Vec<SimResource> = [
        ("tree", Resource::Wood),
        ("gold_mine", Resource::Gold),
        ("berry_bush", Resource::Food),
        ("deer", Resource::Food),
    ]
    .into_iter()
    .map(|(kind, resource)| SimResource {
        kind: kind.into(),
        resource,
        rate: 1_000_000,
        ..node.clone()
    })
    .collect();
    let before: Vec<u64> = nodes
        .iter()
        .map(|n| modifiers::gather_rate(&world, ME, &villager, n))
        .collect();
    tech::complete(&mut world, ME, "magna_carta");
    for (n, was) in nodes.iter().zip(before) {
        assert_eq!(
            modifiers::gather_rate(&world, ME, &villager, n),
            (was as f64 * 1.1).round() as u64,
            "{}",
            n.kind
        );
    }
}
