//! The map generator: the same seed the same map, symmetric, every size and template as section 9
//! counts them, its distances kept, a river crossed only at its fords and bridged only at its
//! narrows, and every map one a match starts on.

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
    for t in data.maps.templates.keys() {
        for s in data.maps.sizes.keys() {
            if data.maps.makes(t, s) {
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
            assert_eq!(
                land, size.neutral,
                "{t} {s} {seed}: section 9's neutral regions"
            );
            let parts = size.players
                / if template.mirrored {
                    size.mirrored.len()
                } else {
                    size.turned.len()
                } as u32;
            let wanted = template
                .sea
                .map(|s| s.regions)
                .or(template.islands.map(|i| i.regions))
                .unwrap_or(0);
            assert_eq!(
                sea,
                wanted.div_ceil(parts) * parts,
                "{t} {s} {seed}: rounded up to one a part"
            );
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
            let four = !template.mirrored
                && data.maps.sizes[&s].turned.len() == 1
                && map.players.len() == 4;
            // A mirrored map's north-south mirror is one of its copies whether it is made of two or four.
            let copy = |p: Vec2| match (template.mirrored, four) {
                (true, _) => Vec2::new(p.x, -p.y),
                (false, true) => Vec2::new(-p.y, p.x),
                (false, false) => -p,
            };
            let bases: Vec<Vec2> = map.players.iter().map(|p| p.base).collect();
            assert!(
                bases
                    .iter()
                    .all(|b| bases.iter().any(|o| near(*o, copy(*b)))),
                "{t} {s} {seed}: the bases mirror"
            );
            let points: Vec<Vec2> = map
                .map
                .regions
                .iter()
                .map(|r| Vec2::new(r.at.0, r.at.1))
                .collect();
            for r in map.map.regions.iter() {
                let p = Vec2::new(r.at.0, r.at.1);
                assert!(
                    map.map
                        .regions
                        .iter()
                        .any(|o| near(Vec2::new(o.at.0, o.at.1), copy(p))
                            && o.rich == r.rich
                            && o.sea == r.sea),
                    "{t} {s} {seed}: a region's copy"
                );
                assert!(
                    bases
                        .iter()
                        .all(|b| b.distance(p) >= layout.region_gap * 0.5),
                    "{t} {s} {seed}: a flag point clear of the bases"
                );
                assert!(
                    points
                        .iter()
                        .filter(|o| !near(**o, p))
                        .all(|o| o.distance(p) >= layout.region_gap * 0.5),
                    "{t} {s} {seed}: flag points apart"
                );
                let wet = matches!(
                    map.map.surface_at(p.x, p.y),
                    gizmo::ai::Surface::Shallow | gizmo::ai::Surface::Deep
                );
                assert_eq!(
                    r.sea, wet,
                    "{t} {s} {seed}: a sea point on the water, a land one on land or a ford"
                );
            }
            for n in &map.nodes {
                assert!(
                    map.nodes
                        .iter()
                        .any(|o| o.kind == n.kind && near(o.at, copy(n.at))),
                    "{t} {s} {seed}: {} at {} has its copy",
                    n.kind,
                    n.at
                );
                assert!(
                    bases
                        .iter()
                        .all(|b| b.distance(n.at) >= layout.base_clear * 0.9),
                    "{t} {s} {seed}: {} at {} in a base's room",
                    n.kind,
                    n.at
                );
                let on_water = data.resources[&n.kind].water.is_some();
                assert_eq!(
                    map.map.surface_at(n.at.x, n.at.y) != gizmo::ai::Surface::Land,
                    on_water,
                    "{t} {s} {seed}: {} on land, or on the water if it lives there",
                    n.kind
                );
                assert!(
                    n.at.abs().max_element() < map.map.half_extent(),
                    "on the map"
                );
            }
            for h in map.map.hills.iter() {
                let at = Vec2::new(h.at.0, h.at.1);
                assert!(
                    map.map
                        .hills
                        .iter()
                        .any(|o| near(Vec2::new(o.at.0, o.at.1), copy(at))),
                    "{t} {s} {seed}: a hill's copy"
                );
                assert!(
                    bases
                        .iter()
                        .all(|b| b.distance(at) >= layout.base_clear + h.radius),
                    "{t} {s} {seed}: no hill under a base"
                );
            }
        }
    }
}

#[test]
fn the_templates_differ_as_section_9_says() {
    let data = data();
    let count = |t: &str, kind: &str| {
        generate(&data, t, "1v1", 5)
            .unwrap()
            .nodes
            .iter()
            .filter(|n| n.kind == kind)
            .count()
    };
    let hills = |t: &str| generate(&data, t, "1v1", 5).unwrap().map.hills.len();
    assert!(
        hills("plateau") >= 4,
        "the plateau's low hills: {}",
        hills("plateau")
    );
    assert_eq!(hills("steppe"), 0, "the steppe is flat");
    assert!(
        count("steppe", "deer") > count("plateau", "deer"),
        "the steppe's game"
    );
    assert!(
        count("steppe", "tree") < count("plateau", "tree") / 2,
        "the steppe's few trees"
    );
}

#[test]
fn each_player_has_a_rich_region_near_the_centre_with_a_mine_of_3000() {
    let data = data();
    let mine = &data.maps.neutral.rich_mine;
    // A river's rich regions are its fords (`a_river_parts_the_map_and_is_crossed_at_its_fords`).
    for (t, s) in every(&data)
        .into_iter()
        .filter(|(t, _)| data.maps.templates[t].river.is_none())
    {
        let map = generate(&data, &t, &s, 11).unwrap();
        let size = &data.maps.sizes[&s];
        let parts = map.players.len()
            / if data.maps.templates[&t].mirrored {
                size.mirrored.len()
            } else {
                size.turned.len()
            };
        let rich: Vec<Vec2> = map
            .map
            .regions
            .iter()
            .filter(|r| r.rich)
            .map(|r| Vec2::new(r.at.0, r.at.1))
            .collect();
        assert_eq!(rich.len(), parts, "{t} {s}: one rich region for each copy");
        for r in rich {
            let mines: Vec<_> = map
                .nodes
                .iter()
                .filter(|n| n.kind == mine.kind && n.at.distance(r) <= mine.distance.1 + 2.0)
                .collect();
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
    assert_ne!(
        map.map.surface_at(-half + 1.0, 0.0),
        gizmo::ai::Surface::Land,
        "water in the west"
    );
    assert_ne!(
        map.map.surface_at(half - 1.0, 0.0),
        gizmo::ai::Surface::Land,
        "and in the east"
    );
    // Every base the same distance from its shore.
    let to_shore: Vec<f32> = map
        .players
        .iter()
        .map(|p| sea.shore_at(p.base.y) - p.base.x * sea.side_of(p.base.x))
        .collect();
    assert!(
        to_shore
            .iter()
            .all(|d| (d - to_shore[0]).abs() < 1e-3 && *d > 30.0),
        "{to_shore:?}"
    );
    assert_eq!(
        map.map.regions.iter().filter(|r| r.sea).count(),
        4,
        "a sea region in each quarter"
    );
    // Each base's fish lie on its own side's water.
    let scenario = map.clone();
    let fish = data.rules.sea_nodes.first().expect("match.ron lays fish");
    let draught = data.resources[&fish.kind].water.unwrap();
    for at in scenario.sea_positions(fish, draught) {
        assert_ne!(
            scenario.map.surface_at(at.x, at.z),
            gizmo::ai::Surface::Land,
            "fish at {at} on the water"
        );
    }
}

/// The river's fish (the owner's wish, 2026-12-09): two shallows level with each base, on the
/// river's shallow water and in no ford, the two sides' alike under the map's half turn; no
/// shoal, which wants deep water.
#[test]
fn a_river_has_two_fish_shallows_for_each_base_and_no_shoal() {
    use crate::data::Draught;
    let data = data();
    for (s, seed) in [("1v1", 1), ("1v1", 2), ("2v2", 3)] {
        let map = generate(&data, "river", s, seed).unwrap();
        let shallows = data
            .rules
            .sea_nodes
            .iter()
            .find(|n| data.resources[&n.kind].water == Some(Draught::Shallow))
            .expect("match.ron lays shallows");
        let shoal = data
            .rules
            .sea_nodes
            .iter()
            .find(|n| data.resources[&n.kind].water == Some(Draught::Deep))
            .expect("and shoals");
        let fish = map.river_positions(shallows, Draught::Shallow);
        let river = map.map.river.clone().unwrap();
        for p in &map.players {
            let (base, _) = river.local(p.base.x, p.base.y);
            let level = fish
                .iter()
                .filter(|f| {
                    (river.local(f.x, f.z).0 - base).abs()
                        <= 2.0 * crate::sim::scenario::SEA_NODE_SPACING
                })
                .count();
            assert!(
                level >= 2,
                "{s} {seed}: {level} fish level with the base at {}",
                p.base
            );
        }
        for at in &fish {
            assert_eq!(
                map.map.surface_at(at.x, at.z),
                gizmo::ai::Surface::Shallow,
                "{s} {seed}: fish at {at} on the river, not a ford"
            );
            assert!(
                fish.iter().any(|o| (*o + *at).length() < 1e-3),
                "{s} {seed}: fish at {at} has its turn"
            );
        }
        assert!(map.river_positions(shoal, Draught::Deep).is_empty());
    }
}

/// The river (section 9, "Nehir Boyu"): it parts the map, the two sides' bases either side of it;
/// walked across at its three fords alone, each a rich region with a gold mine on either bank;
/// sailed from end to end by a boat; bridged only at its narrows; the same on both sides to the
/// cell. No map for four for themselves.
#[test]
fn a_river_parts_the_map_and_is_crossed_at_its_fords() {
    use gizmo::ai::{Mover, Surface, Travel};
    let data = data();
    let longest =
        (data.buildings["bridge"].span.unwrap() / crate::grid::CELL_SIZE).floor() as usize;
    assert_eq!(
        generate(&data, "river", "4", 1),
        Err(MapError::NotAtThisSize {
            template: "river".into(),
            size: "4".into()
        })
    );
    for (s, seed) in [("1v1", 1), ("1v1", 2), ("2v2", 3)] {
        let map = generate(&data, "river", s, seed).unwrap();
        let spec = &map.map;
        let river = spec.river.clone().expect("a river");
        let half = spec.half_extent();
        // The two sides, west and east of it.
        let side = |p: Vec2| (p.x - river.middle_at(p.y)).signum();
        let sides: Vec<f32> = map.players.iter().map(|p| side(p.base)).collect();
        assert_eq!(
            sides.iter().filter(|s| **s < 0.0).count(),
            sides.len() / 2,
            "{s} {seed}: half the bases either side: {sides:?}"
        );
        // Its three fords: rich regions on the ford, a mine on each bank by it.
        let fords: Vec<_> = spec
            .regions
            .iter()
            .filter(|r| spec.surface_at(r.at.0, r.at.1) == Surface::Ford)
            .collect();
        assert_eq!(fords.len(), 3, "{s} {seed}");
        assert!(
            spec.regions.iter().all(|r| r.rich == fords.contains(&r)),
            "{s} {seed}: the fords and only they are rich"
        );
        let mines: Vec<Vec2> = map
            .nodes
            .iter()
            .filter(|n| n.kind == data.maps.neutral.rich_mine.kind)
            .map(|n| n.at)
            .collect();
        assert_eq!(
            mines.len(),
            4,
            "{s} {seed}: a mine by each ford, two by the middle one: {mines:?}"
        );
        // The same to the cell on both sides.
        let cells = (spec.size / crate::grid::CELL_SIZE) as i32;
        let centre = |i: i32| -half + (i as f32 + 0.5) * crate::grid::CELL_SIZE;
        for x in 0..cells {
            for z in 0..cells {
                assert_eq!(
                    spec.surface_at(centre(x), centre(z)),
                    spec.surface_at(-centre(x), -centre(z)),
                    "{s} {seed}: the cell at {} {}",
                    centre(x),
                    centre(z)
                );
            }
        }
        // Walked across at a ford, never through the water; sailed from end to end.
        let nav = spec.nav_grid();
        let (a, b) = (map.players[0].base, map.players[1].base);
        let walk = nav
            .find_path(Vec3::new(a.x, 0.0, a.y), Vec3::new(b.x, 0.0, b.y))
            .expect("base to base");
        assert!(
            walk.iter()
                .all(|w| matches!(spec.surface_at(w.x, w.z), Surface::Land | Surface::Ford)),
            "{s} {seed}: dry feet but at a ford"
        );
        let ends = [half - 3.0, -(half - 3.0)].map(|z| Vec3::new(river.middle_at(z), 0.0, z));
        assert!(
            nav.find_path_as(ends[0], ends[1], Mover::new(Travel::ShallowDraught, None))
                .is_some(),
            "{s} {seed}: a boat sails it end to end"
        );
        // Bridged at a narrows: its water across no longer than a bridge spans; elsewhere longer.
        let place = spec.placement_grid();
        let wet_across = |z: f32| {
            (0..cells)
                .filter(|&x| place.is_water((x, place.cell_at(Vec3::new(0.0, 0.0, z)).1)))
                .count()
        };
        for &(from, to) in river.narrows.iter() {
            let z = (from + to) * 0.5;
            assert!(
                wet_across(z - 1.0).max(wet_across(z + 1.0)) <= longest,
                "{s} {seed}: a bridge spans the narrows at {z}: {}",
                wet_across(z)
            );
        }
        assert!(
            wet_across(half * 0.15) > longest,
            "{s} {seed}: no bridge spans it between: {}",
            wet_across(half * 0.15)
        );
        // A harbour and a dockyard stand on its bank, half on it: boats and warships on the river.
        for kind in ["harbour", "dockyard"] {
            let def = &data.buildings[kind];
            let (w, d) = def.footprint.unwrap();
            let size = (
                (w / crate::grid::CELL_SIZE) as u32,
                (d / crate::grid::CELL_SIZE) as u32,
            );
            let z = half * 0.15;
            let bank = river.middle_at(z) + river.width_at(z) * 0.5;
            let fits = (-4..=4).any(|k| {
                place.fits(
                    place.footprint_at(Vec3::new(bank + k as f32, 0.0, z), size),
                    def.footing(),
                )
            });
            assert!(fits, "{s} {seed}: a {kind} on the river's bank");
        }
    }
}

/// The archipelago (section 9, "Takımada"): every base on an island of its own, every neutral
/// flag point on an islet; none reached from a base on foot, every one by a transport; the same on
/// every side to the cell; each base's fish on its island's shallows, the rest and the sea regions
/// on deep water.
#[test]
fn on_an_archipelago_every_base_has_its_island_and_the_rest_is_reached_by_sea() {
    use gizmo::ai::{Mover, Surface, Travel};
    let data = data();
    for (s, seed) in [("1v1", 1), ("2v2", 2), ("4", 3)] {
        let map = generate(&data, "archipelago", s, seed).unwrap();
        let spec = &map.map;
        let islands = spec.islands.clone().expect("islands");
        let nav = spec.nav_grid();
        let v3 = |p: Vec2| Vec3::new(p.x, 0.0, p.y);
        // On foot, from a base: never to another base, never to a neutral flag point.
        let walk = |a: Vec2, b: Vec2| {
            nav.find_path(v3(a), v3(b)).is_some_and(|w| {
                w.last()
                    .is_some_and(|e| Vec2::new(e.x, e.z).distance(b) < 4.0)
            })
        };
        let points: Vec<Vec2> = spec
            .regions
            .iter()
            .filter(|r| !r.sea)
            .map(|r| Vec2::new(r.at.0, r.at.1))
            .collect();
        for (i, p) in map.players.iter().enumerate() {
            assert_eq!(
                spec.surface_at(p.base.x, p.base.y),
                Surface::Land,
                "{s} {seed}: a base on land"
            );
            for o in map.players.iter().skip(i + 1) {
                assert!(
                    !walk(p.base, o.base),
                    "{s} {seed}: no walking from base to base"
                );
            }
            for q in &points {
                assert!(
                    !walk(p.base, *q),
                    "{s} {seed}: no walking to the flag point at {q}"
                );
            }
        }
        // By sea: a transport from off the first base's island to off every other island.
        let boat = Mover::new(Travel::ShallowDraught, None);
        let off = |c: Vec2| {
            let towards = -c.normalize_or(Vec2::X);
            (1..60)
                .map(|k| c + towards * k as f32)
                .find(|q| nav.walkable_as(nav.world_to_grid(v3(*q)), boat))
                .expect("water off every island")
        };
        let from = off(map.players[0].base);
        for c in map
            .players
            .iter()
            .map(|p| p.base)
            .chain(points.iter().copied().filter(|p| p.length() > 1.0))
        {
            assert!(
                nav.find_path_as(v3(from), v3(off(c)), boat).is_some(),
                "{s} {seed}: a transport reaches the island at {c}"
            );
        }
        // The same to the cell on every side: a half turn, and for four a quarter turn.
        let cells = (spec.size / crate::grid::CELL_SIZE) as i32;
        let centre = |i: i32| -spec.half_extent() + (i as f32 + 0.5) * crate::grid::CELL_SIZE;
        let four = map.players.len() == 4 && data.maps.sizes[s].turned.len() == 1;
        for x in 0..cells {
            for z in 0..cells {
                let (px, pz) = (centre(x), centre(z));
                let turned = if four { (-pz, px) } else { (-px, -pz) };
                assert_eq!(
                    islands.out_at(px, pz),
                    islands.out_at(turned.0, turned.1),
                    "{s} {seed}: the cell at {px} {pz}"
                );
            }
        }
        // Each base's fish on its own island's shallows; the shoals and sea regions on deep water.
        for nodes in &data.rules.sea_nodes {
            let water = data.resources[&nodes.kind].water.unwrap();
            let laid: Vec<Vec2> = map
                .nodes
                .iter()
                .filter(|n| n.kind == nodes.kind)
                .map(|n| n.at)
                .collect();
            let parts = map.players.len() as u32
                / if four {
                    1
                } else {
                    data.maps.sizes[s].turned.len() as u32
                };
            assert_eq!(
                laid.len() as u32,
                nodes.per_player * map.players.len() as u32 + nodes.across.div_ceil(parts) * parts,
                "{s} {seed}: {}",
                nodes.kind
            );
            let wanted = if water == crate::data::Draught::Deep {
                Surface::Deep
            } else {
                Surface::Shallow
            };
            assert!(
                laid.iter().all(|f| spec.surface_at(f.x, f.y) == wanted),
                "{s} {seed}: {} on its water",
                nodes.kind
            );
        }
        for r in spec.regions.iter().filter(|r| r.sea) {
            assert_eq!(
                spec.surface_at(r.at.0, r.at.1),
                Surface::Deep,
                "{s} {seed}: a sea region on deep water"
            );
        }
    }
}

#[test]
fn an_unknown_name_is_said() {
    let data = data();
    assert_eq!(
        generate(&data, "moon", "1v1", 1),
        Err(MapError::UnknownTemplate("moon".into()))
    );
    assert_eq!(
        generate(&data, "plateau", "9v9", 1),
        Err(MapError::UnknownSize("9v9".into()))
    );
}

#[test]
fn a_match_starts_on_every_map() {
    let data = data();
    for (t, s) in every(&data) {
        let scenario: Scenario = generate(&data, &t, &s, 3).unwrap();
        let mut world = World::new();
        setup(&mut world, data.clone(), &scenario).unwrap_or_else(|e| panic!("{t} {s}: {e}"));
        let regions = world.get_resource::<super::region::Regions>().unwrap();
        let starts = regions
            .list
            .iter()
            .filter(|r| matches!(r.kind, RegionKind::Start(_)))
            .count();
        assert_eq!(
            starts,
            scenario.players.len(),
            "{t} {s}: a start region for each player"
        );
        assert_eq!(
            regions.list.len(),
            scenario.players.len() + scenario.map.regions.len()
        );
        let nodes = world.query::<&super::SimResource>().iter().count();
        assert!(
            nodes > scenario.nodes.len(),
            "{t} {s}: the map's nodes and the bases' own"
        );
    }
}
