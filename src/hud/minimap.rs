//! The minimap (design document, section 11: "Sol alt: mini harita (sis, bölge sınırları ve
//! sahipleri, …)"), bottom left: the whole map on the engine's minimap (`gizmo::rts`), painted five
//! times a second, as the sight is —
//!
//! - the ground: grass, the water's two depths, the hills lighter;
//! - each held region tinted in its holder's colour;
//! - the viewer's fog: unexplored black, explored dimmed;
//! - the flag points, the buildings and the units as squares in their owners' colours: the
//!   viewer's always, another player's only where the viewer sees it — a building once seen as
//!   long as it is remembered, a start region's flag point once its ground is explored, a unit in a
//!   region the viewer's telegraph wires (`sim::telegraph`) wherever the fog lies;
//! - where the viewer is attacked (section 11: "saldırı uyarı noktaları"), a red ring beating
//!   while the fight goes on (`view::alerts`, as long as the HUD's edge arrow would point to it);
//! - the camera's view outlined.
//!
//! A click or a drag on it moves the camera there; a right click sends the selection there, as a
//! right click on that ground would. A press on it reaches neither the box nor the ground
//! (`gizmo::rts` keeps the pointer off the world over it).

use gizmo::prelude::*;
use gizmo::renderer::sprite::SpriteImageId;
use gizmo::rts::{
    MinimapArea, MinimapCanvas, MinimapPointer, OrderKind, OrderRequest, OrderTarget, Selection,
    SightState,
};
use gizmo::terrain::HeightField;

use crate::data::{Colour, GameData};
use crate::sim::map::MapSpec;
use crate::sim::region::{RegionKind, Regions};
use crate::sim::sight::Sight;
use crate::sim::{PlayerId, SimBuilding, SimClock, SimUnit, HZ};
use crate::view::Viewer;

/// The canvas, pixels square: shown at its own size, so a pixel is a pixel.
pub const SIZE: u32 = 200;
/// Its gap from the window's left and bottom edges, pixels.
pub const MARGIN: f32 = 14.0;
/// How often it is repainted: as often as the sight changes (`data/match.ron`'s `sight`).
const PAINTS_A_SECOND: u32 = 5;
/// How much of a held region's colour lies over the ground (of 255).
const TINT: u8 = 90;
/// The fog's three shades: unexplored, explored, in sight.
const SHADES: [u8; 3] = [0, 110, 255];
/// Squares' sizes, pixels.
const UNIT: u32 = 2;
const BUILDING: u32 = 4;
const FLAG: u32 = 3;
/// How much lighter each metre of a hill shows.
const HILL_LIGHT: f32 = 0.05;
/// The attack ring: its radii in turn, a size each painting, pixels, and its red.
const ALERT_RADII: [f32; 3] = [4.0, 6.5, 9.0];
const ALERT: [u8; 4] = [240, 64, 44, 255];

/// The image the minimap is shown through, made where the renderer is, before the map is chosen
/// (a resource): only its size in pixels is the minimap's own.
pub struct MinimapImage(pub SpriteImageId);

impl MinimapImage {
    /// A black image of the minimap's size.
    ///
    /// # Errors
    /// The renderer's, when it will not take the image.
    pub fn load(
        renderer: &mut gizmo::renderer::Renderer,
    ) -> Result<Self, gizmo::renderer::sprite::SpriteError> {
        let area = MinimapArea::centred(Vec2::ONE, SIZE, SIZE).expect("a size above 0");
        Ok(Self(gizmo::rts::minimap_image(renderer, &area)?))
    }
}

/// The step it was last painted at (a resource).
struct Painted(Option<u64>);

/// Its frame, a HUD panel (a resource).
struct Frame(Entity);

impl Frame {
    fn place(&self, world: &mut World, at: Vec2, size: Vec2) {
        let (at, size) = (at - FRAME, size + 2.0 * FRAME);
        super::place(world, self.0, at, size, true);
    }
}

/// How far its glass frame stands out round it, pixels.
const FRAME: f32 = 8.0;

/// Where it stands in a window of `window` pixels: its top-left and size.
fn rect(window: Vec2) -> (Vec2, Vec2) {
    let size = Vec2::splat(SIZE as f32);
    (Vec2::new(MARGIN, window.y - MARGIN - size.y), size)
}

/// The window pixels its right edge reaches, for the panels beside it.
pub fn right_edge() -> f32 {
    MARGIN + SIZE as f32 + FRAME
}

/// Puts a minimap of `map` on screen, its ground painted. Nothing without its image (a windowless
/// run).
pub(super) fn spawn(world: &mut World, window: Vec2, map: &MapSpec) {
    let Some(image) = world.get_resource::<MinimapImage>().map(|m| m.0) else {
        return;
    };
    let area = MinimapArea::centred(Vec2::splat(map.size), SIZE, SIZE).expect("a map has a size");
    let (at, size) = rect(window);
    // The frame first, so the picture lies over it.
    let frame = Frame(super::panel(world));
    frame.place(world, at, size);
    let node = gizmo::rts::minimap_spawn(world, image, area, at, size);
    // (in the safe area, as the HUD's panels are)
    world.add_component(node, gizmo::ui::SafeAreaRoot);
    let ground = ground(
        world.get_resource::<GameData>().as_deref(),
        map,
        world.get_resource::<HeightField>().map(|f| f.clone()),
    );
    if let Some(mut minimap) = world.get_resource_mut::<gizmo::rts::Minimap>() {
        minimap.canvas_mut().set_base(ground);
    }
    world.insert_resource(frame);
    world.insert_resource(Painted(None));
}

/// The ground's colour at a point: the terrain swatches of `data`'s palette, the water's by its
/// depth, lighter up a hill of `field`. The match settings' map preview paints its ground so too.
pub(super) fn ground(
    data: Option<&GameData>,
    map: &MapSpec,
    field: Option<HeightField>,
) -> impl FnMut(Vec2) -> [u8; 4] + use<> {
    let swatch = |name: &str| {
        data.and_then(|d| {
            d.palette
                .terrain
                .iter()
                .find(|s| s.name == name)
                .map(|s| s.colour)
        })
        .unwrap_or(Colour {
            r: 126,
            g: 138,
            b: 90,
        })
    };
    let (grass, shallow, deep) = (
        swatch("grass"),
        swatch("shallow_water"),
        swatch("deep_water"),
    );
    let map = map.clone();
    move |p: Vec2| {
        let c = match map.surface_at(p.x, p.y) {
            gizmo::ai::Surface::Land => grass,
            gizmo::ai::Surface::Deep => deep,
            _ => shallow,
        };
        let light = 1.0
            + field
                .as_ref()
                .map_or(0.0, |f| f.height_at(p.x, p.y).max(0.0))
                * HILL_LIGHT;
        let lift = |v: u8| (f32::from(v) * light).min(255.0) as u8;
        [lift(c.r), lift(c.g), lift(c.b), 255]
    }
}

/// Its input this frame: where a click on it looks, and where a right click on it sends the
/// selection. Before `rts_frame`.
pub fn input(world: &mut World) -> MinimapPointer {
    if world.get_resource::<gizmo::rts::Minimap>().is_none() {
        return MinimapPointer::default();
    }
    if world.get_resource::<WindowInfo>().is_some() {
        let (at, size) = rect(super::room(world).size);
        gizmo::rts::minimap_place(world, at, size);
        if let Some(frame) = world.remove_resource::<Frame>() {
            frame.place(world, at, size);
            world.insert_resource(frame);
        }
    }
    gizmo::rts::minimap_input(world)
}

/// A right click on it as the order a right click on that ground gives the selection.
pub fn order(world: &World, pointer: &MinimapPointer, queued: bool) -> Option<OrderRequest> {
    let at = pointer.order?;
    let units: Vec<Entity> = world.get_resource::<Selection>()?.entities().to_vec();
    (!units.is_empty()).then_some(OrderRequest {
        units,
        kind: OrderKind::Smart,
        target: Some(OrderTarget::Ground(at)),
        queued,
    })
}

/// Repaints it as often as the sight changes, and shows it with the camera's view outlined. After
/// the camera has moved this frame.
pub(super) fn update(world: &mut World) {
    if world.get_resource::<gizmo::rts::Minimap>().is_none() {
        return;
    }
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let every = u64::from((HZ / PAINTS_A_SECOND).max(1));
    let Some(last) = world.get_resource::<Painted>().map(|p| p.0) else {
        return;
    };
    if last.is_none_or(|last| step / every != last / every) {
        gizmo::rts::minimap_paint(world, paint);
        world.insert_resource(Painted(Some(step)));
    }
    gizmo::rts::minimap_show(world);
}

fn paint(canvas: &mut MinimapCanvas, world: &World) {
    let Some(data) = world.get_resource::<GameData>() else {
        return;
    };
    let me = world.get_resource::<Viewer>().map(|v| v.player);
    let colour = |p: PlayerId| {
        let c = data.palette.players[usize::from(p.0) % data.palette.players.len()].colour;
        [c.r, c.g, c.b, 255]
    };
    let sight = world.get_resource::<Sight>();
    let sight = sight.as_deref();
    let mine = me.filter(|p| sight.is_some_and(|s| usize::from(p.0) < s.0.players()));
    let seen = |at: Vec2| match (mine, sight) {
        (Some(p), Some(s)) => s.state(p, at),
        _ => SightState::Visible,
    };
    // Held regions in their holders' colours.
    if let Some(regions) = world.get_resource::<Regions>() {
        canvas.tint(|p| {
            let holder = regions
                .at(p)
                .and_then(|id| regions.list.iter().find(|r| r.id == id))
                .and_then(|r| r.owner);
            holder.map_or([0; 4], |h| {
                let [r, g, b, _] = colour(h);
                [r, g, b, TINT]
            })
        });
    }
    // The fog.
    if let (Some(p), Some(s)) = (mine, sight) {
        canvas.shade_sight(&s.0, usize::from(p.0), SHADES);
    }
    // Flag points: their holders' colours, pale while no one holds them. Another player's start
    // region's only once its ground is explored: it would give their base away.
    if let Some(regions) = world.get_resource::<Regions>() {
        for r in &regions.list {
            let home = matches!(r.kind, RegionKind::Start(p) if Some(p) != me);
            if !home || seen(r.centre) != SightState::Unexplored {
                canvas.icon(r.centre, FLAG, r.owner.map_or([235, 230, 215, 255], colour));
            }
        }
    }
    let flat = |t: &Transform| Vec2::new(t.position.x, t.position.z);
    // Buildings: the viewer's, and another's in sight or once seen.
    let remembered = world.get_resource::<crate::view::Remembered>();
    let remembered = remembered.as_deref();
    for (b, t) in world.query::<(&SimBuilding, &Transform)>().iter() {
        let at = flat(t);
        let shown = Some(b.owner) == me
            || seen(at) == SightState::Visible
            || remembered.is_some_and(|r| r.knows(b.id));
        if shown {
            canvas.icon(at, BUILDING, colour(b.owner));
        }
    }
    // Units: the viewer's, and another's in sight or in a region the viewer has wired.
    let wired = me
        .map(|p| crate::sim::telegraph::wired(world, p))
        .unwrap_or_default();
    let regions = world.get_resource::<Regions>();
    let reported = |at: Vec2| {
        !wired.is_empty()
            && regions
                .as_ref()
                .and_then(|r| r.at(at))
                .is_some_and(|id| wired.contains(&id))
    };
    for (u, t) in world.query::<(&SimUnit, &Transform)>().iter() {
        let at = flat(t);
        let covered = me.is_some_and(|m| crate::sim::cover::hides(world, m, u.id));
        if Some(u.owner) == me || (!covered && (seen(at) == SightState::Visible || reported(at))) {
            canvas.icon(at, UNIT, colour(u.owner));
        }
    }
    // Where the viewer is attacked, over all.
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let alert = world
        .get_resource::<crate::view::alerts::Alerts>()
        .and_then(|a| a.latest());
    if let Some(alert) =
        alert.filter(|a| step.saturating_sub(a.last) <= super::attack::LIVE_S * u64::from(HZ))
    {
        let beat = (step / u64::from((HZ / PAINTS_A_SECOND).max(1))) as usize % ALERT_RADII.len();
        let metres = ALERT_RADII[beat] * canvas.area().size().x / canvas.area().width() as f32;
        let ring: Vec<Vec2> = (0..=12)
            .map(|i| alert.at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.0) * metres)
            .collect();
        for pair in ring.windows(2) {
            canvas.line(pair[0], pair[1], ALERT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{setup, step, Scenario};

    const ME: PlayerId = PlayerId(0);

    fn duel() -> World {
        let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        data.rules.waves.clear();
        let mut world = World::new();
        let scenario = Scenario::test_duel();
        setup(&mut world, data, &scenario).expect("the duel sets up");
        world.insert_resource(Viewer { player: ME });
        world.insert_resource(MinimapImage(SpriteImageId::placeholder(0)));
        spawn(&mut world, Vec2::new(1280.0, 720.0), &scenario.map);
        world
    }

    fn pixel(world: &World, at: Vec2) -> [u8; 4] {
        world
            .get_resource::<gizmo::rts::Minimap>()
            .unwrap()
            .canvas()
            .pixel_at_world(at)
            .unwrap()
    }

    fn first(world: &World, owner: PlayerId, kind: &str) -> Entity {
        world
            .query::<(Entity, &SimUnit)>()
            .iter()
            .find(|(_, u)| u.owner == owner && u.kind == kind)
            .map(|(e, _)| e)
            .unwrap()
    }

    fn frame(world: &mut World) {
        for _ in 0..HZ / PAINTS_A_SECOND {
            step(world);
        }
        update(world);
    }

    #[test]
    fn it_shows_the_viewers_own_and_an_enemy_only_in_sight() {
        let mut world = duel();
        frame(&mut world);
        let blue = {
            let c = world.get_resource::<GameData>().unwrap().palette.players[0].colour;
            [c.r, c.g, c.b, 255]
        };
        let base = Scenario::test_duel().players[0].base;
        assert_eq!(
            pixel(&world, base),
            blue,
            "the town center, in its owner's colour"
        );
        assert_eq!(
            pixel(&world, Vec2::new(60.0, 60.0)),
            [0, 0, 0, 255],
            "never seen: black"
        );
        let theirs_base = Scenario::test_duel().players[1].base;
        assert_eq!(
            pixel(&world, theirs_base),
            [0, 0, 0, 255],
            "their base, flag point and all, unexplored: black"
        );
        // An enemy scout far from the viewer's eyes is not drawn; near the viewer's scout, it is.
        let (theirs, mine) = (
            first(&world, PlayerId(1), "scout"),
            first(&world, ME, "scout"),
        );
        let spot = Vec2::new(-30.0, 0.0);
        let stand = |world: &mut World, e: Entity, at: Vec2| {
            world
                .query_mut::<&mut Transform>()
                .get_mut(e)
                .unwrap()
                .position = Vec3::new(at.x, 0.0, at.y);
            if let Some(mut a) = world.query_mut::<&mut gizmo::ai::NavAgent>().get_mut(e) {
                a.target = None;
            }
        };
        stand(&mut world, theirs, spot);
        frame(&mut world);
        let red = {
            let c = world.get_resource::<GameData>().unwrap().palette.players[1].colour;
            [c.r, c.g, c.b, 255]
        };
        assert_ne!(pixel(&world, spot), red, "out of sight");
        stand(&mut world, mine, spot + Vec2::new(-6.0, 0.0));
        stand(&mut world, theirs, spot);
        frame(&mut world);
        assert_eq!(pixel(&world, spot), red, "in sight");
    }

    #[test]
    fn a_telegraph_tower_reports_an_enemy_in_its_region_under_the_fog() {
        let mut world = duel();
        frame(&mut world);
        let base = Scenario::test_duel().players[0].base;
        let home = world.get_resource::<Regions>().unwrap().at(base).unwrap();
        // A spot of the viewer's home region out of their sight.
        let hidden = {
            let regions = world.get_resource::<Regions>().unwrap();
            let sight = world.get_resource::<Sight>().unwrap();
            (0..400)
                .map(|k| {
                    base + Vec2::new((k % 20) as f32 * 4.0 - 40.0, (k / 20) as f32 * 4.0 - 40.0)
                })
                .find(|p| {
                    regions.at(*p) == Some(home)
                        && sight.state(ME, *p) != SightState::Visible
                        && p.distance(base) > 20.0
                })
                .expect("a hidden spot at home")
        };
        let theirs = first(&world, PlayerId(1), "scout");
        world
            .query_mut::<&mut Transform>()
            .get_mut(theirs)
            .unwrap()
            .position = Vec3::new(hidden.x, 0.0, hidden.y);
        if let Some(mut a) = world
            .query_mut::<&mut gizmo::ai::NavAgent>()
            .get_mut(theirs)
        {
            a.target = None;
        }
        frame(&mut world);
        let red = {
            let c = world.get_resource::<GameData>().unwrap().palette.players[1].colour;
            [c.r, c.g, c.b, 255]
        };
        assert_ne!(pixel(&world, hidden), red, "under the fog");
        let def = world.get_resource::<GameData>().unwrap().buildings["telegraph_tower"].clone();
        let spots = (0..16).map(|k| base + Vec2::from_angle(k as f32 * 0.4) * 12.0);
        let placed = spots
            .filter_map(|at| crate::sim::spawn_building_for_tests(&mut world, &def, ME, at))
            .next();
        assert!(
            placed.is_some(),
            "open ground for the tower by the town center"
        );
        frame(&mut world);
        assert_eq!(pixel(&world, hidden), red, "reported by the telegraph");
    }

    #[test]
    fn an_attack_is_ringed_in_red_while_the_fight_goes_on() {
        let mut world = duel();
        let spot = Vec2::new(-30.0, 10.0);
        let ringed = |world: &World| {
            let canvas = *world
                .get_resource::<gizmo::rts::Minimap>()
                .unwrap()
                .canvas()
                .area();
            let px = canvas.size().x / canvas.width() as f32;
            (-12..=12)
                .flat_map(|x| (-12..=12).map(move |y| spot + Vec2::new(x as f32, y as f32) * px))
                .any(|at| pixel(world, at) == ALERT)
        };
        frame(&mut world);
        assert!(!ringed(&world), "no attack, no ring");
        let now = world.get_resource::<SimClock>().unwrap().step;
        let mut alerts = crate::view::alerts::Alerts::default();
        alerts.hurt_for_test(spot, now, false);
        world.insert_resource(alerts);
        frame(&mut world);
        assert!(ringed(&world), "ringed while it goes on");
        for _ in 0..(super::super::attack::LIVE_S + 1) * u64::from(PAINTS_A_SECOND) {
            frame(&mut world);
        }
        assert!(!ringed(&world), "quiet: the ring goes");
    }
}
