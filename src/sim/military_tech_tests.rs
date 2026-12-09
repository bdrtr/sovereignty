//! The military technologies at work (design document, section 7): the blacksmith's later tiers,
//! drill, mobilisation, shoeing, bloodline, the thumb ring, gunpowder casting, matchlock and siege
//! engineering, each changing what the units it names do.

use gizmo::prelude::*;

use super::*;
use crate::data::Age;

const ME: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn duel() -> World {
    let mut data = GameData::load(&crate::data::default_dir())
        .expect("repository data loads")
        .as_documented();
    data.rules.waves.clear();
    let mut world = World::new();
    setup(&mut world, data, &Scenario::test_duel()).expect("the test duel sets up");
    world
}

fn data(world: &World) -> GameData {
    world.get_resource::<GameData>().unwrap().clone()
}

fn attack(world: &World, unit: &str) -> crate::data::Attack {
    combat::attack_of(world, ME, &data(world).units[unit]).unwrap()
}

#[test]
fn the_blacksmiths_tiers_follow_one_another_an_age_apart() {
    let d = duel();
    let d = data(&d);
    for base in [
        "iron_casting",
        "fletching",
        "scale_armor",
        "horse_armor",
        "leather_vest",
    ] {
        let (two, three) = (
            &d.techs[&format!("{base}_2")],
            &d.techs[&format!("{base}_3")],
        );
        assert_eq!(
            (two.age, three.age),
            (Age::Empire, Age::Sovereignty),
            "{base}"
        );
        assert_eq!(two.requires, vec![base.to_string()]);
        assert_eq!(three.requires, vec![format!("{base}_2")]);
    }
}

#[test]
fn iron_casting_adds_one_then_two_and_armour_takes_it_back() {
    let mut world = duel();
    let base = attack(&world, "militia").damage;
    for (tech, total) in [
        ("iron_casting", 1.0),
        ("iron_casting_2", 2.0),
        ("iron_casting_3", 4.0),
    ] {
        tech::complete(&mut world, ME, tech);
        assert_eq!(
            attack(&world, "militia").damage,
            base + total,
            "after {tech}"
        );
    }
    let (_, e) = {
        let def = data(&world).units["light_cavalry"].clone();
        let id = unit::spawn(&mut world, &def, THEM, Vec3::new(5.0, 0.0, 0.0));
        (
            id,
            world
                .get_resource::<SimIndex>()
                .unwrap()
                .entity(id)
                .unwrap(),
        )
    };
    let blow = |w: &World| combat::damage(w, &attack(w, "militia"), &[], e);
    let bare = blow(&world);
    tech::complete(&mut world, THEM, "horse_armor");
    tech::complete(&mut world, THEM, "horse_armor_2");
    assert_eq!(
        blow(&world),
        bare - 2.0,
        "two tiers of the rival's horse armour"
    );
}

#[test]
fn drill_mobilisation_shoeing_and_bloodline() {
    let mut world = duel();
    let d = data(&world);
    let speed = |w: &World, u: &str| modifiers::unit_speed(w, ME, u).unwrap();
    let steps = |w: &World| production::job_steps(w, ME, &Job::Unit("militia".into()));
    let before = steps(&world);
    tech::complete(&mut world, ME, "drill");
    assert_eq!(
        steps(&world),
        (before as f64 / 1.25).round() as u64,
        "drill: infantry 25% faster to train"
    );
    tech::complete(&mut world, ME, "mobilisation");
    assert!(
        (speed(&world, "militia") - d.units["militia"].speed * 1.1).abs() < 1e-4,
        "mobilisation"
    );
    tech::complete(&mut world, ME, "shoeing");
    assert!(
        (speed(&world, "light_cavalry") - d.units["light_cavalry"].speed * 1.1).abs() < 1e-4,
        "shoeing"
    );
    let def = d.units["light_cavalry"].clone();
    let id = unit::spawn(&mut world, &def, ME, Vec3::new(5.0, 0.0, 0.0));
    let e = world
        .get_resource::<SimIndex>()
        .unwrap()
        .entity(id)
        .unwrap();
    tech::complete(&mut world, ME, "bloodline");
    let h = *world.query::<&Health>().get(e).unwrap();
    assert_eq!(
        h.max,
        def.hp + 20.0,
        "bloodline: 20 more, for a rider standing already"
    );
    assert_eq!(h.hp, h.max, "a whole rider stays whole");
    assert_eq!(
        modifiers::max_hp(&world, ME, "militia"),
        Some(d.units["militia"].hp),
        "not the infantry"
    );
}

#[test]
fn the_thumb_ring_and_matchlock_quicken_the_shots_and_gunpowder_hits_harder() {
    let mut world = duel();
    let archer = attack(&world, "archer").interval;
    tech::complete(&mut world, ME, "thumb_ring");
    assert!((attack(&world, "archer").interval - archer / 1.15).abs() < 1e-5);
    let janissary = attack(&world, "janissary");
    let cannon = attack(&world, "shahi_cannon");
    tech::complete(&mut world, ME, "gunpowder_casting");
    assert!(
        (attack(&world, "janissary").damage - janissary.damage * 1.2).abs() < 1e-4,
        "the janissary"
    );
    assert!(
        (attack(&world, "shahi_cannon").damage - cannon.damage * 1.2).abs() < 1e-4,
        "and the cannon"
    );
    assert_eq!(
        attack(&world, "archer").damage,
        data(&world).units["archer"].attack.as_ref().unwrap().damage,
        "not the bow"
    );
    tech::complete(&mut world, ME, "matchlock");
    assert!(
        (attack(&world, "janissary").interval - janissary.interval / 1.25).abs() < 1e-5,
        "matchlock"
    );
}

#[test]
fn siege_engineering_reaches_farther_and_hits_buildings_harder() {
    let mut world = duel();
    let before = attack(&world, "mangonel");
    let ram = attack(&world, "ram");
    tech::complete(&mut world, ME, "siege_engineering");
    let after = attack(&world, "mangonel");
    assert_eq!(after.range, before.range + 1.0);
    assert_eq!(after.damage, before.damage, "against units as before");
    let at_buildings = |a: &crate::data::Attack| a.building_damage.unwrap_or(a.damage);
    assert!(
        (at_buildings(&after) - at_buildings(&before) * 1.2).abs() < 1e-4,
        "a fifth more against buildings"
    );
    assert!(
        (at_buildings(&attack(&world, "ram")) - at_buildings(&ram) * 1.2).abs() < 1e-4,
        "the ram too"
    );
}
