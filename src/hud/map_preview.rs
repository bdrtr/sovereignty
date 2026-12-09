//! The match settings' map preview (the owner's wish, 2026-12-09: "oyun girişinde haritaların ön
//! gösterimi olmalı"): the map picked — its template, size and seed, or a test map — made as the
//! match would make it, and drawn small the way the minimap draws a match: the ground and the
//! water, the hills lighter, the regions' borders, the forests, the mines and the game, and each
//! player's base in their colour, their start region tinted. A new seed shows its map at once, so
//! a player can choose one by looking.
//!
//! Drawn through an image of its own, made where the renderer is; without it (a windowless run)
//! there is no preview, and nothing is made for one.

use gizmo::prelude::*;
use gizmo::renderer::components::Sprite;
use gizmo::renderer::sprite::{SpriteError, SpriteFilter, SpriteImageId};
use gizmo::renderer::sprite_sync::SpriteImageWrites;
use gizmo::rts::{MinimapArea, MinimapCanvas};

use crate::data::GameData;
use crate::sim::region::Regions;
use crate::sim::Scenario;

/// The picture, pixels square.
pub const SIZE: u32 = 200;
/// A region's border, and how much of a player's colour lies over their start region (of 255).
const BORDER: [u8; 4] = [255, 255, 255, 70];
const START_TINT: u8 = 44;
/// The marks, pixels across: a base, the white round it, a mine, a rich region's mine, the rest
/// (a tree too: at one pixel a forest's trees, a few metres apart, read as dust, not a wood).
const BASE: u32 = 8;
const BASE_RIM: u32 = 11;
const MINE: u32 = 3;
const RICH_MINE: u32 = 5;
const SMALL: u32 = 2;
/// The marks' colours: a tree, a gold mine, a bush, game, fish.
const TREE: [u8; 4] = [30, 56, 26, 255];
const GOLD: [u8; 4] = [236, 196, 58, 255];
const BERRY: [u8; 4] = [178, 58, 72, 255];
const GAME: [u8; 4] = [168, 128, 84, 255];
const FISH: [u8; 4] = [190, 226, 240, 255];
const RIM: [u8; 4] = [250, 250, 250, 255];

/// The image the preview is shown through (a resource), made where the renderer is.
pub struct PreviewImage(pub SpriteImageId);

impl PreviewImage {
    /// A black image of the preview's size.
    ///
    /// # Errors
    /// The renderer's, when it will not take the image.
    pub fn load(renderer: &mut gizmo::renderer::Renderer) -> Result<Self, SpriteError> {
        let black = [0, 0, 0, 255].repeat((SIZE * SIZE) as usize);
        Ok(Self(renderer.load_sprite_rgba(
            &black,
            SIZE,
            SIZE,
            SpriteFilter::Linear,
        )?))
    }
}

/// The preview's node, a picture on the panel's layer as the HUD's icons are; `None` without its
/// image.
pub(super) fn spawn(world: &mut World) -> Option<Entity> {
    let image = world.get_resource::<PreviewImage>().map(|p| p.0)?;
    let node = world.spawn_bundle(gizmo::ui::NodeBundle {
        style: gizmo::ui::Style {
            position_type: gizmo::ui::PositionType::Absolute,
            ..Default::default()
        },
        background_color: gizmo::ui::BackgroundColor(Vec4::ZERO),
        ..Default::default()
    });
    world.add_component(
        node,
        Sprite::screen(image, Vec2::splat(SIZE as f32), Vec2::ZERO),
    );
    // (in the safe area, as the HUD's panels are)
    world.add_component(node, gizmo::ui::SafeAreaRoot);
    Some(node)
}

/// Shows `scenario`'s map on the preview, or — when the map cannot be made — an empty dark one.
pub(super) fn show(world: &mut World, data: &GameData, scenario: Option<&Scenario>) {
    let Some(image) = world.get_resource::<PreviewImage>().map(|p| p.0) else {
        return;
    };
    let pixels = scenario.map_or_else(
        || [12, 16, 22, 255].repeat((SIZE * SIZE) as usize),
        |s| paint(data, s),
    );
    let mut writes = world
        .remove_resource::<SpriteImageWrites>()
        .unwrap_or_default();
    match writes.0.iter_mut().find(|(i, _)| *i == image) {
        Some((_, pending)) => *pending = pixels,
        None => writes.0.push((image, pixels)),
    }
    world.insert_resource(writes);
}

/// `scenario`'s map, [`SIZE`] pixels square, RGBA, north at the top as the minimap has it.
pub fn paint(data: &GameData, scenario: &Scenario) -> Vec<u8> {
    let map = &scenario.map;
    let area = MinimapArea::centred(Vec2::splat(map.size), SIZE, SIZE).expect("a map has a size");
    let mut canvas = MinimapCanvas::new(area);
    canvas.set_base(super::minimap::ground(
        Some(data),
        map,
        Some(crate::sim::ground::field(map)),
    ));
    canvas.clear();
    let colour = |p: crate::sim::PlayerId| {
        let c = data.palette.players[usize::from(p.0) % data.palette.players.len()].colour;
        [c.r, c.g, c.b]
    };
    // The regions: each player's start region in their colour, a line where one region meets
    // another (a pixel whose right or lower neighbour lies in another). Each pixel's region is
    // its centre's, read once: a neighbour's centre found by adding a pixel's width can land a
    // hair short of a cell's edge, and a border then goes missing down a whole column.
    let regions = Regions::of(scenario);
    let of_pixel: Vec<_> = (0..SIZE * SIZE)
        .map(|i| regions.at(area.pixel_centre(i % SIZE, i / SIZE)))
        .collect();
    let region = |x: u32, y: u32| {
        if x < SIZE && y < SIZE {
            of_pixel[(y * SIZE + x) as usize]
        } else {
            None
        }
    };
    canvas.tint(|p| {
        let Some((x, y)) = area.pixel_of(p) else {
            return [0; 4];
        };
        let here = region(x, y);
        let border = [region(x + 1, y), region(x, y + 1)]
            .iter()
            .any(|r| r.is_some_and(|r| Some(r) != here));
        if border {
            return BORDER;
        }
        let holder = here
            .and_then(|id| regions.list.iter().find(|r| r.id == id))
            .and_then(|r| r.owner);
        holder.map_or([0; 4], |h| {
            let [r, g, b] = colour(h);
            [r, g, b, START_TINT]
        })
    });
    for node in &scenario.nodes {
        let (size, mark) = match node.kind.as_str() {
            "tree" => (SMALL, TREE),
            "gold_mine" if node.amount.is_some() => (RICH_MINE, GOLD),
            "gold_mine" => (MINE, GOLD),
            "berry_bush" => (SMALL, BERRY),
            "deer" => (SMALL, GAME),
            k if k.starts_with("fish") => (SMALL, FISH),
            _ => (SMALL, RIM),
        };
        canvas.icon(node.at, size, mark);
    }
    for player in &scenario.players {
        let [r, g, b] = colour(player.player);
        canvas.icon(player.base, BASE_RIM, RIM);
        canvas.icon(player.base, BASE, [r, g, b, 255]);
    }
    canvas.pixels().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::MapChoice;

    fn data() -> GameData {
        GameData::load(&crate::data::default_dir()).expect("repository data loads")
    }

    fn at(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
        let i = ((y * SIZE + x) * 4) as usize;
        [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
    }

    fn pixel_of(scenario: &Scenario, p: Vec2) -> (u32, u32) {
        let area = MinimapArea::centred(Vec2::splat(scenario.map.size), SIZE, SIZE).unwrap();
        area.pixel_of(p).unwrap()
    }

    #[test]
    fn a_made_map_shows_its_bases_in_their_colours_and_its_forests_and_mines() {
        let data = data();
        let scenario = MapChoice::Made {
            template: "plateau".into(),
            size: "1v1".into(),
            seed: 3,
        }
        .scenario(&data)
        .expect("a plateau");
        let pixels = paint(&data, &scenario);
        assert_eq!(pixels.len(), (SIZE * SIZE * 4) as usize);
        for player in &scenario.players {
            let (x, y) = pixel_of(&scenario, player.base);
            let c = data.palette.players[usize::from(player.player.0)].colour;
            assert_eq!(
                at(&pixels, x, y),
                [c.r, c.g, c.b, 255],
                "player {}'s base",
                player.player.0
            );
        }
        let trees: Vec<_> = scenario.nodes.iter().filter(|n| n.kind == "tree").collect();
        let shown = trees.iter().filter(|t| {
            let (x, y) = pixel_of(&scenario, t.at);
            at(&pixels, x, y) == TREE
        });
        assert!(
            !trees.is_empty() && shown.count() * 10 >= trees.len() * 9,
            "a plateau's forests, a dark pixel a tree"
        );
        // Two seeds, two maps.
        let other = MapChoice::Made {
            template: "plateau".into(),
            size: "1v1".into(),
            seed: 4,
        }
        .scenario(&data)
        .unwrap();
        assert_ne!(paint(&data, &other), pixels, "a new seed shows its own map");
    }

    #[test]
    fn water_shows_as_water_and_the_regions_meet_at_lines() {
        let data = data();
        let scenario = MapChoice::Test("coast".into())
            .scenario(&data)
            .expect("the coast");
        let pixels = paint(&data, &scenario);
        let water = data
            .palette
            .terrain
            .iter()
            .find(|s| s.name == "deep_water")
            .unwrap()
            .colour;
        let blue = pixels
            .chunks(4)
            .filter(|p| (p[0], p[1], p[2]) == (water.r, water.g, water.b))
            .count();
        assert!(
            blue > (SIZE * SIZE / 20) as usize,
            "the coast's sea: {blue} pixels"
        );
        // Where a row passes from one region into the next, its last pixel in the first is lighter
        // than the one two before it, when that one is inside the region (no border at its right or
        // under it: an edge running aslant).
        let area = MinimapArea::centred(Vec2::splat(scenario.map.size), SIZE, SIZE).unwrap();
        let regions = Regions::of(&scenario);
        let light = |x: u32, y: u32| {
            at(&pixels, x, y)[..3]
                .iter()
                .map(|&c| u32::from(c))
                .sum::<u32>()
        };
        let (mut borders, mut lighter) = (0, 0);
        for y in 0..SIZE {
            for x in 2..SIZE - 1 {
                let (here, next) = (
                    regions.at(area.pixel_centre(x, y)),
                    regions.at(area.pixel_centre(x + 1, y)),
                );
                let inside = |x: u32, y: u32| {
                    [(x, y), (x + 1, y), (x, y + 1)]
                        .iter()
                        .all(|&(x, y)| regions.at(area.pixel_centre(x, y)) == here)
                };
                if here != next && inside(x - 2, y) {
                    borders += 1;
                    lighter += usize::from(light(x, y) > light(x - 2, y));
                }
            }
        }
        assert!(
            borders > SIZE as usize && lighter * 10 >= borders * 9,
            "{lighter} of {borders} border pixels lighter"
        );
    }
}
