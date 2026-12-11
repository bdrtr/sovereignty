//! How a unit's model moves within the clip [`super::models`] chose for it: the clip's pace, and the
//! body's own jolts. View only, as the rest of the view.
//!
//! - **A walk keeps to the ground.** A walk (or a villager's carry, a deer's run, a wheel's turn)
//!   plays at the pace the unit goes: the clip is drawn for one speed over the ground, and a rider
//!   at a gallop or a soldier held back in a crowd plays it faster or slower, so feet and wheels do
//!   not slide.
//! - **A blow lands when it lands.** An attack is not a loop of its own: the clip is wound to the
//!   simulation's strike, its blow frame on the step the blow is struck (or the shot loosed), the
//!   wind-up before it, the recovery after, and between two strikes the unit stands ready. A
//!   galleon's six seconds between broadsides are six seconds, not six swings.
//! - **No two alike.** A looping clip starts at a point of its own for each unit (by its id), so an
//!   army does not breathe, walk or chop in step.
//! - **A hit is felt.** Hurt, the body is knocked back and up for a moment, whatever clip it plays;
//!   one that strikes without a clip of its own to do it with (a ship's broadside) kicks back, and
//!   a gun at the shoulder (the janissary's, the rifleman's) jolts its shooter as it fires.
//!
//! What a unit's clips are drawn for comes from them: `assets/models/motion.ron`, written by
//! `tools/blender/animations.py --motion` (the ground a walk covers, the frame of a blow).

use std::collections::HashMap;
use std::sync::OnceLock;

use gizmo::physics::components::Velocity;
use gizmo::prelude::*;
use gizmo::renderer::components::AnimationPlayer;
use serde::Deserialize;

use crate::sim::{Combat, Health, HZ};

/// What each unit's clips are drawn for.
const PACES: &str = include_str!("../../assets/models/motion.ron");

/// The slowest and fastest a walk is played, of its own pace: slower it would be a shuffle the eye
/// reads as sliding anyway; a wheel at a locomotive's speed turns ten times its drawn pace.
const SLOWEST: f32 = 0.4;
const FASTEST: f32 = 12.0;
/// How long a flinch lasts, seconds; how far the body is thrown back at its height, degrees; and
/// how far it is shoved back, metres (of the model as made).
const FLINCH: Jolt = Jolt {
    seconds: 0.3,
    lean: 9.0,
    shove: 0.12,
};
/// A strike's kick where the unit has no clip to strike with: slower, and a hull's few degrees.
const KICK: Jolt = Jolt {
    seconds: 0.7,
    lean: 2.5,
    shove: 0.0,
};
/// A hand gun's recoil, at the shot.
const RECOIL: Jolt = Jolt {
    seconds: 0.25,
    lean: 6.0,
    shove: 0.08,
};
/// The clips that loop and are started at a point of each unit's own.
const LOOPS: [&str; 12] = [
    "idle", "walk", "carry", "run", "chop", "mine", "farm", "gather", "butcher", "build", "unload",
    "heal",
];

/// A jolt of the whole body, back from the way it faces: how long, how far it leans (degrees at its
/// height) and how far it is shoved (metres of the model as made).
#[derive(Clone, Copy, Debug)]
struct Jolt {
    seconds: f32,
    lean: f32,
    shove: f32,
}

/// What a unit's clips are drawn for.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pace {
    /// The ground speed its walk is drawn for, metres a second (at the size it was made).
    walk: Option<f32>,
    /// The same for a villager's carry, and an animal's run.
    carry: Option<f32>,
    run: Option<f32>,
    /// When its attack's blow lands, and the clip's length, seconds.
    attack: Option<[f32; 2]>,
}

fn paces() -> &'static HashMap<String, Pace> {
    static PARSED: OnceLock<HashMap<String, Pace>> = OnceLock::new();
    PARSED.get_or_init(|| {
        crate::data::parse_ron(std::path::Path::new("assets/models/motion.ron"), PACES).unwrap_or_else(|e| {
            tracing::error!(%e, "the clips' paces do not parse: every clip plays at its own pace");
            HashMap::new()
        })
    })
}

/// A unit's model's motion so far (on the view's root, with its model).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Motion {
    /// The clip it was playing last frame.
    clip: Option<&'static str>,
    /// Its hit points last frame.
    hp: Option<f32>,
    /// Seconds left of a flinch, a kick and a recoil.
    flinch: f32,
    kick: f32,
    recoil: f32,
    /// Its combat cooldown last frame, steps.
    cooldown: u32,
    /// Seconds since its last strike, and the strike's interval.
    struck: Option<(f32, f32)>,
    /// Seconds into an attack before its first strike.
    readying: f32,
}
gizmo::core::impl_component!(Motion);

/// Every unit's model this frame, after [`super::models::update`] has chosen its clip. `dt` in
/// seconds.
pub(super) fn update(world: &mut World, dt: f32) {
    let scale_of = |world: &World, kind: &str| {
        world
            .get_resource::<crate::data::GameData>()
            .map_or(1.0, |d| super::models::unit_scale(&d, kind))
    };
    // (view's root, its model, heading, clip, kind, the simulation's entity and id).
    type Seen = (
        Entity,
        Entity,
        f32,
        Option<&'static str>,
        String,
        Option<(Entity, u32)>,
    );
    let views: Vec<Seen> = {
        let sims = world.query::<&super::SimView>();
        let kinds = world.query::<&super::models::ModelKind>();
        world
            .query::<(Entity, &super::models::ModelBody)>()
            .iter()
            .filter(|(_, m)| m.plays())
            .filter_map(|(e, m)| {
                Some((
                    e,
                    m.body(),
                    m.heading(),
                    m.clip(),
                    kinds.get(e)?.name().to_string(),
                    sims.get(e).map(|v| (v.sim, v.id.0)),
                ))
            })
            .collect()
    };
    for (root, body, heading, clip, kind, sim) in views {
        let mut motion = world
            .query::<&Motion>()
            .get(root)
            .copied()
            .unwrap_or_default();
        let pace = paces().get(&kind).copied().unwrap_or_default();
        // What the simulation says of it: how fast it goes, its hit points, its cooldown.
        let (speed, hp, cooldown) = sim.map_or((0.0, None, None), |(s, _)| {
            let v = world
                .query::<&Velocity>()
                .get(s)
                .map_or(Vec3::ZERO, |v| v.linear);
            (
                Vec2::new(v.x, v.z).length(),
                world.query::<&Health>().get(s).map(|h| h.hp),
                world.query::<&Combat>().get(s).map(|c| c.cooldown),
            )
        });
        if let Some(c) = cooldown {
            if c > motion.cooldown {
                motion.struck = Some((0.0, c as f32 / HZ as f32));
                if pace.attack.is_none() {
                    motion.kick = KICK.seconds;
                } else if hand_gun(world, &kind) {
                    motion.recoil = RECOIL.seconds;
                }
            } else if let Some((since, every)) = motion.struck {
                motion.struck = Some((since + dt, every));
            }
            motion.cooldown = c;
        }
        if motion.hp.zip(hp).is_some_and(|(was, now)| now < was) {
            motion.flinch = FLINCH.seconds;
        }
        motion.hp = hp;
        motion.flinch = (motion.flinch - dt).max(0.0);
        motion.kick = (motion.kick - dt).max(0.0);
        motion.recoil = (motion.recoil - dt).max(0.0);
        motion.readying = if clip == Some("attack") {
            motion.readying + dt
        } else {
            0.0
        };
        let changed = clip != motion.clip;
        motion.clip = clip;
        let scale = scale_of(world, &kind);
        if let Some(mut player) = world.query_mut::<&mut AnimationPlayer>().get_mut(body) {
            match clip {
                Some(c @ ("walk" | "carry" | "run")) => {
                    let drawn = match c {
                        "walk" => pace.walk,
                        "run" => pace.run.or(pace.walk),
                        _ => pace.carry.or(pace.walk),
                    };
                    player.speed =
                        drawn.map_or(1.0, |d| (speed / (d * scale)).clamp(SLOWEST, FASTEST));
                }
                Some("attack") if pace.attack.is_some() => {
                    let [strike, length] = pace.attack.unwrap_or_default();
                    player.speed = 0.0;
                    player.current_time =
                        attack_time(motion.struck, motion.readying, strike, length);
                }
                _ => player.speed = 1.0,
            }
            // A loop just begun starts at the unit's own point in it.
            if changed && clip.is_some_and(|c| LOOPS.contains(&c)) {
                if let (Some((_, id)), Some(length)) = (
                    sim,
                    player
                        .animations
                        .get(player.active_animation)
                        .map(|a| a.duration),
                ) {
                    player.current_time = phase(id) * length;
                }
            }
        }
        // The body: turned its way, and thrown back while it flinches or kicks.
        let (flinch_lean, flinch_shove) = FLINCH.at(motion.flinch);
        let (kick_lean, _) = KICK.at(motion.kick);
        let (recoil_lean, recoil_shove) = RECOIL.at(motion.recoil);
        let (lean, shove) = (
            flinch_lean + kick_lean + recoil_lean,
            flinch_shove + recoil_shove,
        );
        let turned = Quat::from_rotation_y(heading);
        if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(body) {
            t.rotation = turned * Quat::from_rotation_x(-lean.to_radians());
            t.position = turned * Vec3::new(0.0, 0.0, -shove * t.scale.z);
        }
        match world.query_mut::<&mut Motion>().get_mut(root) {
            Some(mut m) => *m = motion,
            None => world.add_component(root, motion),
        }
    }
}

/// Whether a unit of `kind` fires a gun from the shoulder or the saddle (gunpowder, not a siege
/// gun, whose clip kicks it).
fn hand_gun(world: &World, kind: &str) -> bool {
    world
        .get_resource::<crate::data::GameData>()
        .and_then(|d| d.unit(kind).map(|u| u.tags.clone()))
        .is_some_and(|tags| {
            tags.iter().any(|t| t == "gunpowder") && !tags.iter().any(|t| t == "siege")
        })
}

/// Where in its attack clip a unit is: struck `since` seconds ago, a strike every `every`; or, not
/// yet struck, `readying` seconds into the fight. The clip's blow is at `strike`, its end at
/// `length` (a clip longer than the strikes are apart plays faster, to fit). After a strike the
/// recovery; before the next, the wind-up; between, the ready stance at the clip's start (and end).
fn attack_time(struck: Option<(f32, f32)>, readying: f32, strike: f32, length: f32) -> f32 {
    let Some((since, every)) = struck else {
        // The first blow comes when the target is in reach: wound up to it, and held there.
        return readying.min(strike * 0.8);
    };
    let fit = if length > 0.0 {
        (every / length).min(1.0)
    } else {
        1.0
    };
    let (blow, end) = (strike * fit, length * fit);
    let next = every - since;
    let t = if since <= end - blow {
        blow + since
    } else if (0.0..=blow).contains(&next) {
        blow - next
    } else {
        0.0
    };
    t / fit
}

/// A unit's own point in a loop, of its length: spread by its id.
fn phase(id: u32) -> f32 {
    (id.wrapping_mul(0x9E37_79B9) >> 8) as f32 / (1u32 << 24) as f32
}

impl Jolt {
    /// How far the body is thrown back, degrees, and shoved back, metres, with `left` seconds of
    /// the jolt to go: out fast, eased back.
    fn at(self, left: f32) -> (f32, f32) {
        if left <= 0.0 {
            return (0.0, 0.0);
        }
        let gone = 1.0 - left / self.seconds;
        let k = (std::f32::consts::PI * gone.sqrt()).sin();
        (self.lean * k, self.shove * k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_unit_with_a_model_has_its_paces_and_every_attack_its_blow_inside_it() {
        let data = crate::data::GameData::load(&crate::data::default_dir())
            .expect("repository data loads");
        let paces = paces();
        for (kind, def) in &data.units {
            let Some(pace) = paces.get(kind) else {
                continue;
            };
            if let Some([strike, length]) = pace.attack {
                assert!(def.attack.is_some(), "{kind}: an attack clip but no attack");
                assert!(
                    strike > 0.0 && strike < length,
                    "{kind}: its blow at {strike} s of {length} s"
                );
            }
            for walk in [pace.walk, pace.carry].into_iter().flatten() {
                assert!(
                    (0.5..4.0).contains(&walk),
                    "{kind}: a walk drawn for {walk} m/s"
                );
            }
        }
        assert!(paces.contains_key("villager") && paces["villager"].carry.is_some());
    }

    /// A spearman striking every 2 s, its blow 0.46 s into a 1 s thrust: the recovery runs on from
    /// the blow, it stands ready, then winds up to land the next blow on the strike.
    #[test]
    fn an_attack_is_wound_to_the_strike_and_stands_ready_between() {
        let (strike, length) = (0.46, 1.0);
        let at = |since: f32| attack_time(Some((since, 2.0)), 0.0, strike, length);
        assert!(
            (at(0.0) - strike).abs() < 1e-5,
            "on the blow as it is struck"
        );
        assert!((at(0.3) - 0.76).abs() < 1e-5, "the recovery");
        assert_eq!(at(1.0), 0.0, "ready between");
        assert!(
            (at(1.8) - 0.26).abs() < 1e-5,
            "the wind-up, 0.2 s before the next"
        );
        assert!(
            (at(2.0) - strike).abs() < 1e-5,
            "the blow on the next strike"
        );
        // A 6 s gun clip on a 3 s interval plays twice as fast to fit: its blow still on the strike.
        assert!((attack_time(Some((0.0, 3.0)), 0.0, 0.33, 6.0) - 0.33).abs() < 1e-5);
        assert!((attack_time(Some((1.0, 3.0)), 0.0, 0.33, 6.0) - 2.33).abs() < 1e-4);
        // Before the first strike it winds up and holds short of the blow.
        assert_eq!(attack_time(None, 0.1, strike, length), 0.1);
        assert!((attack_time(None, 5.0, strike, length) - strike * 0.8).abs() < 1e-5);
    }

    #[test]
    fn units_start_their_loops_at_points_of_their_own() {
        let points: Vec<f32> = (0..64).map(phase).collect();
        assert!(points.iter().all(|p| (0.0..1.0).contains(p)));
        let mut sorted = points.clone();
        sorted.sort_by(f32::total_cmp);
        assert!(
            sorted.windows(2).all(|w| w[1] - w[0] < 0.15),
            "spread over the loop: {sorted:?}"
        );
        assert!(
            sorted.windows(2).filter(|w| w[1] == w[0]).count() == 0,
            "no two alike"
        );
    }

    #[test]
    fn a_flinch_throws_the_body_back_and_eases_it_home() {
        assert_eq!(FLINCH.at(0.0), (0.0, 0.0));
        let (start, _) = FLINCH.at(FLINCH.seconds);
        let (early, shove) = FLINCH.at(FLINCH.seconds * 0.8);
        let (late, _) = FLINCH.at(FLINCH.seconds * 0.1);
        assert!(
            start.abs() < 1e-4 && early > FLINCH.lean * 0.6 && shove > 0.0,
            "up fast: {early}"
        );
        assert!(late < early && late > 0.0, "eased back: {late}");
        assert!(
            KICK.at(KICK.seconds * 0.5).0 <= KICK.lean,
            "a kick, a few degrees at most"
        );
    }
}
