//! Filming a scene: its match built with no window, the camera flown along the scene's path, each
//! frame read back and handed to `ffmpeg`, and the frame's length of the game's sound with it.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use gizmo::audio::AudioManager;
use gizmo::core::window::{DisplayScale, SafeArea};
use gizmo::prelude::*;
use gizmo::rts::{SelectMode, Selection};
use sovereignty::app;
use sovereignty::control::quick::{self, Quick};
use sovereignty::sim::SimUnit;
use sovereignty::view::camera::{RtsCamera, MAX_HEIGHT, MIN_HEIGHT};
use sovereignty::view::{SimView, Viewer};

use crate::scenes::{Hud, Key, Scene};

/// How the scenes are filmed.
pub struct Take {
    pub width: u32,
    pub height: u32,
    /// Frames a second of film.
    pub fps: u32,
    /// A film as well as the stills.
    pub film: bool,
    /// As the scene's first player plays it on a phone, rather than seen by no one: their fog,
    /// their HUD at the phone's scale with their army selected, the game's own strategy camera
    /// following the path's focus (the store's screenshots).
    pub hud: bool,
}

/// Frame pixels to a logical one with `hud`: a phone of 2400 × 1080 at 2.75 shows 873 × 393
/// logical pixels; this frame's 1920 × 1080 at 2.2 shows 873 × 491.
const PHONE_DENSITY: f32 = 2.2;

/// The match's time a frame of the lead plays, seconds: no more than the clock takes in one frame
/// (`sim::clock::MAX_STEPS_PER_FRAME` steps), so none is dropped.
const LEAD_DT: f32 = 0.2;

/// The film's sound: stereo at this rate, the game's own mix as a device would play it.
const SOUND_RATE: u32 = 48_000;

/// Plays `scene` and writes its film and stills into `out`; the files written, the film first.
/// Fails on an error logged while it played, as `--test` does: a showcase shows the game working.
pub fn shoot(
    scene: &Scene,
    take: &Take,
    out: &Path,
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let errors_before = gizmo::core::logger::errors_logged().unwrap_or(0);
    let files = app::load_data()?;
    let scenario = (scene.scenario)(files.get())?;
    scenario.validate(files.get())?;
    let start = if take.hud {
        app::Start::Now(Box::new(scenario), app::Opponents::Nobody)
    } else {
        app::Start::Showcase(Box::new(scenario))
    };
    let mut files = Some(files);
    let mut run = gizmo::simple::GpuFrames::new(take.width, take.height, |s, _| {
        app::build_scene(
            s,
            files.take().expect("the scene is built once"),
            &start,
            None,
        );
    })?
    .add_plugin(gizmo::ui::UiPlugin);
    app::as_shipped(&mut run.world);
    if take.hud {
        let width = take.width as f32;
        run.world
            .insert_resource(DisplayScale::from_window(width, width, PHONE_DENSITY));
        run.world.insert_resource(SafeArea::default());
        run.world.insert_resource(sovereignty::hud::TouchScreen);
    } else {
        // The camera is the scene's: without the player's strategy camera nothing moves it but the
        // path.
        run.world.remove_resource::<RtsCamera>();
    }
    // The game hears into a mix of the film's own (`sound` uses it rather than open a device), and
    // each frame its length of the mix is pulled: the sound in step with the pictures, however
    // long they took to draw. The lead's is pulled and let go, so what it started has played out.
    let (audio, mut mix) = AudioManager::offline(2, SOUND_RATE);
    run.world.insert_resource(audio);
    let look = |world: &mut World, t: f32| {
        if take.hud {
            follow(world, scene.keys, t, scene.hud)
        } else {
            place(world, scene.keys, t)
        }
    };
    let mut direct = (scene.direct)();
    let mut played = 0.0;
    while played < scene.lead {
        direct(&mut run.world);
        look(&mut run.world, 0.0);
        run.frame(LEAD_DT, app::frame);
        mix.pull((SOUND_RATE as f32 * LEAD_DT / scene.pace) as usize);
        played += LEAD_DT;
    }
    if take.hud {
        choose(&mut run.world, scene.chosen, scene.keys);
    }
    let length = scene.keys.last().map_or(0.0, |k| k.t);
    let frames = (length * take.fps as f32).round() as u32;
    let name = if take.hud {
        format!("{}-hud", scene.name)
    } else {
        scene.name.to_string()
    };
    let mut film = if take.film {
        Some(Film::open(out.join(format!("{name}.mp4")), take)?)
    } else {
        None
    };
    let mut stills = scene.stills.iter().copied().peekable();
    let mut written = Vec::new();
    for i in 0..frames {
        let t = i as f32 / take.fps as f32;
        direct(&mut run.world);
        look(&mut run.world, t);
        run.frame(scene.pace / take.fps as f32, app::frame);
        let sound = mix.pull(sound_frames(i, take.fps));
        let still = stills.next_if(|&s| t >= s).is_some();
        if film.is_none() && !still {
            continue;
        }
        let pixels = run.capture();
        if pixels.is_empty() {
            return Err("the frame could not be read back".into());
        }
        if let Some(film) = &mut film {
            film.add(&pixels, &sound)?;
        }
        if still {
            let path = out.join(format!("{name}-{}.png", written.len() + 1));
            picture(&path, take, &pixels)?;
            written.push(path);
        }
    }
    if let Some(film) = film {
        written.insert(0, film.finish()?);
    }
    let errors = gizmo::core::logger::errors_logged().unwrap_or(0) - errors_before;
    if errors > 0 {
        return Err(format!("{errors} error(s) logged while it played").into());
    }
    Ok(written)
}

/// How near one of the path's foci a unit of the kinds a scene names is chosen, metres: the
/// scene's, not those at the player's base across the map (its starting villagers).
const CHOSEN_REACH: f32 = 32.0;

/// Selects the viewer's units of the `kinds` given near the path `keys` flies, or with none
/// their army.
fn choose(world: &mut World, kinds: &[&str], keys: &[Key]) {
    if kinds.is_empty() {
        quick::perform(world, Quick::Army);
        return;
    }
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return;
    };
    let near = |at: Vec3| {
        keys.iter().any(|k| {
            Vec2::new(at.x, at.z).distance(Vec2::new(k.focus.0, k.focus.1)) <= CHOSEN_REACH
        })
    };
    let chosen: Vec<Entity> = {
        let units = world.query::<(&SimUnit, &Transform)>();
        world
            .query::<(Entity, &SimView)>()
            .iter()
            .filter(|(_, v)| {
                units.get(v.sim).is_some_and(|(u, t)| {
                    u.owner == viewer && kinds.contains(&u.kind.as_str()) && near(t.position)
                })
            })
            .map(|(e, _)| e)
            .collect()
    };
    if let Some(mut selection) = world.get_resource_mut::<Selection>() {
        selection.apply(&chosen, SelectMode::Replace);
    }
}

/// Turns the player's strategy camera to the focus of the scene's path at film second `t`, from
/// its own tilt, where the scene's `hud` puts it.
fn follow(world: &mut World, keys: &[Key], t: f32, hud: Hud) {
    let focus = Key::at(keys, t).focus;
    if let Some(mut camera) = world.remove_resource::<RtsCamera>() {
        camera.height = hud.height.clamp(MIN_HEIGHT, MAX_HEIGHT);
        camera.look_at(Vec2::new(focus.0, focus.1 + hud.south));
        camera.apply(world);
        world.insert_resource(camera);
    }
}

/// Puts the world's primary camera where the scene's path has it at film second `t`.
fn place(world: &mut World, keys: &[Key], t: f32) {
    let k = Key::at(keys, t);
    let (tilt, yaw) = (k.tilt.to_radians(), k.yaw.to_radians());
    let rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-tilt);
    let forward = rotation * Vec3::new(0.0, 0.0, -1.0);
    let eye = Vec3::new(k.focus.0, 0.0, k.focus.1) - forward * (k.height / tilt.sin());
    let Some(camera) = world
        .query::<(Entity, &Camera)>()
        .iter()
        .find(|(_, c)| c.primary)
        .map(|(e, _)| e)
    else {
        return;
    };
    if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(camera) {
        t.position = eye;
        t.rotation = rotation;
    }
}

/// How many frames of sound go with film frame `i`: the second's, shared out so that no
/// fraction is lost whatever the rate.
fn sound_frames(i: u32, fps: u32) -> usize {
    let at = |n: u32| (u64::from(n) * u64::from(SOUND_RATE) / u64::from(fps)) as usize;
    at(i + 1) - at(i)
}

/// A film being written: `ffmpeg` reading frames of RGBA on its standard input into the pictures
/// alone, the sound kept beside them as raw samples; the two put together when it is finished.
struct Film {
    ffmpeg: Child,
    pictures: PathBuf,
    sound: BufWriter<File>,
    sound_path: PathBuf,
    path: PathBuf,
}

impl Film {
    fn open(path: PathBuf, take: &Take) -> std::io::Result<Self> {
        let size = format!("{}x{}", take.width, take.height);
        let fps = take.fps.to_string();
        let pictures = path.with_extension("pictures.mp4");
        let ffmpeg = Command::new("ffmpeg")
            .args([
                "-loglevel",
                "error",
                "-y",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "-s",
                &size,
                "-r",
                &fps,
                "-i",
                "-",
            ])
            .args([
                "-c:v", "libx264", "-preset", "slow", "-crf", "18", "-pix_fmt", "yuv420p",
            ])
            .arg(&pictures)
            .stdin(Stdio::piped())
            .spawn()?;
        let sound_path = path.with_extension("sound.f32");
        Ok(Self {
            ffmpeg,
            pictures,
            sound: BufWriter::new(File::create(&sound_path)?),
            sound_path,
            path,
        })
    }

    /// A frame's pixels and its sound, its stereo samples interleaved.
    fn add(&mut self, pixels: &[u8], sound: &[f32]) -> std::io::Result<()> {
        self.ffmpeg
            .stdin
            .as_mut()
            .expect("opened with a pipe")
            .write_all(pixels)?;
        sound
            .iter()
            .try_for_each(|s| self.sound.write_all(&s.to_le_bytes()))
    }

    fn finish(mut self) -> std::io::Result<PathBuf> {
        drop(self.ffmpeg.stdin.take());
        let status = self.ffmpeg.wait()?;
        if !status.success() {
            return Err(std::io::Error::other(format!("ffmpeg ended with {status}")));
        }
        self.sound.flush()?;
        let rate = SOUND_RATE.to_string();
        let status = Command::new("ffmpeg")
            .args(["-loglevel", "error", "-y", "-i"])
            .arg(&self.pictures)
            .args(["-f", "f32le", "-ar", &rate, "-ac", "2", "-i"])
            .arg(&self.sound_path)
            .args([
                "-c:v",
                "copy",
                "-c:a",
                "aac",
                "-b:a",
                "192k",
                "-shortest",
                "-movflags",
                "+faststart",
            ])
            .arg(&self.path)
            .status()?;
        if !status.success() {
            return Err(std::io::Error::other(format!(
                "ffmpeg ended with {status} laying the sound under the pictures"
            )));
        }
        std::fs::remove_file(&self.pictures)?;
        std::fs::remove_file(&self.sound_path)?;
        Ok(self.path)
    }
}

/// One frame of RGBA written as a PNG at `path`, by `ffmpeg`.
fn picture(path: &Path, take: &Take, pixels: &[u8]) -> std::io::Result<()> {
    let size = format!("{}x{}", take.width, take.height);
    let mut ffmpeg = Command::new("ffmpeg")
        .args([
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            &size,
            "-i",
            "-",
            "-frames:v",
            "1",
        ])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()?;
    ffmpeg
        .stdin
        .take()
        .expect("opened with a pipe")
        .write_all(pixels)?;
    let status = ffmpeg.wait()?;
    if !status.success() {
        return Err(std::io::Error::other(format!("ffmpeg ended with {status}")));
    }
    Ok(())
}
