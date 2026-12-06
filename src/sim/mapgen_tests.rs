//! The map generator: the same seed the same map, symmetric, every size and template as section 9
//! counts them, its distances kept, and every map one a match starts on.

use gizmo::prelude::*;

use super::mapgen::{generate, MapError};
use super::region::RegionKind;
use super::{setup, Scenario};
use crate::data::GameData;

fn data() -> GameData {
    GameData::load(&crate::data::default_dir()).expect("repository data loads")
}

/// Every template with every size it has a map for.
fn every(data: &GameData) -> Vec<(String, String)> {
    let mut all = Vec::new();
    for (t, template) in &data.maps.templates {
        for (s, size) in &data.maps.sizes {
            if !template.mirrored || !size.mirrored.is_empty() {
                all.push((t.clone(), s.clone()));
            }
        }
    }
    all
}

fn near(a: Vec2, b: Vec2) -> bool {
    a.distance(b) < 1e-3
}

#[test]
fn the_same_seed_makes_the_same_map_and_another_seed_another() {
    let data = data();
    for (t, s) in every(&data) {
        let a = generate(&data, &t, &s, 7).unwrap();
        assert_eq!(a, generate(&data, &t, &s, 7).unwrap(), "{t} {s}");
        assert_ne!(a, generate(&data, &t, &s, 8).unwrap(), "{t} {s}");
    }
}

#[test]
fn every_map_has_its_sizes_players_and_regions() {
    let data = data();
    for (t, s) in every(&data) {
        let (size, template) = (&data.maps.sizes[&s], &data.maps.templates[&t]);
        for seed in [1, 2, 3] {
            let map = generate(&data, &t, &s, seed).unwrap();
            assert_eq!(map.map.size, size.size);
            assert_eq!(map.players.len() as u32, size.players, "{t} {s}");
            let land = map.map.regions.iter().filter(|r| !r.sea).count() as u32;
            let sea = map.map.regions.iter().filter(|r| r.sea).count() as u32;
            assert_eq!(land, size.neutral, "{t} {s} {seed}: section 9's neutral regions");
            let parts = size.players / if template.mirrored { size.mirrored.len() } else { size.turned.len() } as u32;
            assert_eq!(sea, template.sea.map_or(0, |s| s.regions.div_ceil(parts) * parts), "{t} {s} {seed}: rounded up to one a part");
            assert_eq!(map.map.sea.is_some(), template.sea.is_some());
        }
    }
}

#[test]
fn whatever_is_laid_has_its_copy_and_keeps_its_distances() {
    let data = data();
    let layout = data.maps.layout;
    for (t, s) in every(&data) {
        let template = &data.maps.templates[&t];
        for seed in [1, 2, 3] {
            let map = generate(&data, &t, &s, seed).unwrap();
            // The copy of a place: a half turn, a quarter turn for four bases from one, or the
            // mirror north to south.
            let four = !template.mirrored && data.maps.sizes[&s].turned.len() == 1 && map.players.len() == 4;
            // A mirrored map's north-south mirror is one of its copies whether it is made of two or four.
            let copy = |p: Vec2| match (template.mirrored, four) {
                (true, _) => Vec2::new(p.x, -p.y),
                (false, true) => Vec2::new(-p.y, p.x),
                (false, false) => -p,
            };
            let bases: Vec<Vec2> = map.players.iter().map(|p| p.base).collect();
            assert!(bases.iter().all(|b| bases.iter().any(|o| near(*o, copy(*b)))), "{t} {s} {seed}: the bases mirror");
            let points: Vec<Vec2> = map.map.regions.iter().map(|r| Vec2::new(r.at.0, r.at.1)).collect();
            for r in map.map.regions.iter() {
                let p = Vec2::new(r.at.0, r.at.1);
                assert!(map.map.regions.iter().any(|o| near(Vec2::new(o.at.0, o.at.1), copy(p)) && o.rich == r.rich && o.sea == r.sea), "{t} {s} {seed}: a region's copy");
                assert!(bases.iter().all(|b| b.distance(p) >= layout.region_gap * 0.5), "{t} {s} {seed}: a flag point clear of the bases");
                assert!(points.iter().filter(|o| !near(**o, p)).all(|o| o.distance(p) >= layout.region_gap * 0.5), "{t} {s} {seed}: flag points apart");
                assert_eq!(r.sea, map.map.surface_at(p.x, p.y) != gizmo::ai::Surface::Land, "{t} {s} {seed}: a sea point on the water, a land one on land");
            }
            for n in &map.nodes {
                assert!(map.nodes.iter().any(|o| o.kind == n.kind && near(o.at, copy(n.at))), "{t} {s} {seed}: {} at {} has its copy", n.kind, n.at);
                assert!(bases.iter().all(|b| b.distance(n.at) >= layout.base_clear * 0.9), "{t} {s} {seed}: {} at {} in a base's room", n.kind, n.at);
                assert_eq!(map.map.surface_at(n.at.x, n.at.y), gizmo::ai::Surface::Land, "{t} {s} {seed}: {} on land", n.kind);
                assert!(n.at.abs().max_element() < map.map.half_extent(), "on the map");
            }
            for h in map.map.hills.iter() {
                let at = Vec2::new(h.at.0, h.at.1);
                assert!(map.map.hills.iter().any(|o| near(Vec2::new(o.at.0, o.at.1), copy(at))), "{t} {s} {seed}: a hill's copy");
                assert!(bases.iter().all(|b| b.distance(at) >= layout.base_clear + h.radius), "{t} {s} {seed}: no hill under a base");
            }
        }
    }
}

#[test]
fn the_templates_differ_as_section_9_says() {
    let data = data();
    let count = |t: &str, kind: &str| generate(&data, t, "1v1", 5).unwrap().nodes.iter().filter(|n| n.kind == kind).count();
    let hills = |t: &str| generate(&data, t, "1v1", 5).unwrap().map.hills.len();
    assert!(hills("plateau") >= 4, "the plateau's low hills: {}", hills("plateau"));
    assert_eq!(hills("steppe"), 0, "the steppe is flat");
    assert!(count("steppe", "deer") > count("plateau", "deer"), "the steppe's game");
    assert!(count("steppe", "tree") < count("plateau", "tree") / 2, "the steppe's few trees");
}

#[test]
fn each_player_has_a_rich_region_near_the_centre_with_a_mine_of_3000() {
    let data = data();
    let mine = &data.maps.neutral.rich_mine;
    for (t, s) in every(&data) {
        let map = generate(&data, &t, &s, 11).unwrap();
        let size = &data.maps.sizes[&s];
        let parts = map.players.len() / if data.maps.templates[&t].mirrored { size.mirrored.len() } else { size.turned.len() };
        let rich: Vec<Vec2> = map.map.regions.iter().filter(|r| r.rich).map(|r| Vec2::new(r.at.0, r.at.1)).collect();
        assert_eq!(rich.len(), parts, "{t} {s}: one rich region for each copy");
        for r in rich {
            let mines: Vec<_> = map.nodes.iter().filter(|n| n.kind == mine.kind && n.at.distance(r) <= mine.distance.1 + 2.0).collect();
            assert_eq!(mines.len(), 1, "{t} {s}: one mine by {r}");
            assert_eq!(mines[0].amount, Some(mine.amount));
        }
    }
}

#[test]
fn a_coast_for_four_has_the_sea_on_both_sides_and_every_player_as_near_it() {
    let data = data();
    let map = generate(&data, "coast", "4", 1).unwrap();
    let sea = map.map.sea.expect("a coast");
    assert!(sea.west, "the sea along both edges");
    let half = map.map.half_extent();
    assert_ne!(map.map.surface_at(-half + 1.0, 0.0), gizmo::ai::Surface::Land, "water in the west");
    assert_ne!(map.map.surface_at(half - 1.0, 0.0), gizmo::ai::Surface::Land, "and in the east");
    // Every base the same distance from its shore.
    let to_shore: Vec<f32> = map.players.iter().map(|p| sea.shore_at(p.base.y) - p.base.x * sea.side_of(p.base.x)).collect();
    assert!(to_shore.iter().all(|d| (d - to_shore[0]).abs() < 1e-3 && *d > 30.0), "{to_shore:?}");
    assert_eq!(map.map.regions.iter().filter(|r| r.sea).count(), 4, "a sea region in each quarter");
    // Each base's fish lie on its own side's water.
    let scenario = map.clone();
    let fish = data.rules.sea_nodes.first().expect("match.ron lays fish");
    let draught = data.resources[&fish.kind].water.unwrap();
    for at in scenario.sea_positions(fish, draught) {
        assert_ne!(scenario.map.surface_at(at.x, at.z), gizmo::ai::Surface::Land, "fish at {at} on the water");
    }
}

#[test]
fn an_unknown_name_is_said() {
    let data = data();
    assert_eq!(generate(&data, "moon", "1v1", 1), Err(MapError::UnknownTemplate("moon".into())));
    assert_eq!(generate(&data, "plateau", "9v9", 1), Err(MapError::UnknownSize("9v9".into())));
}

#[test]
fn a_match_starts_on_every_map() {
    let data = data();
    for (t, s) in every(&data) {
        let scenario: Scenario = generate(&data, &t, &s, 3).unwrap();
        let mut world = World::new();
        setup(&mut world, data.clone(), &scenario).unwrap_or_else(|e| panic!("{t} {s}: {e}"));
        let regions = world.get_resource::<super::region::Regions>().unwrap();
        let starts = regions.list.iter().filter(|r| matches!(r.kind, RegionKind::Start(_))).count();
        assert_eq!(starts, scenario.players.len(), "{t} {s}: a start region for each player");
        assert_eq!(regions.list.len(), scenario.players.len() + scenario.map.regions.len());
        let nodes = world.query::<&super::SimResource>().iter().count();
        assert!(nodes > scenario.nodes.len(), "{t} {s}: the map's nodes and the bases' own");
    }
}
