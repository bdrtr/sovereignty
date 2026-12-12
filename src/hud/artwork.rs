//! The nations' artworks behind the menus (`docs/art/artworks.md`): a work of each nation's own
//! time — a page of a manuscript, an enamel — from The Metropolitan Museum of Art's public-domain
//! collection, `assets/ui/art/<nation>.jpg` (`tools/ui/artworks.py` makes them). The main menu
//! shows them in turn, the match settings the nation whose sheet is open.
//!
//! One is drawn at a time, filling the window as a cover does — the middle of the work, cut to the
//! window's shape — darkened so the words over it read, a darker veil at the window's edges. A
//! change of work goes down to the slate and up again on the new one.

use std::collections::BTreeMap;
use std::path::Path;

use gizmo::prelude::*;
use gizmo::renderer::components::Sprite;
use gizmo::renderer::sprite::{SpriteFilter, SpriteImageId};
use gizmo::ui::{BackgroundGradient, ZIndex};

use super::{node, place, BACKDROP_EDGE, BACKDROP_MIDDLE, MARKS};

/// Each nation's work, by the nation's id, with its size in pixels (a resource).
pub struct Artworks(BTreeMap<String, (SpriteImageId, Vec2)>);

impl Artworks {
    /// Every `<nation>.jpg` in `dir` (on disk or in the mounted pack). A work that does not load
    /// is left out and warned about: the menus show the slate in its place.
    pub fn load(renderer: &mut gizmo::renderer::Renderer, dir: &Path) -> Self {
        let mut works = BTreeMap::new();
        for file in gizmo::core::vfs::list(dir) {
            let Some(nation) = file.strip_suffix(".jpg") else {
                continue;
            };
            let path = dir.join(&file);
            match renderer.load_sprite_image_file(&path, SpriteFilter::Linear) {
                Ok(id) => {
                    let size = renderer
                        .sprites
                        .as_ref()
                        .and_then(|s| s.image_size(id))
                        .map_or(Vec2::ONE, |[w, h]| Vec2::new(w as f32, h as f32));
                    works.insert(nation.to_string(), (id, size));
                }
                Err(e) => tracing::warn!(work = %path.display(), "artwork not loaded: {e:?}"),
            }
        }
        if works.is_empty() {
            tracing::warn!(dir = %dir.display(), "no artworks; the menus show the slate alone");
        }
        tracing::info!(works = works.len(), "artworks loaded");
        Self(works)
    }

    /// The nations that have a work, in the data's order (by id).
    pub fn nations(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }
}

/// How dark a work is drawn behind a page, and on a nation's sheet: its colours times this, so the
/// words over it read.
const DIM: f32 = 0.34;
const DIM_SHEET: f32 = 0.45;
/// The veil over a sheet's work, under its words: dark where they are, at its left, thinner to
/// its right, where the work shows.
const SHEET_VEIL_LEFT: f32 = 0.88;
const SHEET_VEIL_RIGHT: f32 = 0.30;
/// Seconds a change of work takes down to the slate, and again up on the new one.
const FADE: f64 = 0.7;
/// How much of the veil over the work shows: the slate thin at the middle, nearly black at the
/// window's edges.
const VEIL_MIDDLE: f32 = 0.45;
const VEIL_EDGE: f32 = 0.85;
/// Under the HUD's panels: the work over the slate's layer, the veil over the work. (The work is a
/// picture on a node, drawn over its own layer's backgrounds: on the panels' layer it would lie
/// over them.)
const SLATE_LAYER: ZIndex = ZIndex(-3);
const VEIL_LAYER: ZIndex = ZIndex(-2);

/// The slate, a work on it and the veil over them, filling the window behind a page.
pub(super) struct Backdrop {
    slate: Entity,
    picture: Picture,
    veil: Entity,
}

impl Backdrop {
    pub(super) fn spawn(world: &mut World) -> Self {
        let slate = super::backdrop(world);
        world.add_component(slate, SLATE_LAYER);
        let picture = Picture::spawn(world, DIM);
        world.add_component(picture.node, SLATE_LAYER);
        let veil = node(world, Vec4::ZERO, 0.0);
        world.add_component(
            veil,
            BackgroundGradient::radial(
                Vec2::new(0.5, 0.42),
                BACKDROP_MIDDLE.truncate().extend(VEIL_MIDDLE),
                BACKDROP_EDGE.truncate().extend(VEIL_EDGE),
            ),
        );
        world.add_component(veil, VEIL_LAYER);
        Self {
            slate,
            picture,
            veil,
        }
    }

    /// Lays it over a `window` of layout pixels, showing `nation`'s work (none: the slate alone).
    pub(super) fn update(&mut self, world: &mut World, window: Vec2, nation: Option<&str>) {
        place(world, self.slate, Vec2::ZERO, window, true);
        place(world, self.veil, Vec2::ZERO, window, true);
        self.picture.update(world, Vec2::ZERO, window, true, nation);
    }

    /// Takes it off the screen.
    pub(super) fn despawn(self, world: &mut World) {
        for e in [self.slate, self.veil] {
            if let Some(e) = world.live(e) {
                world.despawn(e);
            }
        }
        self.picture.despawn(world);
    }
}

/// A nation's work on a box of the HUD, cut to cover it and darkened, fading from one nation's to
/// another's: down to nothing and up again.
pub(super) struct Picture {
    node: Entity,
    /// Over the work, on a sheet: words go over it, on its layer ([`MARKS`]).
    veil: Option<Entity>,
    dim: f32,
    /// The work drawn now and the one asked for, and when the fade between them began (set back
    /// so a fade asked for midway goes on from the light it had): while they differ the drawn one
    /// fades out; at the bottom of the fade the new one takes its place and fades in.
    drawn: Option<String>,
    wanted: Option<String>,
    since: f64,
}

impl Picture {
    /// A picture drawn at `dim` of its brightness, on the panels' layer: over the backgrounds of
    /// the boxes there, under their words.
    fn spawn(world: &mut World, dim: f32) -> Self {
        Self {
            node: node(world, Vec4::ZERO, 0.0),
            veil: None,
            dim,
            drawn: None,
            wanted: None,
            since: 0.0,
        }
    }

    /// A nation's sheet's: on the panels' layer, a veil over it darker at the left, for words over
    /// that on the veil's layer, [`MARKS`].
    pub(super) fn sheet(world: &mut World) -> Self {
        let mut picture = Self::spawn(world, DIM_SHEET);
        let veil = node(world, Vec4::ZERO, 0.0);
        world.add_component(
            veil,
            BackgroundGradient::horizontal(
                BACKDROP_EDGE.truncate().extend(SHEET_VEIL_LEFT),
                BACKDROP_EDGE.truncate().extend(SHEET_VEIL_RIGHT),
            ),
        );
        world.add_component(veil, MARKS);
        picture.veil = Some(veil);
        picture
    }

    /// Takes it off the screen.
    pub(super) fn despawn(self, world: &mut World) {
        for e in std::iter::once(self.node).chain(self.veil) {
            if let Some(e) = world.live(e) {
                world.despawn(e);
            }
        }
    }

    /// Lays it at `at`, `size` layout pixels, if `shown`, with `nation`'s work (none: nothing).
    pub(super) fn update(
        &mut self,
        world: &mut World,
        at: Vec2,
        size: Vec2,
        shown: bool,
        nation: Option<&str>,
    ) {
        let now = world
            .get_resource::<gizmo::core::time::Time>()
            .map_or(0.0, |t| t.elapsed());
        if self.wanted.as_deref() != nation {
            // From the light it has now: a change asked for mid-fade goes on from there.
            let light = if self.drawn.is_some() {
                self.light(now)
            } else {
                0.0
            };
            self.wanted = nation.map(str::to_string);
            if self.drawn.is_none() {
                self.drawn = self.wanted.clone();
            }
            self.since = if self.drawn == self.wanted {
                now - FADE - light * FADE
            } else {
                now - (1.0 - light) * FADE
            };
        }
        if self.drawn != self.wanted && now - self.since >= FADE {
            self.drawn = self.wanted.clone();
        }
        let light = self.light(now) as f32;
        place(world, self.node, at, size, shown);
        if let Some(veil) = self.veil {
            place(world, veil, at, size, shown);
        }
        let work = self.drawn.as_deref().and_then(|n| {
            world
                .get_resource::<Artworks>()
                .and_then(|a| a.0.get(n).copied())
        });
        show(
            world,
            self.node,
            work,
            size,
            Vec4::new(self.dim, self.dim, self.dim, light),
        );
    }

    /// How bright the drawn work is at `now`, 0 to 1: going down while another is wanted, coming
    /// up the fade after.
    fn light(&self, now: f64) -> f64 {
        let gone = now - self.since;
        if self.drawn == self.wanted {
            ((gone - FADE) / FADE).clamp(0.0, 1.0)
        } else {
            (1.0 - gone / FADE).clamp(0.0, 1.0)
        }
    }
}

/// Draws `work` on `e`, cut to cover a box `size` layout pixels, its colours times `color`; or
/// nothing.
fn show(
    world: &mut World,
    e: Entity,
    work: Option<(SpriteImageId, Vec2)>,
    size: Vec2,
    color: Vec4,
) {
    let Some((image, pixels)) = work else {
        world.remove_component::<Sprite>(e);
        return;
    };
    let uv = cover(pixels, size);
    if let Some(mut s) = world.query_mut::<&mut Sprite>().get_mut(e) {
        if s.image == image {
            if s.uv_rect != uv || s.color != color {
                s.uv_rect = uv;
                s.color = color;
            }
            return;
        }
    }
    world.remove_component::<Sprite>(e);
    let mut sprite = Sprite::screen(image, Vec2::ONE, Vec2::ZERO);
    sprite.uv_rect = uv;
    sprite.color = color;
    world.add_component(e, sprite);
}

/// The part of an image `size` pixels that covers a `window` of its shape: all of the image's
/// height or width, whichever the window's shape keeps, the other cut evenly at both ends.
fn cover(size: Vec2, window: Vec2) -> [f32; 4] {
    if size.x <= 0.0 || size.y <= 0.0 || window.x <= 0.0 || window.y <= 0.0 {
        return [0.0, 0.0, 1.0, 1.0];
    }
    let (image, room) = (size.x / size.y, window.x / window.y);
    if image > room {
        let across = room / image;
        [(1.0 - across) / 2.0, 0.0, (1.0 + across) / 2.0, 1.0]
    } else {
        let down = image / room;
        [0.0, (1.0 - down) / 2.0, 1.0, (1.0 + down) / 2.0]
    }
}

#[cfg(test)]
mod tests {
    use super::cover;
    use gizmo::prelude::Vec2;

    #[test]
    fn a_work_covers_the_window_cut_evenly_at_the_ends_its_shape_does_not_keep() {
        // A wide band in a 16:9 window: its whole height, the middle of its width.
        let [u0, v0, u1, v1] = cover(Vec2::new(2800.0, 1000.0), Vec2::new(1600.0, 900.0));
        assert_eq!((v0, v1), (0.0, 1.0));
        assert!((u1 - u0 - (16.0 / 9.0) / 2.8).abs() < 1e-5 && (u0 + u1 - 1.0).abs() < 1e-6);
        // A tall page: its whole width, the middle of its height.
        let [u0, v0, u1, v1] = cover(Vec2::new(1000.0, 1500.0), Vec2::new(1600.0, 900.0));
        assert_eq!((u0, u1), (0.0, 1.0));
        assert!((v1 - v0 - (1.0 / 1.5) / (16.0 / 9.0)).abs() < 1e-5);
        // Of the window's own shape, all of it.
        assert_eq!(
            cover(Vec2::new(1920.0, 1080.0), Vec2::new(1600.0, 900.0)),
            [0.0, 0.0, 1.0, 1.0]
        );
    }
}
