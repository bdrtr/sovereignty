//! The music: the viewer's nation's, by how the match goes for them (design document, sections 3
//! and 10; docs/art/music.md): its `start` theme while nothing is fought over, its `battle` theme
//! while blows land thick where the viewer sees, and `victory` or `defeat`, once through, when the
//! match is decided for them. In the Industrial Age each of them is its orchestral version,
//! `industrial_<theme>`.
//!
//! The themes are `assets/audio/music/<nation>/<theme>.ogg`. One that is not made yet is stood in
//! for: an orchestral version by its acoustic one, and where there is neither, what plays goes on.
//! Today there are only the four start themes.
//!
//! The start theme is not stopped by a battle but silenced, so after it the theme goes on and does
//! not open again after every skirmish.

use gizmo::audio::{AudioManager, Mixer, PlayOptions};
use gizmo::prelude::*;

use crate::data::Age;
use crate::sim::Outcome;

/// How long the first theme of a match takes to come in, seconds.
const OPENING_S: f32 = 4.0;
/// How long the music takes to turn to the battle's, seconds: it is already under way.
const TO_BATTLE_S: f32 = 1.5;
/// And back to the start theme, when it is over.
const TO_CALM_S: f32 = 6.0;
/// And to the match's end.
const TO_END_S: f32 = 0.8;

/// How fast a fight is forgotten: the time in which its blows come to count a third, seconds.
const COOLING_S: f32 = 5.0;
/// The blows remembered at which it is a battle: about two and a half landing each second.
const KINDLED: f32 = 12.0;
/// Those at which it is over.
const BURNT_OUT: f32 = 2.0;
/// The least time a battle's theme plays, seconds.
const LEAST_BATTLE_S: f32 = 20.0;

/// How long until a nation's music is looked for again where there was none, seconds: a browser's
/// comes after the match has started.
const LOOK_AGAIN_S: f32 = 5.0;

/// How the match goes for the viewer, as its music tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mood {
    Calm,
    Battle,
    Victory,
    Defeat,
}

impl Mood {
    /// Its theme's file, without the folder and the ending.
    fn name(self) -> &'static str {
        match self {
            Mood::Calm => "start",
            Mood::Battle => "battle",
            Mood::Victory => "victory",
            Mood::Defeat => "defeat",
        }
    }

    /// Whether its theme plays over and over: the match's end is played once.
    fn loops(self) -> bool {
        matches!(self, Mood::Calm | Mood::Battle)
    }

    /// How long the music takes to turn to it, seconds.
    fn comes_in(self) -> f32 {
        match self {
            Mood::Calm => TO_CALM_S,
            Mood::Battle => TO_BATTLE_S,
            Mood::Victory | Mood::Defeat => TO_END_S,
        }
    }
}

/// A theme to play: whose, for what, and which version.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Theme {
    nation: String,
    mood: Mood,
    /// The viewer is in the Industrial Age: the orchestral version.
    industrial: bool,
}

impl Theme {
    /// The sounds that will do, the best first: their names, which are their files' under
    /// `assets/audio/`.
    fn sounds(&self) -> Vec<String> {
        let (nation, theme) = (&self.nation, self.mood.name());
        let acoustic = format!("music/{nation}/{theme}");
        if self.industrial {
            vec![format!("music/{nation}/industrial_{theme}"), acoustic]
        } else {
            vec![acoustic]
        }
    }
}

/// The fighting the viewer sees, as the music feels it.
#[derive(Debug, Default)]
struct Fight {
    /// The blows remembered, the older the less.
    heat: f32,
    /// How long it has been a battle, seconds; `None` while it is not.
    burning: Option<f32>,
}

impl Fight {
    /// `blows` landed over the last `dt` seconds. Whether it is a battle.
    fn feel(&mut self, blows: usize, dt: f32) -> bool {
        self.heat = self.heat * (-dt / COOLING_S).exp() + blows as f32;
        self.burning = match self.burning {
            None => (self.heat >= KINDLED).then_some(0.0),
            Some(s) if s >= LEAST_BATTLE_S && self.heat < BURNT_OUT => None,
            Some(s) => Some(s + dt),
        };
        self.burning.is_some()
    }
}

/// A theme under way: its sound's name and its sink.
type Playing = (String, u64);

/// The music playing, and what it goes by.
#[derive(Default)]
pub(super) struct Music {
    fight: Fight,
    wanted: Option<Theme>,
    playing: Option<Playing>,
    /// The start theme, silent under the battle's.
    under: Option<Playing>,
    /// Where nothing was found to play: how long until it is looked for again, seconds.
    look_again: Option<f32>,
}

/// Turns the music to how the match goes; `blows` landed where the viewer sees in the last `dt`
/// seconds.
pub(super) fn update(world: &mut World, music: &mut Music, blows: usize, dt: f32) {
    let battle = music.fight.feel(blows, dt);
    let Some(wanted) = theme(world, battle) else {
        return;
    };
    let due = music.look_again.is_some_and(|s| s <= dt);
    music.look_again = music.look_again.map(|s| s - dt).filter(|_| !due);
    if music.wanted.as_ref() == Some(&wanted) && !due {
        return;
    }
    let found = wanted
        .sounds()
        .into_iter()
        .find(|s| gizmo::core::vfs::exists(file(s)));
    match found {
        Some(sound) => {
            if let Some(mut audio) = world.get_resource_mut::<AudioManager>() {
                music.turn_to(&mut audio, &wanted, sound);
            }
        }
        None if music.playing.is_none() => {
            if music.wanted.as_ref() != Some(&wanted) {
                tracing::info!(nation = %wanted.nation, theme = wanted.mood.name(), "no such music here");
            }
            music.look_again = Some(LOOK_AGAIN_S);
        }
        // Not made yet: what plays goes on.
        None => {}
    }
    music.wanted = Some(wanted);
}

impl Music {
    /// Plays `sound`, one of `wanted`'s, in place of what plays.
    fn turn_to(&mut self, audio: &mut AudioManager, wanted: &Theme, sound: String) {
        if self.playing.as_ref().is_some_and(|(s, _)| *s == sound) {
            return;
        }
        let secs = if self.playing.is_some() {
            wanted.mood.comes_in()
        } else {
            OPENING_S.min(wanted.mood.comes_in())
        };
        let next = match self.under.take_if(|(s, _)| *s == sound) {
            Some((_, id)) => {
                audio.fade_to(id, 1.0, secs);
                id
            }
            None => match start(audio, &sound, wanted.mood.loops(), secs) {
                Some(id) => id,
                None => return,
            },
        };
        tracing::info!(nation = %wanted.nation, %sound, "the music turns");
        let last = self.playing.replace((sound, next));
        // Only a battle comes over the start theme; whatever else was heard is done with.
        let calm = self
            .wanted
            .as_ref()
            .is_some_and(|w| w.mood == Mood::Calm && w.nation == wanted.nation);
        if wanted.mood == Mood::Battle && calm {
            if let Some((_, id)) = &last {
                audio.fade_to(*id, 0.0, secs);
            }
            self.under = last;
        } else {
            for (_, id) in last.into_iter().chain(self.under.take()) {
                audio.fade_out(id, secs);
            }
        }
    }
}

/// Starts `sound`, fading in over `secs` seconds if it `loops`, and from its first note, as it is
/// written, if it plays once; its sink.
fn start(audio: &mut AudioManager, sound: &str, loops: bool, secs: f32) -> Option<u64> {
    let path = file(sound);
    if let Err(e) = audio.load_sound(sound, &path.to_string_lossy()) {
        tracing::error!(path = %path.display(), %e, "a theme did not load");
        return None;
    }
    let started = if loops {
        audio.crossfade(None, sound, secs)
    } else {
        audio.play_with(sound, &PlayOptions::on_bus(Mixer::MUSIC))
    };
    started
        .map_err(|e| tracing::error!(%sound, %e, "a theme did not play"))
        .ok()
}

/// The file of `sound`.
fn file(sound: &str) -> std::path::PathBuf {
    crate::data::root().join(format!("assets/audio/{sound}.ogg"))
}

/// What should be playing, with or without a `battle` in sight; `None` without a match.
fn theme(world: &World, battle: bool) -> Option<Theme> {
    let viewer = world.get_resource::<crate::view::Viewer>()?.player;
    let nations = world.get_resource::<crate::sim::Nations>()?;
    // (one who plays no side, a showcase's onlooker, hears the first's)
    let nation = nations
        .0
        .get(&viewer)
        .or_else(|| nations.0.values().next())?
        .clone();
    let mood = match world.get_resource::<Outcome>() {
        Some(o) if o.winner == Some(viewer) => Mood::Victory,
        Some(o)
            if o.winner.is_some()
                || o.defeated.contains(&viewer)
                || o.surrendered.contains(&viewer) =>
        {
            Mood::Defeat
        }
        _ if battle => Mood::Battle,
        _ => Mood::Calm,
    };
    Some(Theme {
        nation,
        mood,
        industrial: crate::sim::age::of(world, viewer) == Age::Industrial,
    })
}

#[cfg(test)]
mod tests {
    use gizmo::audio::OfflineMix;

    use super::*;
    use crate::data::GameData;
    use crate::sim::{Ages, Nations, PlayerId, Scenario};

    const ME: PlayerId = PlayerId(0);
    const DT: f32 = 1.0 / 20.0;
    /// The mix's rate, a low one: what is played is silence.
    const RATE: u32 = 8_000;

    /// A match, its music and the mix a device would play.
    struct Heard {
        world: World,
        music: Music,
        mix: OfflineMix,
    }

    /// A duel heard by its first player, of a nation of the test's own: `themes` is what music it
    /// has, each a minute long.
    fn heard(nation: &str, themes: &[&str]) -> Heard {
        let mut data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        data.rules.waves.clear();
        let mut world = World::new();
        crate::sim::setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
        world
            .get_resource_mut::<Nations>()
            .unwrap()
            .0
            .insert(ME, nation.into());
        world.insert_resource(crate::view::Viewer { player: ME });
        let (audio, mix) = AudioManager::offline(1, RATE);
        world.insert_resource(audio);
        for theme in themes {
            put(nation, theme);
        }
        Heard {
            world,
            music: Music::default(),
            mix,
        }
    }

    fn put(nation: &str, theme: &str) {
        let minute = vec![0.0; RATE as usize * 60];
        gizmo::core::vfs::mount_file(
            &file(&format!("music/{nation}/{theme}")).to_string_lossy(),
            gizmo::audio::synth::wav_from_samples(&minute, RATE),
        );
    }

    impl Heard {
        /// `seconds` of the match, `blows` landing in sight each second.
        fn pass(&mut self, seconds: f32, blows: f32) {
            let mut due = 0.0;
            for _ in 0..(seconds / DT).round() as u32 {
                due += blows * DT;
                let landed = due as usize;
                due -= landed as f32;
                update(&mut self.world, &mut self.music, landed, DT);
                self.world
                    .get_resource_mut::<AudioManager>()
                    .unwrap()
                    .tick(DT);
                self.mix.pull((RATE as f32 * DT) as usize);
            }
        }

        /// The theme playing, and how loud each sink is of its own: 0 for one silent under another.
        fn plays(&self) -> (Option<&str>, Vec<f32>) {
            let audio = self.world.get_resource::<AudioManager>().unwrap();
            let theme = self.music.playing.as_ref();
            (
                theme.and_then(|(s, _)| s.rsplit('/').next()),
                (1..20)
                    .filter(|id| audio.is_playing(*id))
                    .map(|id| audio.mixer().fade_of(id))
                    .collect(),
            )
        }

        fn decide(&mut self, winner: PlayerId) {
            self.world.get_resource_mut::<Outcome>().unwrap().winner = Some(winner);
        }
    }

    #[test]
    fn a_battle_turns_the_music_and_the_start_theme_goes_on_after_it() {
        let mut m = heard("test_battle", &["start", "battle"]);
        m.pass(10.0, 0.0);
        assert_eq!(m.plays(), (Some("start"), vec![1.0]));
        let calm = m.music.playing.clone();
        // A tower shooting at a scout is no battle.
        m.pass(20.0, 1.0);
        assert_eq!(m.plays(), (Some("start"), vec![1.0]));
        // Ten a side are: the start theme falls silent but is not stopped.
        m.pass(10.0, 8.0);
        assert_eq!(m.plays(), (Some("battle"), vec![0.0, 1.0]));
        // Over: not at the first lull, but soon; the start theme comes back where it has got to.
        m.pass(3.0, 0.0);
        assert_eq!(m.plays().0, Some("battle"));
        m.pass(30.0, 0.0);
        assert_eq!(
            m.plays(),
            (Some("start"), vec![1.0]),
            "the battle's is stopped"
        );
        assert_eq!(m.music.playing, calm, "the same one, not from its start");
    }

    #[test]
    fn the_match_s_end_plays_its_theme_once() {
        for (winner, theme) in [(ME, "victory"), (PlayerId(1), "defeat")] {
            let nation = format!("test_{theme}");
            let mut m = heard(&nation, &["start", "battle", "victory", "defeat"]);
            m.pass(5.0, 0.0);
            m.pass(5.0, 8.0);
            m.decide(winner);
            m.pass(5.0, 8.0);
            assert_eq!(m.plays(), (Some(theme), vec![1.0]), "nothing left under it");
            m.pass(60.0, 0.0);
            assert_eq!(m.plays().1, Vec::<f32>::new(), "{theme} is over");
        }
    }

    #[test]
    fn the_industrial_age_is_orchestral_where_there_is_such_a_version() {
        let mut m = heard("test_industrial", &["start", "industrial_start", "battle"]);
        m.pass(5.0, 0.0);
        assert_eq!(m.plays().0, Some("start"));
        let mut ages = m.world.get_resource_mut::<Ages>().unwrap();
        ages.0.insert(ME, Age::Industrial);
        drop(ages);
        m.pass(10.0, 0.0);
        assert_eq!(m.plays(), (Some("industrial_start"), vec![1.0]));
        m.pass(10.0, 8.0);
        assert_eq!(m.plays().0, Some("battle"), "no orchestral one is made");
    }

    /// Today's nations have a start theme alone: it plays the whole match through.
    #[test]
    fn with_no_other_theme_made_the_start_theme_plays_on() {
        let mut m = heard("test_start_only", &["start"]);
        m.pass(10.0, 0.0);
        let calm = m.music.playing.clone();
        m.pass(20.0, 8.0);
        m.decide(ME);
        m.pass(5.0, 0.0);
        assert_eq!(m.plays(), (Some("start"), vec![1.0]));
        assert_eq!(m.music.playing, calm);
    }

    /// A browser's music comes after the match has started.
    #[test]
    fn music_that_comes_late_is_played_when_it_is_there() {
        let mut m = heard("test_late", &[]);
        m.pass(12.0, 0.0);
        assert_eq!(m.plays().0, None);
        put("test_late", "start");
        m.pass(LOOK_AGAIN_S + 0.1, 0.0);
        assert_eq!(m.plays().0, Some("start"));
    }
}
