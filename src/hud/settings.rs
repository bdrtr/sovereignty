//! The settings menu (roadmap, phase 7: "Ayarlar menüsü: ses, grafik kalitesi, dil, kontroller"):
//! the player's own settings (`crate::prefs`), on a panel over everything, from the match settings
//! screen as from a match.
//!
//! A cog at the window's top right (the strip's right end, [`super::strip::menu_box`]) or F9
//! opens it; F9, Escape or Close shuts it. Two columns: the sound's — every channel and all of
//! them together, each a slider — and the rest: the graphics quality, the language, the camera's
//! speed (a slider) and whether the screen's edge pans it, each a button showing its value that a
//! click moves on; then "Controls", which opens the F1 panel (in a match, with a keyboard). A
//! change is heard, seen and read at once; it is kept when a slider is let go or a button clicked.
//! The match stops under it while it is open (`app`), dimmed behind a veil that also keeps the
//! pointer off what is under it. Beside Close, in a match, the way out (the owner's wish, 2026-12-09: "oyunu terk et, ana
//! menüye git"): "Main menu" while a replay is watched, in the tutorial or once the player's match
//! is over (`super::may_leave`); while it is still played, "Leave the match", which asks again
//! and then gives it up and goes to the main menu once the surrender is in (so the replay is kept
//! with it). On the desktop, in a match, "Quit" closes the game — asking again while it is played.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::renderer::components::TextAnchor;
use gizmo::ui::{Slider, ZIndex};

use super::{
    bare_button, button, clicked, label, node, place, pointed_at, raise, set_fill, set_icon,
    set_text, thick_panel, Button, Fonts, BUTTON_FILL, HOVER,
};
use crate::lang;
use crate::prefs::{self, Graphics, Prefs, CAMERA_SPEEDS};

/// The keys that open it and shut it.
const KEY: &str = "f9";
const SHUT: &str = "escape";
/// Over everything the HUD opens; the cog over it again.
const MENU: ZIndex = ZIndex(4);
const MENU_TOP: ZIndex = ZIndex(5);
/// The cog's drawing, `assets/ui/frame/settings@64.png` (`tools/ui/gear.py`).
const COG: &str = "settings";

/// A column's width, and its names' within it; the gap between and round the columns; the title's
/// band; the room under the last row.
const COLUMN: f32 = 310.0;
const NAME: f32 = 136.0;
const GAP: f32 = 22.0;
const TITLE: f32 = 58.0;
const PAD: f32 = 18.0;
/// A row's height and the gap under it: with a mouse, and with a finger (64 px is 48 dp at the touch
/// screen's least scale).
const ROW: (f32, f32) = (40.0, 8.0);
const ROW_TOUCH: (f32, f32) = (64.0, 6.0);
/// The width of Close and the buttons beside it.
const CLOSE: f32 = 180.0;
/// The veil over the screen behind the open menu.
const VEIL: Vec4 = Vec4::new(0.0, 0.0, 0.0, 0.45);
/// A slider's fill: the accent, darkened under its words.
const FILL: Vec4 = Vec4::new(0.1470, 0.0887, 0.0194, 0.92);

/// What a row sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Setting {
    Master,
    Music,
    Effects,
    Interface,
    Voices,
    Graphics,
    Language,
    CameraSpeed,
    EdgePan,
    Controls,
}

/// The two columns, top to bottom.
const COLUMNS: [[Setting; 5]; 2] = [
    [
        Setting::Master,
        Setting::Music,
        Setting::Effects,
        Setting::Interface,
        Setting::Voices,
    ],
    [
        Setting::Graphics,
        Setting::Language,
        Setting::CameraSpeed,
        Setting::EdgePan,
        Setting::Controls,
    ],
];

impl Setting {
    /// Its name's key; `None` for one that is a button of its own.
    fn name(self) -> Option<&'static str> {
        Some(match self {
            Self::Master => "settings.name.master",
            Self::Music => "settings.name.music",
            Self::Effects => "settings.name.effects",
            Self::Interface => "settings.name.interface",
            Self::Voices => "settings.name.voices",
            Self::Graphics => "settings.name.graphics",
            Self::Language => "settings.name.language",
            Self::CameraSpeed => "settings.name.camera_speed",
            Self::EdgePan => "settings.name.edge_pan",
            Self::Controls => return None,
        })
    }

    /// Where its slider stands for `prefs`, `0..=1`; `None` for a button.
    fn level(self, prefs: &Prefs) -> Option<f32> {
        let v = &prefs.volume;
        Some(match self {
            Self::Master => v.master,
            Self::Music => v.music,
            Self::Effects => v.effects,
            Self::Interface => v.interface,
            Self::Voices => v.voices,
            Self::CameraSpeed => {
                (prefs.camera_speed - CAMERA_SPEEDS.0) / (CAMERA_SPEEDS.1 - CAMERA_SPEEDS.0)
            }
            _ => return None,
        })
    }

    /// `prefs` with its slider at `level`.
    fn set_level(self, prefs: &mut Prefs, level: f32) {
        let v = &mut prefs.volume;
        match self {
            Self::Master => v.master = level,
            Self::Music => v.music = level,
            Self::Effects => v.effects = level,
            Self::Interface => v.interface = level,
            Self::Voices => v.voices = level,
            // (to the tenth: a slider's step is a twentieth of its length)
            Self::CameraSpeed => {
                prefs.camera_speed =
                    ((CAMERA_SPEEDS.0 + level * (CAMERA_SPEEDS.1 - CAMERA_SPEEDS.0)) * 10.0).round()
                        / 10.0
            }
            _ => {}
        }
    }

    /// `prefs` moved on by a click: the next quality, the next language (the system's, then each
    /// the game speaks), the edge's panning on or off.
    fn next(self, prefs: &mut Prefs) {
        match self {
            Self::Graphics => prefs.graphics = prefs.graphics.next(),
            Self::Language => {
                let at = prefs
                    .language
                    .as_deref()
                    .and_then(|l| lang::LANGUAGES.iter().position(|&k| k == l));
                prefs.language = match at {
                    None => Some(lang::LANGUAGES[0].to_string()),
                    Some(i) => lang::LANGUAGES.get(i + 1).map(|l| l.to_string()),
                };
            }
            Self::EdgePan => prefs.edge_pan = !prefs.edge_pan,
            _ => {}
        }
    }

    /// What its control says for `prefs`.
    fn shown(self, world: &World, prefs: &Prefs) -> String {
        let on_off = |on: bool| lang::text(world, if on { "settings.on" } else { "settings.off" });
        match self {
            Self::CameraSpeed => lang::text_with(
                world,
                "settings.times",
                &[(
                    "n",
                    &lang::number(world, format!("{:.1}", prefs.camera_speed)),
                )],
            ),
            Self::Graphics => lang::text(
                world,
                match prefs.graphics {
                    Graphics::Low => "settings.graphics.low",
                    Graphics::Medium => "settings.graphics.medium",
                    Graphics::High => "settings.graphics.high",
                },
            ),
            Self::Language => match &prefs.language {
                Some(l) => lang::text(world, &format!("settings.language.{l}")),
                None => lang::text_with(
                    world,
                    "settings.language.system",
                    &[(
                        "language",
                        &lang::text(world, &format!("settings.language.{}", lang::system())),
                    )],
                ),
            },
            Self::EdgePan => on_off(prefs.edge_pan),
            Self::Controls => lang::text(world, "settings.controls"),
            _ => self.level(prefs).map_or_else(String::new, |l| {
                lang::text_with(
                    world,
                    "settings.percent",
                    &[("n", &format!("{:.0}", l * 100.0))],
                )
            }),
        }
    }
}

/// The menu (a resource): its cog, the veil, its panel, a name and a control for each setting,
/// Close.
pub struct SettingsMenu {
    cog: Entity,
    veil: Entity,
    panel: Entity,
    title: Entity,
    rows: Vec<(Setting, Entity, Button)>,
    close: Button,
    /// Out of the match to the main menu; out of the game.
    leave: Button,
    quit: Button,
    /// The button that asks again before it does what it says, clicked once.
    armed: Option<Entity>,
    /// The player gave the match up to leave it: to the main menu once it is over for them.
    leaving: bool,
    open: bool,
}

/// Whether the desktop's Quit is offered: a page or a phone's app is not quit from inside it.
const QUITS: bool = !cfg!(any(target_arch = "wasm32", target_os = "android"));

/// Puts the menu's cog on screen, once: on the match settings screen, and in a match.
pub fn spawn(world: &mut World, fonts: Fonts) {
    if world.get_resource::<SettingsMenu>().is_some() {
        return;
    }
    let cog = bare_button(world);
    set_icon(world, cog, Some(COG));
    // (over the veil too: it shuts the menu it opened)
    raise(world, &[cog], MENU_TOP);
    let veil = node(world, VEIL, 0.0);
    let panel = thick_panel(world);
    let title = label(world, fonts.heading, 24.0, TextAnchor::Center);
    let mut nodes = vec![veil, panel, title];
    let prefs = prefs::get(world);
    let rows: Vec<(Setting, Entity, Button)> = COLUMNS
        .iter()
        .flatten()
        .map(|&setting| {
            let name = label(world, fonts.body, 17.0, TextAnchor::CenterLeft);
            let (b, text) = button(world, fonts.body, 17.0);
            if let Some(level) = setting.level(&prefs) {
                world.add_component(b, Slider::new(level).with_fill(FILL));
            }
            nodes.extend([name, b, text]);
            (setting, name, (b, text))
        })
        .collect();
    let close = button(world, fonts.body, 18.0);
    let leave = button(world, fonts.body, 18.0);
    let quit = button(world, fonts.body, 18.0);
    nodes.extend([close.0, close.1, leave.0, leave.1, quit.0, quit.1]);
    raise(world, &nodes, MENU);
    world.insert_resource(SettingsMenu {
        cog,
        veil,
        panel,
        title,
        rows,
        close,
        leave,
        quit,
        armed: None,
        leaving: false,
        open: false,
    });
}

/// Opens the menu: the main menu's Settings.
pub fn open(world: &mut World) {
    if let Some(mut menu) = world.get_resource_mut::<SettingsMenu>() {
        menu.open = true;
    }
}

/// Whether the menu is open (for `--test`).
pub fn is_open(world: &World) -> bool {
    world.get_resource::<SettingsMenu>().is_some_and(|m| m.open)
}

/// The match's way out, Leave the match or Main menu, for `--test` to click.
pub fn leave_button(world: &World) -> Option<Entity> {
    world.get_resource::<SettingsMenu>().map(|m| m.leave.0)
}

/// The cog, and each setting's control by its name's key, for `--test` to click.
pub fn controls(world: &World) -> Option<(Entity, Vec<(&'static str, Entity)>)> {
    let menu = world.get_resource::<SettingsMenu>()?;
    Some((
        menu.cog,
        menu.rows
            .iter()
            .filter_map(|(s, _, (b, _))| s.name().map(|n| (n, *b)))
            .collect(),
    ))
}

/// Opens and shuts the menu, lays it out, and changes the player's settings as its controls are
/// used. Does nothing before [`spawn`].
pub fn update(world: &mut World) {
    let Some(mut menu) = world.remove_resource::<SettingsMenu>() else {
        return;
    };
    let window = super::room(world).size;
    let touch = super::touch_first(world);
    let just = |name: &str| {
        world
            .get_resource::<Input>()
            .is_some_and(|i| code_from_name(name).is_some_and(|k| i.is_key_just_pressed(k)))
    };
    let (key, shut) = (just(KEY), just(SHUT));
    let (cog_at, cog_size) = super::strip::menu_box(window, touch);
    place(world, menu.cog, cog_at, cog_size, true);
    set_fill(
        world,
        menu.cog,
        if menu.open || pointed_at(world, menu.cog) {
            HOVER
        } else {
            BUTTON_FILL
        },
    );
    if key || clicked(world, menu.cog) || (menu.open && (shut || clicked(world, menu.close.0))) {
        menu.open = !menu.open;
        menu.armed = None;
        tracing::debug!(open = menu.open, "settings menu");
    }
    // Given up to leave: to the main menu once the surrender is in.
    if menu.leaving && super::may_leave(world) {
        menu.leaving = false;
        world.insert_resource(super::LeaveAsked);
    }

    let (at, size, (row, row_gap)) = panel_box(window, touch);
    let open = menu.open;
    place(world, menu.veil, Vec2::ZERO, window, open);
    place(world, menu.panel, at, size, open);
    place(world, menu.title, at, Vec2::new(size.x, TITLE), open);
    let title = lang::text(world, "settings.title");
    set_text(world, menu.title, &title);

    // (the F1 panel is a match's, for a keyboard)
    let controls_there = world.get_resource::<super::Hud>().is_some() && !touch;
    let mut prefs = prefs::get(world);
    let mut keep = false;
    let mut show_controls = false;
    for (i, &(setting, name, (b, text))) in menu.rows.iter().enumerate() {
        let (column, line) = (i / 5, i % 5);
        let cell = at
            + Vec2::new(
                GAP + column as f32 * (COLUMN + GAP),
                TITLE + line as f32 * (row + row_gap),
            );
        let shown = open && (setting != Setting::Controls || controls_there);
        let named = setting.name().map(|key| lang::text(world, key));
        place(
            world,
            name,
            cell,
            Vec2::new(NAME, row),
            shown && named.is_some(),
        );
        set_text(world, name, named.as_deref().unwrap_or_default());
        let (b_at, b_size) = if named.is_some() {
            (cell + Vec2::new(NAME, 0.0), Vec2::new(COLUMN - NAME, row))
        } else {
            (cell, Vec2::new(COLUMN, row))
        };
        place(world, b, b_at, b_size, shown);
        place(world, text, b_at, b_size, shown);
        if !shown {
            continue;
        }
        match world.query::<&Slider>().get(b).copied() {
            Some(slider) => {
                if slider.just_changed() {
                    setting.set_level(&mut prefs, slider.value);
                }
                keep |= slider.just_released() || (slider.just_changed() && !slider.is_dragging());
                // Where the settings are, when it is not being moved: read from the save, or changed
                // by its neighbours' keys.
                let level = setting.level(&prefs).unwrap_or(slider.value);
                if !slider.is_dragging() && (slider.value - level).abs() > 1e-4 {
                    if let Some(mut s) = world.query_mut::<&mut Slider>().get_mut(b) {
                        s.value = level;
                    }
                }
                set_fill(world, b, BUTTON_FILL);
            }
            None => {
                set_fill(
                    world,
                    b,
                    if pointed_at(world, b) {
                        HOVER
                    } else {
                        BUTTON_FILL
                    },
                );
                if clicked(world, b) {
                    match setting {
                        Setting::Controls => show_controls = true,
                        _ => {
                            setting.next(&mut prefs);
                            keep = true;
                        }
                    }
                }
            }
        }
        let words = setting.shown(world, &prefs);
        set_text(world, text, &words);
    }
    // Close, and beside it the ways out: of the match (in one) and of the game (on the desktop).
    let in_match = world.get_resource::<super::Hud>().is_some();
    let free = super::may_leave(world);
    let at_stake = in_match && !free && !menu.leaving;
    let buttons = [
        (menu.close, true, "settings.close", "settings.close"),
        (
            menu.leave,
            in_match && !menu.leaving,
            if free {
                "menu.main_menu"
            } else {
                "menu.leave_match"
            },
            "menu.leave_sure",
        ),
        // (the main menu has its own)
        (menu.quit, QUITS && in_match, "menu.quit", "menu.quit_sure"),
    ];
    let count = buttons.iter().filter(|(_, there, ..)| *there).count() as f32;
    let mut b_at = at
        + Vec2::new(
            (size.x - count * CLOSE - (count - 1.0) * GAP) / 2.0,
            TITLE + 5.0 * (row + row_gap),
        );
    let mut chosen = None;
    for ((b, text), there, key, sure) in buttons {
        let shown = open && there;
        place(world, b, b_at, Vec2::new(CLOSE, row), shown);
        place(world, text, b_at, Vec2::new(CLOSE, row), shown);
        if there {
            b_at.x += CLOSE + GAP;
        }
        set_fill(
            world,
            b,
            if pointed_at(world, b) || menu.armed == Some(b) {
                HOVER
            } else {
                BUTTON_FILL
            },
        );
        let words = lang::text(world, if menu.armed == Some(b) { sure } else { key });
        set_text(world, text, &words);
        if shown && b != menu.close.0 && clicked(world, b) {
            // What gives a match up asks again first.
            if at_stake && menu.armed != Some(b) {
                menu.armed = Some(b);
            } else {
                chosen = Some(b);
            }
        }
    }
    if chosen == Some(menu.leave.0) {
        menu.open = false;
        menu.armed = None;
        if free {
            world.insert_resource(super::LeaveAsked);
        } else {
            tracing::info!("the player leaves the match: they give it up first");
            crate::control::surrender(world);
            menu.leaving = true;
        }
    } else if chosen == Some(menu.quit.0) {
        tracing::info!(in_match, "the player quits the game");
        world.insert_resource(gizmo::core::window::AppExit);
    }

    if prefs != prefs::get(world) {
        tracing::debug!(?prefs, "a setting changed");
        world.insert_resource(prefs);
    }
    if keep {
        prefs::keep(world);
    }
    if show_controls {
        menu.open = false;
        if let Some(mut hud) = world.get_resource_mut::<super::Hud>() {
            hud.help.show();
        }
    }
    world.insert_resource(menu);
}

/// Where the panel goes in a `window` of layout pixels, how large it is, and its rows' height and
/// the gap under each.
fn panel_box(window: Vec2, touch: bool) -> (Vec2, Vec2, (f32, f32)) {
    let (row, row_gap) = if touch { ROW_TOUCH } else { ROW };
    let size = Vec2::new(
        2.0 * COLUMN + 3.0 * GAP,
        TITLE + 6.0 * (row + row_gap) + PAD,
    );
    (
        ((window - size) / 2.0).max(Vec2::ZERO),
        size,
        (row, row_gap),
    )
}

#[cfg(test)]
mod tests;
