//! What is heard (design document, section 10, "Ses"): the engine's channels — `music`, `sfx`,
//! `ui`, `voice` — with the battle's sounds placed where they happen, and an attack off the screen
//! announced.
//!
//! - **The battle** (`sfx`): every burst the view shows ([`crate::view::Bursts`]) is heard where it is —
//!   a blow on a unit or a building, a unit falling, a ship going down, a building finished or
//!   collapsing — and every shot loosed in sight: a bow, a gun, a cannon or a siege engine's arm,
//!   by what loosed it. Only where the viewer sees, as the bursts are: a sound never tells what
//!   the fog hides. The ears hang over the point the camera looks at, set apart as far as a third
//!   of its height, so a fight on the left of the screen is heard on the left; the higher the
//!   camera, the further they are from the ground.
//! - **The interface** (`ui`): a click on the HUD; the war horn when the HUD says an attack is
//!   under way off the screen; and with what the HUD says of the match — a dull "no" with an order
//!   refused, a chime with good news (a region taken, a tutorial step done), a brass call with a
//!   new age, a low bell with bad news (a region lost, a rival near winning) ([`cue`]).
//! - **The music** (`music`): the viewer's nation's, by how the match goes for them — calm, in
//!   battle, won or lost ([`music`]).
//! - **The units** (`voice`): those of the viewer's nation answer them, in its own language, when
//!   picked and when ordered ([`mod@voice`]). None is recorded yet.
//!
//! The sounds are `assets/audio/sfx/<cue>_<n>.ogg`, made by `tools/audio/sfx.py`; each play takes
//! one of a cue's takes and a slightly different pitch, and a cue does not start again within its
//! gap, so a hundred blows a second are a battle and not a buzz. Without an output device (a test,
//! a server, a machine with no sound card) nothing is played and the bursts are let go.
//!
//! Only a game in a window hears ([`want`]), and the device opens when its first match or replay
//! starts, not before: a browser keeps a sound device opened before the player's first click
//! silent for good, and the Start button is that click.

mod music;
pub mod voice;

use std::collections::BTreeMap;

use gizmo::audio::{AudioManager, Mixer, PlayOptions};
use gizmo::prelude::*;

use crate::prefs::{Prefs, Volume};
use crate::view::{Burst, Bursts, Shot};

/// What is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cue {
    /// A blow or an arrow landing on a unit.
    Clash,
    /// A blow, an arrow or a shot landing on a building.
    Thunk,
    /// A bow or a tower loosing an arrow.
    Arrow,
    /// A matchlock or a rifle.
    Musket,
    /// A cannon or a field gun.
    Cannon,
    /// A siege engine's arm: a mangonel, a siege ship.
    Catapult,
    /// A unit falling.
    Fall,
    /// A building collapsing.
    Collapse,
    /// A ship going down.
    Splash,
    /// A building finished.
    Built,
    /// The war horn: an attack off the screen.
    Horn,
    /// A button of the HUD pressed.
    Click,
    /// An order the game will not carry out: not enough to pay, no room, no house.
    Refuse,
    /// Good news for the player: a region taken, a step of the tutorial done.
    Chime,
    /// A new age reached, the tutorial finished.
    Fanfare,
    /// Bad news for the player: a region lost, a rival near winning.
    Warn,
}

/// How a cue is played.
struct Kind {
    /// Its files' name: `assets/audio/sfx/<name>_<n>.ogg`, `n` from 1.
    name: &'static str,
    takes: u8,
    bus: &'static str,
    volume: f32,
    /// Where a placed sound has faded out, metres from the ears; `None` for one that is not placed.
    reach: Option<f32>,
    /// The least time between two starts, seconds.
    gap: f32,
    /// The most playing at once.
    most: usize,
}

/// Each cue's sound. The levels are a first mix, by ear on nothing but the waveforms
/// (docs/art/sound.md).
fn kind(cue: Cue) -> Kind {
    let sfx = |name, takes, volume, reach, gap, most| Kind {
        name,
        takes,
        bus: Mixer::SFX,
        volume,
        reach: Some(reach),
        gap,
        most,
    };
    match cue {
        Cue::Clash => sfx("clash", 4, 0.55, 70.0, 0.07, 6),
        Cue::Thunk => sfx("thunk", 3, 0.6, 70.0, 0.1, 4),
        Cue::Arrow => sfx("arrow", 3, 0.35, 60.0, 0.06, 6),
        Cue::Musket => sfx("musket", 2, 0.6, 90.0, 0.08, 5),
        Cue::Cannon => sfx("cannon", 2, 0.9, 130.0, 0.25, 3),
        Cue::Catapult => sfx("catapult", 2, 0.7, 90.0, 0.2, 3),
        Cue::Fall => sfx("fall", 2, 0.5, 60.0, 0.12, 4),
        Cue::Collapse => sfx("collapse", 2, 1.0, 130.0, 0.5, 2),
        Cue::Splash => sfx("splash", 1, 0.8, 100.0, 0.3, 2),
        Cue::Built => sfx("built", 1, 0.5, 70.0, 0.3, 2),
        Cue::Horn => Kind {
            name: "horn",
            takes: 1,
            bus: Mixer::UI,
            volume: 0.6,
            reach: None,
            gap: 2.0,
            most: 1,
        },
        Cue::Click => Kind {
            name: "click",
            takes: 1,
            bus: Mixer::UI,
            volume: 0.5,
            reach: None,
            gap: 0.03,
            most: 2,
        },
        Cue::Refuse => Kind {
            name: "refuse",
            takes: 1,
            bus: Mixer::UI,
            volume: 0.5,
            reach: None,
            gap: 0.3,
            most: 1,
        },
        Cue::Chime => Kind {
            name: "chime",
            takes: 1,
            bus: Mixer::UI,
            volume: 0.55,
            reach: None,
            gap: 0.5,
            most: 1,
        },
        Cue::Fanfare => Kind {
            name: "fanfare",
            takes: 1,
            bus: Mixer::UI,
            volume: 0.45,
            reach: None,
            gap: 2.0,
            most: 1,
        },
        Cue::Warn => Kind {
            name: "warn",
            takes: 1,
            bus: Mixer::UI,
            volume: 0.55,
            reach: None,
            gap: 1.0,
            most: 1,
        },
    }
}

/// Every cue, for loading.
const CUES: [Cue; 16] = [
    Cue::Clash,
    Cue::Thunk,
    Cue::Arrow,
    Cue::Musket,
    Cue::Cannon,
    Cue::Catapult,
    Cue::Fall,
    Cue::Collapse,
    Cue::Splash,
    Cue::Built,
    Cue::Horn,
    Cue::Click,
    Cue::Refuse,
    Cue::Chime,
    Cue::Fanfare,
    Cue::Warn,
];

/// The most battle sounds at once, all cues together.
const MOST_PLACED: usize = 24;

/// How far apart a pitch may be from the take's own, either way.
const PITCH_SPREAD: f32 = 0.06;

/// The ears' height over the ground, and half the distance between them, as a share of the
/// camera's height.
const EAR_HEIGHT: f32 = 0.5;
const EAR_SPREAD: f32 = 0.33;

/// The ears, left and right, in the world.
type Ears = ([f32; 3], [f32; 3]);

/// The interface's cues asked for since the last frame (a resource).
#[derive(Default)]
struct Asked(Vec<Cue>);

/// What is playing and when each cue last started (a resource, there only with an output device).
#[derive(Default)]
struct Hearing {
    /// Seconds since the device opened.
    now: f32,
    started: BTreeMap<Cue, f32>,
    /// A placed sound playing: its sink, cue, and where it is.
    placed: Vec<(u64, Cue, Vec3)>,
    /// An interface sound playing.
    flat: Vec<(u64, Cue)>,
    /// A xorshift state, for takes and pitches (the sound's own, never the simulation's).
    dice: u32,
    /// The channels' levels as last set from the player's settings.
    levels: Option<Volume>,
    music: music::Music,
    voices: voice::Voices,
}

impl Hearing {
    fn roll(&mut self) -> u32 {
        let mut x = self.dice;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.dice = x;
        x
    }

    /// A take of `cue` and a pitch to play it at.
    fn take(&mut self, cue: Cue) -> (String, f32) {
        let k = kind(cue);
        let n = self.roll() % u32::from(k.takes) + 1;
        let pitch = 1.0 + PITCH_SPREAD * ((self.roll() % 2001) as f32 / 1000.0 - 1.0);
        (sound_name(k.name, n), pitch)
    }
}

fn sound_name(name: &str, n: u32) -> String {
    format!("sfx/{name}_{n}")
}

/// The game is in a window and will be heard, once it shows a match (a resource).
struct Wanted;

/// Says the game will be heard: a window shows it.
pub fn want(world: &mut World) {
    world.insert_resource(Wanted);
}

/// Opens the output device, unless the world has its sound already, and reads the sounds; without
/// a device the game is silent, and says so once.
fn open(world: &mut World) {
    // (a showcase hears into a mix of its own, already there: no device)
    if world.get_resource::<AudioManager>().is_none() {
        match AudioManager::new() {
            Ok(m) => world.insert_resource(m),
            Err(e) => {
                tracing::warn!(%e, "no sound: the output device did not open");
                return;
            }
        }
    }
    let root = crate::data::root().join("assets/audio/sfx");
    let mut loaded = 0;
    if let Some(mut audio) = world.get_resource_mut::<AudioManager>() {
        for cue in CUES {
            let k = kind(cue);
            for n in 1..=u32::from(k.takes) {
                let path = root.join(format!("{}_{n}.ogg", k.name));
                match audio.load_sound(&sound_name(k.name, n), &path.to_string_lossy()) {
                    Ok(()) => loaded += 1,
                    Err(e) => tracing::error!(path = %path.display(), %e, "a sound did not load"),
                }
            }
        }
    }
    tracing::info!(sounds = loaded, "the sound is on");
    world.insert_resource(Hearing {
        dice: 0x9E37_79B9,
        ..Default::default()
    });
}

/// Asks for an interface cue this frame: the horn, a click.
pub fn cue(world: &mut World, cue: Cue) {
    world.get_resource_mut_or_default::<Asked>().0.push(cue);
}

/// Plays what happened this frame: the battle where the viewer sees it, the interface's cues, the
/// music. `dt` is the frame's, in seconds.
pub fn update(world: &mut World, dt: f32) {
    if world.get_resource::<Wanted>().is_some()
        && world.get_resource::<crate::view::Viewer>().is_some()
    {
        world.remove_resource::<Wanted>();
        open(world);
    }
    let bursts = world
        .get_resource_mut::<Bursts>()
        .map(|mut b| std::mem::take(&mut b.0))
        .unwrap_or_default();
    let asked = world
        .get_resource_mut::<Asked>()
        .map(|mut a| std::mem::take(&mut a.0))
        .unwrap_or_default();
    let Some(mut hearing) = world.remove_resource::<Hearing>() else {
        voice::forget(world);
        return;
    };
    hearing.now += dt;
    let ears = ears(world);
    let placed: Vec<(Cue, Vec3)> = bursts
        .iter()
        .filter_map(|&(at, what)| heard(world, what).map(|cue| (cue, at)))
        .collect();
    let blows = bursts
        .iter()
        .filter(|(_, what)| matches!(what, Burst::HitUnit | Burst::HitBuilding))
        .count();
    music::update(world, &mut hearing.music, blows, dt);
    voice::update(world, &mut hearing.voices, dt);
    let volume = world
        .get_resource::<Prefs>()
        .map_or_else(Volume::default, |p| p.volume);
    if let Some(mut audio) = world.get_resource_mut::<AudioManager>() {
        let audio = &mut *audio;
        if hearing.levels != Some(volume) {
            set_levels(audio, volume);
            hearing.levels = Some(volume);
        }
        hearing.placed.retain(|(id, _, _)| audio.is_playing(*id));
        hearing.flat.retain(|(id, _)| audio.is_playing(*id));
        // Long sounds (a cannon's roll, a collapse) follow the camera as it moves.
        for &(id, cue, at) in &hearing.placed {
            let k = kind(cue);
            audio.update_spatial_sink(
                id,
                at.to_array(),
                ears.0,
                ears.1,
                k.reach.unwrap_or(0.0),
                k.volume,
            );
        }
        // The nearest first, so a crowded frame keeps what is close.
        let centre = (Vec3::from_array(ears.0) + Vec3::from_array(ears.1)) / 2.0;
        let mut placed = placed;
        placed.sort_by(|a, b| {
            a.1.distance_squared(centre)
                .total_cmp(&b.1.distance_squared(centre))
        });
        for (cue, at) in placed {
            play(audio, &mut hearing, cue, Some((at, ears)));
        }
        for cue in asked {
            play(audio, &mut hearing, cue, None);
        }
    }
    world.insert_resource(hearing);
}

/// Each channel at the player's level, and all of them at the master's.
fn set_levels(audio: &mut AudioManager, v: Volume) {
    let mixer = audio.mixer_mut();
    mixer.set_master_gain(v.master);
    for (bus, level) in [
        (Mixer::MUSIC, v.music),
        (Mixer::SFX, v.effects),
        (Mixer::UI, v.interface),
        (Mixer::VOICE, v.voices),
    ] {
        mixer.set_bus_gain(bus, level);
    }
    tracing::debug!(?v, "the sound's levels are set");
}

/// Starts `cue`, placed at `at` heard by `ears` or not placed, unless it started too lately or
/// plays too often already.
fn play(audio: &mut AudioManager, hearing: &mut Hearing, cue: Cue, at: Option<(Vec3, Ears)>) {
    let k = kind(cue);
    let playing = hearing.placed.iter().filter(|p| p.1 == cue).count()
        + hearing.flat.iter().filter(|p| p.1 == cue).count();
    let soon = hearing
        .started
        .get(&cue)
        .is_some_and(|&t| hearing.now - t < k.gap);
    if soon || playing >= k.most || (at.is_some() && hearing.placed.len() >= MOST_PLACED) {
        return;
    }
    let (name, pitch) = hearing.take(cue);
    let options = PlayOptions::on_bus(k.bus).volume(k.volume).pitch(pitch);
    let started = match (at, k.reach) {
        (Some((at, ears)), Some(reach)) => audio
            .play_3d_with(
                &name,
                at.to_array(),
                ears.0,
                ears.1,
                &options.max_distance(reach),
            )
            .map(|id| hearing.placed.push((id, cue, at))),
        _ => audio
            .play_with(&name, &options)
            .map(|id| hearing.flat.push((id, cue))),
    };
    match started {
        Ok(()) => {
            tracing::trace!(?cue, placed = at.is_some(), "a sound plays");
            hearing.started.insert(cue, hearing.now);
        }
        // Loaded at the start, so never; said if so, once a gap.
        Err(e) => {
            hearing.started.insert(cue, hearing.now);
            tracing::warn!(?cue, %e, "a sound did not play");
        }
    }
}

/// What `what` sounds like: a shot by what loosed it.
fn heard(world: &World, what: Burst) -> Option<Cue> {
    Some(match what {
        Burst::HitUnit => Cue::Clash,
        Burst::HitBuilding => Cue::Thunk,
        Burst::Fell => Cue::Fall,
        Burst::Sank => Cue::Splash,
        Burst::Raised(_) => Cue::Built,
        Burst::Collapsed(_) => Cue::Collapse,
        Burst::Loosed { from, splash } => shot(world, from, splash),
        // Heard as the shot loosed, and as what it hits.
        Burst::Fired { .. } | Burst::Landed { .. } => return None,
        // (a site's work is heard from its builders' clips: not yet)
        Burst::Worked => return None,
    })
}

/// The sound of a shot from `from`: a gun's or a cannon's for gunpowder, a siege engine's arm for
/// a stone that strikes all round, else a bow. The shooter's tags say which, a unit's or a
/// building's; one already gone is judged by its shot.
fn shot(world: &World, from: crate::sim::SimId, splash: bool) -> Cue {
    match Shot::of(world, from, splash) {
        Shot::Cannon => Cue::Cannon,
        Shot::Musket => Cue::Musket,
        Shot::Stone => Cue::Catapult,
        Shot::Arrow => Cue::Arrow,
    }
}

/// The ears, left and right: over the point the camera looks at, apart along the screen's
/// left-to-right (the strategy camera looks north, so east is right; a flown one has its own).
fn ears(world: &World) -> Ears {
    let (focus, height, right) = world
        .get_resource::<crate::view::camera::RtsCamera>()
        .map(|c| (c.focus, c.height, Vec2::X))
        .or_else(|| looked_at(world))
        .unwrap_or((Vec2::ZERO, crate::view::camera::START_HEIGHT, Vec2::X));
    let (up, apart) = (height * EAR_HEIGHT, right * height * EAR_SPREAD);
    (
        [focus.x - apart.x, up, focus.y - apart.y],
        [focus.x + apart.x, up, focus.y + apart.y],
    )
}

/// With no strategy camera (a showcase flies its own): where the primary camera looks on the
/// ground, how high it is, and which way its right is on the ground.
fn looked_at(world: &World) -> Option<(Vec2, f32, Vec2)> {
    let cameras = world.query::<(&gizmo::prelude::Camera, &Transform)>();
    let (_, t) = cameras.iter().find(|(c, _)| c.primary)?;
    let forward = t.rotation * Vec3::NEG_Z;
    let right = t.rotation * Vec3::X;
    let right = Vec2::new(right.x, right.z).try_normalize()?;
    // (a camera looking up or level sees no ground: heard from straight below it)
    let ground = if forward.y < -1e-3 {
        t.position + forward * (t.position.y / -forward.y)
    } else {
        t.position
    };
    Some((Vec2::new(ground.x, ground.z), t.position.y.max(0.0), right))
}

#[cfg(test)]
mod tests;
