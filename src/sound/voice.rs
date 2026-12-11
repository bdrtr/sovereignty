//! The units' voices (design document, section 10): those of the viewer's nation answer them in its
//! own language, when they are picked, sent and sent to fight. What they say, and who says it, is
//! docs/art/voices.md.
//!
//! The lines are by what a unit is ([`Role`]), and a kind's own is taken before its role's. Their
//! files are `assets/audio/voice/<nation>/<role or kind>_<line>_<n>.ogg`, `n` from 1; what has no
//! file is not said. None is recorded yet.

use std::collections::{BTreeMap, BTreeSet};

use gizmo::audio::{AudioManager, Mixer, PlayOptions};
use gizmo::prelude::*;
use gizmo::rts::Selection;

use crate::data::GameData;
use crate::sim::{CommandKind, SimId, SimIndex, SimUnit};
use crate::view::{SimView, Viewer};

/// How long until the same line of the same speaker is said again, seconds.
const AGAIN_S: f32 = 3.0;

/// What a unit says something about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Line {
    /// It was picked.
    Picked,
    /// It was sent somewhere, or put to work.
    Sent,
    /// It was sent to attack.
    Fight,
}

impl Line {
    fn name(self) -> &'static str {
        match self {
            Line::Picked => "picked",
            Line::Sent => "sent",
            Line::Fight => "fight",
        }
    }
}

/// What a unit is, to speak.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Role {
    Soldier,
    Archer,
    Rider,
    Gunner,
    Sailor,
    Priest,
    Driver,
    Villager,
}

impl Role {
    /// Of a unit with these `tags`: a ship's crew before all, and a horse archer a rider.
    fn of(tags: &[String]) -> Self {
        let is = |tag: &str| tags.iter().any(|t| t == tag);
        if is("ship") {
            Role::Sailor
        } else if is("siege") {
            Role::Gunner
        } else if is("villager") {
            Role::Villager
        } else if is("priest") {
            Role::Priest
        } else if is("cavalry") {
            Role::Rider
        } else if is("archer") {
            Role::Archer
        } else if is("infantry") {
            Role::Soldier
        } else {
            Role::Driver
        }
    }

    fn name(self) -> &'static str {
        match self {
            Role::Soldier => "soldier",
            Role::Archer => "archer",
            Role::Rider => "rider",
            Role::Gunner => "gunner",
            Role::Sailor => "sailor",
            Role::Priest => "priest",
            Role::Driver => "driver",
            Role::Villager => "villager",
        }
    }
}

/// The orders the viewer gave this frame (a resource), for those they went to to answer.
#[derive(Default)]
struct Given(Vec<CommandKind>);

/// Tells the voices what the viewer ordered.
pub fn ordered(world: &mut World, orders: Vec<CommandKind>) {
    if !orders.is_empty() {
        world
            .get_resource_mut_or_default::<Given>()
            .0
            .extend(orders);
    }
}

/// Lets go of the orders given (a world with no sound).
pub(super) fn forget(world: &mut World) {
    if let Some(mut given) = world.get_resource_mut::<Given>() {
        given.0.clear();
    }
}

/// Who was picked last, and what was said when.
#[derive(Default)]
pub(super) struct Voices {
    now: f32,
    picked: BTreeSet<SimId>,
    /// The sink of the line being said.
    saying: Option<u64>,
    /// When each speaker last said each line, and which take of it.
    said: BTreeMap<(String, Line), (f32, u32)>,
    /// How many takes there are of each line looked for, by its sound's name without the number.
    takes: BTreeMap<String, u32>,
}

/// Lets the units picked or ordered since the last frame answer.
pub(super) fn update(world: &mut World, voices: &mut Voices, dt: f32) {
    voices.now += dt;
    let given = world
        .get_resource_mut::<Given>()
        .map(|mut g| std::mem::take(&mut g.0))
        .unwrap_or_default();
    let picked = selected(world);
    let new = picked.iter().any(|id| !voices.picked.contains(id));
    let answering = given
        .iter()
        .filter_map(answered)
        .next()
        .map(|(line, units)| (line, units.to_vec()))
        .or_else(|| new.then(|| (Line::Picked, picked.iter().copied().collect())));
    voices.picked = picked;
    let Some((line, units)) = answering else {
        return;
    };
    let Some((nation, kind, role)) = speaker(world, &units) else {
        return;
    };
    if let Some(mut audio) = world.get_resource_mut::<AudioManager>() {
        voices.say(&mut audio, &nation, &[&kind, role.name()], line);
    }
}

impl Voices {
    /// Says `line` as the first of `who` that has it recorded, unless someone is speaking or it was
    /// just said.
    fn say(&mut self, audio: &mut AudioManager, nation: &str, who: &[&str], line: Line) {
        if self.saying.is_some_and(|id| audio.is_playing(id)) {
            return;
        }
        let found = who.iter().find_map(|who| {
            let name = format!("voice/{nation}/{who}_{}", line.name());
            let takes = *self
                .takes
                .entry(name.clone())
                .or_insert_with(|| load(audio, &name));
            (takes > 0).then(|| (who.to_string(), name, takes))
        });
        let Some((who, name, takes)) = found else {
            return;
        };
        let key = (who, line);
        let last = self.said.get(&key).copied();
        if last.is_some_and(|(at, _)| self.now - at < AGAIN_S) {
            return;
        }
        // Its takes in turn.
        let take = last.map_or(0, |(_, t)| t) % takes + 1;
        match audio.play_with(
            &format!("{name}_{take}"),
            &PlayOptions::on_bus(Mixer::VOICE),
        ) {
            Ok(id) => {
                tracing::trace!(sound = %name, take, "a unit speaks");
                self.saying = Some(id);
            }
            Err(e) => tracing::warn!(sound = %name, take, %e, "a line was not said"),
        }
        self.said.insert(key, (self.now, take));
    }
}

/// Reads the takes there are of the line `name`; how many.
fn load(audio: &mut AudioManager, name: &str) -> u32 {
    let mut takes = 0;
    loop {
        let sound = format!("{name}_{}", takes + 1);
        let path = crate::data::root().join(format!("assets/audio/{sound}.ogg"));
        if !gizmo::core::vfs::exists(&path) {
            return takes;
        }
        if let Err(e) = audio.load_sound(&sound, &path.to_string_lossy()) {
            tracing::error!(path = %path.display(), %e, "a line did not load");
            return takes;
        }
        takes += 1;
    }
}

/// What the units an order went to say to it, and who they are; `None` for one they do not answer:
/// to stop, how to stand, or one for a building.
fn answered(order: &CommandKind) -> Option<(Line, &[SimId])> {
    let (line, units): (Line, &[SimId]) = match order {
        CommandKind::Attack { units, .. } => (Line::Fight, units),
        CommandKind::Move { units, .. }
        | CommandKind::Gather { units, .. }
        | CommandKind::Build { units, .. }
        | CommandKind::BuildLine { units, .. }
        | CommandKind::BuildSpan { units, .. }
        | CommandKind::Construct { units, .. }
        | CommandKind::Trade { units, .. }
        | CommandKind::Haul { units, .. }
        | CommandKind::Garrison { units, .. }
        | CommandKind::Board { units, .. }
        | CommandKind::Unload { units, .. } => (Line::Sent, units),
        CommandKind::SetUp { unit, .. } => (Line::Sent, std::slice::from_ref(unit)),
        _ => return None,
    };
    (!units.is_empty()).then_some((line, units))
}

/// The viewer's own units in the selection.
fn selected(world: &World) -> BTreeSet<SimId> {
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return BTreeSet::new();
    };
    let Some(selection) = world.get_resource::<Selection>() else {
        return BTreeSet::new();
    };
    let views = world.query::<&SimView>();
    let units = world.query::<&SimUnit>();
    selection
        .entities()
        .iter()
        .filter_map(|&e| views.get(e))
        .filter(|v| units.get(v.sim).is_some_and(|u| u.owner == viewer))
        .map(|v| v.id)
        .collect()
}

/// Who speaks for `units`: the nation, and the kind and role most of them are (a tie to the
/// fighters).
fn speaker(world: &World, units: &[SimId]) -> Option<(String, String, Role)> {
    let data = world.get_resource::<GameData>()?;
    let index = world.get_resource::<SimIndex>()?;
    let sims = world.query::<&SimUnit>();
    let mut roles: BTreeMap<Role, BTreeMap<String, usize>> = BTreeMap::new();
    let mut owner = None;
    for unit in units.iter().filter_map(|&id| sims.get(index.entity(id)?)) {
        let Some(def) = data.unit(&unit.kind) else {
            continue;
        };
        owner = owner.or(Some(unit.owner));
        *roles
            .entry(Role::of(&def.tags))
            .or_default()
            .entry(unit.kind.clone())
            .or_default() += 1;
    }
    let most = |kinds: &BTreeMap<String, usize>| kinds.values().sum::<usize>();
    let (role, kinds) = roles
        .iter()
        .rev()
        .max_by_key(|(_, kinds)| most(kinds))
        .map(|(r, k)| (*r, k))?;
    let kind = kinds.iter().max_by_key(|(_, n)| **n)?.0.clone();
    let nation = world
        .get_resource::<crate::sim::Nations>()?
        .0
        .get(&owner?)
        .cloned()?;
    Some((nation, kind, role))
}

#[cfg(test)]
mod tests {
    use gizmo::audio::OfflineMix;
    use gizmo::rts::SelectMode;

    use super::*;
    use crate::sim::{Nations, PlayerId, Scenario};

    const ME: PlayerId = PlayerId(0);
    const RATE: u32 = 8_000;

    /// A match, its voices and the mix a device would play.
    struct Heard {
        world: World,
        voices: Voices,
        mix: OfflineMix,
    }

    /// A duel of a nation of the test's own whose units have these `lines` (`rider_sent_1`), each
    /// a second long.
    fn heard(nation: &str, lines: &[&str]) -> Heard {
        let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        let mut world = World::new();
        crate::sim::setup(&mut world, data, &Scenario::test_duel()).expect("the duel sets up");
        let mut nations = world.get_resource_mut::<Nations>().unwrap();
        nations.0.insert(ME, nation.into());
        drop(nations);
        world.insert_resource(Viewer { player: ME });
        world.insert_resource(Selection::default());
        let (audio, mix) = AudioManager::offline(1, RATE);
        world.insert_resource(audio);
        for line in lines {
            let path = crate::data::root().join(format!("assets/audio/voice/{nation}/{line}.ogg"));
            let second = vec![0.0; RATE as usize];
            gizmo::core::vfs::mount_file(
                &path.to_string_lossy(),
                gizmo::audio::synth::wav_from_samples(&second, RATE),
            );
        }
        Heard {
            world,
            voices: Voices::default(),
            mix,
        }
    }

    impl Heard {
        /// A unit of `kind`, and the view the player picks it by.
        fn unit(&mut self, kind: &str, owner: PlayerId) -> (SimId, Entity) {
            let id = crate::sim::spawn_for_test(&mut self.world, kind, owner, Vec2::ZERO);
            let sim = self.world.get_resource::<SimIndex>().unwrap().entity(id);
            let sim = sim.unwrap();
            (id, self.world.spawn_bundle((SimView { id, sim },)))
        }

        fn pick(&mut self, views: &[Entity]) {
            let mut selection = self.world.get_resource_mut::<Selection>().unwrap();
            selection.apply(views, SelectMode::Replace);
        }

        fn attack(&mut self, units: &[SimId]) {
            let units = units.to_vec();
            let target = SimId(0);
            ordered(&mut self.world, vec![CommandKind::Attack { units, target }]);
        }

        fn go(&mut self, units: &[SimId]) {
            let (units, to) = (units.to_vec(), Vec2::ZERO);
            ordered(&mut self.world, vec![CommandKind::Move { units, to }]);
        }

        /// One frame, then `seconds` in which nothing is asked: what was said in that frame.
        fn says(&mut self, seconds: f32) -> Option<String> {
            let before = self.voices.saying;
            update(&mut self.world, &mut self.voices, 0.05);
            let said = self.voices.saying.filter(|id| Some(*id) != before);
            let line = said.and_then(|_| {
                let last = self.voices.said.iter();
                last.max_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
                    .map(|((who, line), (_, take))| format!("{who}_{}_{take}", line.name()))
            });
            for _ in 0..(seconds / 0.05) as u32 {
                let mut audio = self.world.get_resource_mut::<AudioManager>().unwrap();
                audio.tick(0.05);
                drop(audio);
                self.mix.pull(RATE as usize / 20);
                update(&mut self.world, &mut self.voices, 0.05);
            }
            line
        }
    }

    #[test]
    fn a_unit_answers_when_picked_sent_and_sent_to_fight() {
        let lines = [
            "soldier_picked_1",
            "soldier_picked_2",
            "soldier_sent_1",
            "soldier_fight_1",
        ];
        let mut m = heard("test_voices", &lines);
        let (a, view_a) = m.unit("militia", ME);
        let (_, view_b) = m.unit("swordsman", ME);
        m.pick(&[view_a]);
        assert_eq!(m.says(4.0).as_deref(), Some("soldier_picked_1"));
        assert_eq!(m.says(4.0), None, "once, not while it stays picked");
        m.go(&[a]);
        assert_eq!(m.says(4.0).as_deref(), Some("soldier_sent_1"));
        m.attack(&[a]);
        assert_eq!(m.says(4.0).as_deref(), Some("soldier_fight_1"));
        // Another joins: they answer, with the next of their lines.
        m.pick(&[view_a, view_b]);
        assert_eq!(m.says(4.0).as_deref(), Some("soldier_picked_2"));
        // One of them gone (fallen, or let go): nobody was picked.
        m.pick(&[view_b]);
        assert_eq!(m.says(4.0), None);
    }

    #[test]
    fn no_one_talks_over_another_nor_says_the_same_at_once_again() {
        let mut m = heard("test_turns", &["soldier_sent_1", "rider_sent_1"]);
        let (soldier, _) = m.unit("militia", ME);
        let (rider, _) = m.unit("scout", ME);
        m.go(&[soldier]);
        assert_eq!(m.says(0.5).as_deref(), Some("soldier_sent_1"));
        m.go(&[rider]);
        assert_eq!(m.says(1.0), None, "the soldier is speaking");
        m.go(&[soldier]);
        assert_eq!(m.says(0.2), None, "it just said that");
        m.go(&[rider]);
        assert_eq!(m.says(3.0).as_deref(), Some("rider_sent_1"));
        m.go(&[soldier]);
        assert_eq!(m.says(1.0).as_deref(), Some("soldier_sent_1"));
    }

    #[test]
    fn most_of_them_speak_and_a_kind_with_lines_of_its_own_says_those() {
        let lines = ["soldier_sent_1", "archer_sent_1", "janissary_sent_1"];
        let mut m = heard("test_most", &lines);
        let mut of = |kind: &str| m.unit(kind, ME).0;
        let (spearman, archers, janissary) = (
            of("spearman"),
            [of("archer"), of("crossbowman")],
            of("janissary"),
        );
        m.go(&[spearman, archers[0], archers[1]]);
        assert_eq!(m.says(4.0).as_deref(), Some("archer_sent_1"));
        m.go(&[janissary]);
        assert_eq!(m.says(4.0).as_deref(), Some("janissary_sent_1"));
    }

    /// Nothing is recorded today; and another player's unit does not answer the viewer.
    #[test]
    fn with_no_lines_or_no_unit_of_theirs_there_is_silence() {
        let mut m = heard("test_silent", &[]);
        let (mine, view) = m.unit("militia", ME);
        m.pick(&[view]);
        m.go(&[mine]);
        assert_eq!(m.says(1.0), None);
        let mut m = heard("test_theirs", &["soldier_picked_1"]);
        let (_, view) = m.unit("militia", PlayerId(1));
        m.pick(&[view]);
        assert_eq!(m.says(1.0), None);
    }

    /// Who is who, over every unit there is: no soldier is left among the drivers.
    #[test]
    fn every_unit_has_its_role() {
        let data = GameData::load(&crate::data::default_dir()).expect("repository data loads");
        let role = |kind: &str| Role::of(&data.unit(kind).unwrap().tags);
        for (kind, is) in [
            ("villager", Role::Villager),
            ("militia", Role::Soldier),
            ("janissary", Role::Soldier),
            ("longbowman", Role::Archer),
            ("mangudai", Role::Rider),
            ("scout", Role::Rider),
            ("ram", Role::Gunner),
            ("field_gun", Role::Gunner),
            ("priest", Role::Priest),
            ("galleon", Role::Sailor),
            ("steam_frigate", Role::Sailor),
            ("caravan", Role::Driver),
        ] {
            assert_eq!(role(kind), is, "{kind}");
        }
        let drivers: Vec<&str> = data
            .units
            .keys()
            .map(String::as_str)
            .filter(|kind| role(kind) == Role::Driver)
            .collect();
        assert_eq!(
            drivers,
            [
                "caravan",
                "ger_cart",
                "horse_wagon",
                "ox_cart",
                "steam_locomotive"
            ]
        );
    }
}
