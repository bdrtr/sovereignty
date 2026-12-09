//! The computer opponent's rules (design document section 12, "Yapay zekâ rakip"):
//! `data/ai/strategy.ron` says what it counts, how each of the
//! six priorities is scored from what it knows, and how a personality leans; `data/ai/plan.ron`
//! what each priority reaches for and how the plan is carried out. `ai` reads them; the simulation
//! never does.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::Age;

/// The six things the strategy layer weighs once a second (section 12, "Strateji puanları"): the
/// one scored highest is what the player pursues until the next weighing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Priority {
    Economy,
    Army,
    Regions,
    Defence,
    Age,
    Wonder,
}

impl Priority {
    pub const ALL: [Priority; 6] = [
        Priority::Economy,
        Priority::Army,
        Priority::Regions,
        Priority::Defence,
        Priority::Age,
        Priority::Wonder,
    ];
}

/// What the player knows, each as a share from 0 to 1 (`ai::perception` says how each is
/// measured).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Input {
    /// How far its villagers are below the age's target: 1 with none, 0 at the target.
    VillagerShortfall,
    /// The share of its villagers standing idle.
    IdleVillagers,
    /// The share of food, wood and gold of which its base holds less than [`StrategyRules::low_stock`].
    Depleted,
    /// The rivals' army it has seen (at least [`StrategyRules::assumed_army`]), against its own:
    /// 1 all theirs, 0 all its own.
    EnemyArmy,
    /// Its own army against the rivals' it has seen: 1 − [`Input::EnemyArmy`].
    OwnArmy,
    /// The time since it last went to war, against [`StrategyRules::attack_rest`].
    SinceAttack,
    /// The share of the neutral regions no one holds or a rival holds.
    OpenRegions,
    /// How far its sovereignty points are behind the best rival's, against the match's target:
    /// ½ even, 1 a tenth of the target or more behind.
    PointsBehind,
    /// The rivals' soldiers it sees in its base, against its own army there and then.
    Threat,
    /// Its villagers and buildings lost within [`StrategyRules::loss_window`], against
    /// [`StrategyRules::loss_scale`].
    Losses,
    /// How much of the next age's price it holds (the least covered resource).
    AgeAffordable,
    /// 1 when the next age's buildings and technology are in place, else ½.
    AgeReady,
    /// 1 when a rival is in a later age, else 0.
    RivalAhead,
    /// How much of the wonder's price it holds (the least covered resource).
    WonderAffordable,
    /// 1 − [`Input::Threat`].
    BaseSafe,
}

/// How an input becomes a score, both 0 to 1 (`gizmo::ai`'s curves).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum Curve {
    /// `m x + b`, clamped.
    Linear { m: f32, b: f32 },
    /// An S rising through ½ at `c`, steeper with `k` (falling with a negative `k`).
    Logistic { k: f32, c: f32 },
}

/// One input of a priority's score: its curve, and how much it counts (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consideration {
    pub input: Input,
    pub curve: Curve,
    pub weight: f32,
}

/// The whole of `data/ai/strategy.ron`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrategyRules {
    /// The unit tag that makes a villager.
    pub villager: String,
    /// What it remembers of the rivals' logistics, as raid targets (section 12: "Rakibin
    /// taşıyıcılarını ve ray hatlarını baskın hedefi olarak puanlar"): units with the `carrier`
    /// tag, and buildings of the `haulage` kinds.
    pub carrier: String,
    pub haulage: Vec<String>,
    /// The villagers wanted in each age (section 12: 20, 35, 50, 50).
    pub villagers: BTreeMap<Age, u32>,
    /// How far about a town center of its own the base reaches, metres.
    pub base_radius: f32,
    /// Below this much of a resource left in its base's nodes, whole units, the resource runs out.
    pub low_stock: u32,
    /// How long a rival's unit seen is remembered once out of sight, seconds.
    pub memory: f32,
    /// How far back its losses are counted, seconds; and how many count as the most.
    pub loss_window: f32,
    pub loss_scale: u32,
    /// How far behind the best rival's sovereignty points count as the most, a share of the
    /// match's target.
    pub points_span: f32,
    /// The rivals' army it takes there to be at least, by what it costs, seen or not: an army
    /// out of sight is not no army.
    pub assumed_army: u32,
    /// The time after going to war by which it is fully rested, seconds.
    pub attack_rest: f32,
    /// What the priority it already pursues gains in the weighing, so it does not flip between
    /// two scored nearly alike.
    pub sticky: f32,
    /// How each priority is scored: its considerations' scores multiplied (one at 0 rules it out).
    pub priorities: BTreeMap<Priority, Vec<Consideration>>,
    /// The personalities (section 12, "Kişilikler"), by id; one picked a match.
    pub personalities: BTreeMap<String, Personality>,
}

/// A computer player's personality (section 12, "Kişilikler": the conqueror leans to the army and
/// attack, the architect to the economy and the wonder, the raider to early raids and hunting
/// villagers, the guardian to defence and holding regions).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Personality {
    /// What each priority's score is multiplied by, 0 to 1.
    pub lean: BTreeMap<Priority, f32>,
    /// How soon after going to war it is rested enough to go again, a share of the rules'
    /// `attack_rest`.
    pub rest: f32,
    /// Its raiders hunt the rivals' villagers seen away from their town centers, at any difficulty
    /// that raids (not only at one that hunts).
    pub hunts: bool,
    /// Riders (the raid's tag) it trains before any other soldier where a building trains them,
    /// counting those in training: a raiding party early.
    pub riders: u32,
    /// Soldiers it keeps at the flag point of each neutral region it holds (`ai::guard`).
    pub guards: u32,
}

impl StrategyRules {
    /// What is wrong with the rules, if anything.
    pub fn problem(&self) -> Option<String> {
        if self.base_radius <= 0.0
            || self.memory < 0.0
            || self.loss_window <= 0.0
            || self.attack_rest <= 0.0
        {
            return Some(
                "base_radius, loss_window and attack_rest are above zero, memory not below".into(),
            );
        }
        if self.loss_scale == 0
            || !(0.0..1.0).contains(&self.sticky)
            || !(self.points_span > 0.0 && self.points_span <= 1.0)
        {
            return Some(
                "loss_scale is above zero, sticky a share below 1, points_span a share above 0"
                    .into(),
            );
        }
        for age in [Age::Tribal, Age::Kingdom, Age::Empire, Age::Sovereignty] {
            if !self.villagers.get(&age).is_some_and(|n| *n > 0) {
                return Some(format!(
                    "villagers: the {age:?} age needs a target above zero"
                ));
            }
        }
        for p in Priority::ALL {
            let Some(list) = self.priorities.get(&p) else {
                return Some(format!("priorities: {p:?} is not scored"));
            };
            if list.is_empty() || list.iter().any(|c| !(c.weight > 0.0 && c.weight <= 1.0)) {
                return Some(format!(
                    "priorities: {p:?} needs a consideration, each weighing above 0 and at most 1"
                ));
            }
        }
        if self.personalities.is_empty() {
            return Some("personalities: at least one".into());
        }
        for (id, personality) in &self.personalities {
            if Priority::ALL.iter().any(|p| {
                !personality
                    .lean
                    .get(p)
                    .is_some_and(|w| *w > 0.0 && *w <= 1.0)
            }) {
                return Some(format!(
                    "personality \"{id}\": every priority leans above 0 and at most 1"
                ));
            }
            if personality.rest.is_nan() || personality.rest <= 0.0 {
                return Some(format!("personality \"{id}\": rest is a share above 0"));
            }
        }
        None
    }

    /// The villagers wanted in `age`: its own target, or the last one given before it.
    pub fn villagers_in(&self, age: Age) -> u32 {
        self.villagers
            .range(..=age)
            .next_back()
            .map_or(0, |(_, n)| *n)
    }
}

/// A fact the plan layer reaches for (section 12, "Plan"): true or false of a player now.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum Fact {
    /// Its villagers at the age's target ([`StrategyRules::villagers`]).
    Villagers,
    /// Its army at least [`ArmyWanted`]'s strength.
    Army,
    /// It went to war within [`PlanRules::attack_hold`].
    Attacked,
    /// It holds one neutral region more than when it set out to take one.
    Region,
    /// The threat in its base below [`PlanRules::defended_below`].
    Defended,
    /// In the age after its own.
    NextAge,
    /// A finished building of this kind of its own (its nation's own kind where it stands in).
    Has(String),
    /// This technology researched.
    Tech(String),
    /// In this age or a later one.
    In(Age),
}

/// The army the plan layer wants before it fights: at least `least`, and `ratio` times the
/// rivals' army it knows of, both by what the soldiers cost.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmyWanted {
    pub least: u32,
    pub ratio: f32,
}

/// What the army is made of (section 12, "Ordu bileşimi"): the rivals' soldiers seen, counted, and
/// answered by section 5's counter table.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmyMix {
    /// The share of the army trained as a counter, for each share of the rivals' soldiers seen
    /// that it answers: 0.8 makes 40% of the training spearmen against 50% riders.
    pub counter: f32,
    /// The counter table, in order: a rival's soldier counts for the first row whose `seen` tag it
    /// carries, and is answered by units carrying the row's `train` tag.
    pub counters: Vec<Counter>,
}

/// What a computer player does at sea (section 12, "Lojistik ve deniz"): with a shore within
/// `shore_within` metres of its town center, a `harbour` and `boats` of the `boat` fishing; from
/// the `dockyard`'s age, warships to hold the sea regions — up to `warships` while some are not
/// its own, and as many as the rivals' it knows of. Its army goes where it cannot walk aboard a
/// `transport` (the harbour's), which sails once all are aboard or after `board_wait` seconds
/// with some ("Takımada'da çıkarma planlar").
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NavalRules {
    pub harbour: String,
    pub boat: String,
    pub boats: u32,
    pub dockyard: String,
    pub warships: u32,
    pub shore_within: f32,
    pub transport: String,
    pub board_wait: f32,
}

/// The army at war on several fronts (section 12, "Zorluk seviyeleri": "çoklu cephe"), as many as
/// its difficulty's `fronts`: each front's target at least `apart` metres from the others', and
/// `least` soldiers to a front.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrontRules {
    pub apart: f32,
    pub least: u32,
}

/// A small party of riders sent at the rivals' logistics it knows of (section 12): up to `party`
/// soldiers with the `tag`, none with fewer than `least`; a raid is under way until its target is
/// gone or forgotten, or its riders are.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RaidRules {
    pub tag: String,
    pub party: u32,
    pub least: u32,
}

/// How a computer player works what lies beyond its base (section 12, "Lojistik ve deniz"): a
/// store by a far node, and carriers hauling from it home.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogisticsRules {
    /// The building raised by a far node (the granary).
    pub store: String,
    /// The unit that hauls from it (the ox cart); no outpost is set up before it may be trained.
    pub carrier: String,
    /// How many carriers haul from each outpost.
    pub carriers: u32,
    /// How many outposts it keeps at most.
    pub most: u32,
    /// How far from its town center a node an outpost is set up by may be, metres.
    pub out_to: f32,
    /// How far from an outpost's store its villagers are sent to work, metres.
    pub around: f32,
    /// From the age these open in, a rail line from its base to an outpost: a `station` at each
    /// end, the `rail` between their platforms laid by `rail_builders` villagers, and `wagons` of
    /// the `wagon` hauling along it.
    pub station: String,
    pub rail: String,
    pub wagon: String,
    pub wagons: u32,
    pub rail_builders: u32,
}

/// The Industrial Age's (section 12 gives nothing for it): from the age its `factory` opens in, up
/// to `factories` of them raised by a town center, each making what the stock is shortest of
/// against the age's shares; `techs` researched in their order, one at a time; and once it may
/// train the `locomotive`, its rail line's station trains those in place of the logistics' wagons.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndustryRules {
    pub factory: String,
    pub factories: u32,
    pub techs: Vec<String>,
    pub locomotive: String,
}

/// One row of the counter table.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counter {
    pub seen: String,
    pub train: String,
}

/// What share of the villagers works food, wood and gold.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shares {
    pub food: f32,
    pub wood: f32,
    pub gold: f32,
}

/// The whole of `data/ai/plan.ron`: what each priority reaches for, and how the plan is carried
/// out.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanRules {
    /// What each priority reaches for: every fact true.
    pub goals: BTreeMap<Priority, Vec<Fact>>,
    /// The buildings raised, in the order preferred, to meet an age's "kinds of an age" requirement.
    pub age_kinds: BTreeMap<Age, Vec<String>>,
    /// How the villagers share the work in each age (the last given before an age holds in it).
    pub shares: BTreeMap<Age, Shares>,
    /// How far from a town center villagers are sent to work, metres.
    pub reach: f32,
    /// How far from a town center villagers look for bushes and game before a farm is laid,
    /// metres.
    pub wild_food: f32,
    /// The building raised for room (`house`) and the one laid for food once the wild food is gone
    /// (`farm`).
    pub house: String,
    pub farm: String,
    /// What more of the villagers' share a resource gets while a step waits for it.
    pub short_shift: f32,
    /// How far from a town center a building that stands by no node is first tried, metres.
    pub build_near: f32,
    /// How near the population cap, in places, a house is raised.
    pub house_margin: u32,
    /// How many villagers a new foundation is given.
    pub builders: u32,
    /// How many villagers work one node at most, and one gold mine.
    pub per_node: u32,
    pub per_mine: u32,
    pub army: ArmyWanted,
    pub mix: ArmyMix,
    pub logistics: LogisticsRules,
    pub raid: RaidRules,
    pub fronts: FrontRules,
    pub naval: NavalRules,
    pub industry: IndustryRules,
    /// Units with any of these tags are not trained as the army (scouts scout), nor counted as
    /// the rivals' army to be answered.
    pub not_army: Vec<String>,
    /// How long going to war counts as under way, seconds: no new attack is ordered meanwhile.
    pub attack_hold: f32,
    /// Below this threat in its base, the base counts as defended.
    pub defended_below: f32,
    /// How often an order to the army is given again while it stands, seconds.
    pub reorder: f32,
    /// Advancing whatever is pursued (`None`: only when the age is the priority pursued).
    #[serde(default)]
    pub age_up: Option<AgeUp>,
    /// Claiming the open regions whatever is pursued (`None`: only as the Regions priority does).
    #[serde(default)]
    pub claim: Option<Claim>,
}

/// The map's open regions claimed beside whatever the strategy pursues, by its units of this tag
/// (its scout): each rides to the nearest neutral region no one holds and stands on its flag until
/// it is its owner's.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    pub tag: String,
    /// How many of them claim at most (the first by id); `None`, all of them.
    #[serde(default)]
    pub most: Option<u32>,
}

/// The next age pursued beside whatever the strategy pursues: once its villagers are this share
/// of the age's target, it raises the buildings the next age asks for and advances as soon as it
/// can pay — ahead of every other step, so the stock is saved for it.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgeUp {
    pub villagers: f32,
}

impl PlanRules {
    /// What is wrong with the rules against `data`, if anything.
    pub fn problem(&self, data: &super::GameData) -> Option<String> {
        if self.reach <= 0.0
            || self.attack_hold <= 0.0
            || self.reorder <= 0.0
            || !(0.0..1.0).contains(&self.defended_below)
        {
            return Some(
                "reach, attack_hold and reorder are above zero, defended_below a share below 1"
                    .into(),
            );
        }
        if self.builders == 0 || self.per_node == 0 || self.per_mine == 0 || self.army.ratio <= 0.0
        {
            return Some("builders, per_node, per_mine and the army's ratio are above zero".into());
        }
        if !self.shares.contains_key(&Age::Tribal)
            || self.shares.values().any(|s| {
                s.food < 0.0
                    || s.wood < 0.0
                    || s.gold < 0.0
                    || (s.food + s.wood + s.gold - 1.0).abs() > 0.01
            })
        {
            return Some(
                "shares: the Tribal age needs its shares, and each age's add up to 1".into(),
            );
        }
        for p in Priority::ALL {
            if !self.goals.get(&p).is_some_and(|g| !g.is_empty()) {
                return Some(format!("goals: {p:?} reaches for nothing"));
            }
        }
        if self.wild_food <= 0.0
            || self.build_near <= 0.0
            || !(0.0..=1.0).contains(&self.short_shift)
        {
            return Some("wild_food and build_near are above zero, short_shift a share".into());
        }
        let kinds = self
            .goals
            .values()
            .flatten()
            .filter_map(|f| if let Fact::Has(k) = f { Some(k) } else { None })
            .chain(self.age_kinds.values().flatten())
            .chain([&self.house, &self.farm]);
        for kind in kinds {
            if !data.buildings.contains_key(kind) {
                return Some(format!("no building \"{kind}\""));
            }
        }
        for fact in self.goals.values().flatten() {
            if let Fact::Tech(t) = fact {
                if !data.techs.contains_key(t) {
                    return Some(format!("no technology \"{t}\""));
                }
            }
        }
        let lg = &self.logistics;
        if !data
            .buildings
            .get(&lg.store)
            .is_some_and(|b| b.capacity.is_some() && b.trains.contains(&lg.carrier))
        {
            return Some(format!(
                "logistics: \"{}\" is no store that trains \"{}\"",
                lg.store, lg.carrier
            ));
        }
        if !data.unit(&lg.carrier).is_some_and(|u| u.haul.is_some()) {
            return Some(format!("logistics: \"{}\" is no carrier", lg.carrier));
        }
        if !data
            .buildings
            .get(&lg.station)
            .is_some_and(|b| b.capacity.is_some() && b.trains.contains(&lg.wagon))
            || !data.buildings.get(&lg.rail).is_some_and(|b| b.line)
        {
            return Some(format!(
                "logistics: \"{}\" is no store that trains \"{}\", or \"{}\" no line",
                lg.station, lg.wagon, lg.rail
            ));
        }
        if !data.unit(&lg.wagon).is_some_and(|u| u.haul.is_some()) {
            return Some(format!("logistics: \"{}\" is no carrier", lg.wagon));
        }
        if lg.carriers == 0
            || lg.most == 0
            || lg.out_to <= self.reach
            || lg.around <= 0.0
            || lg.wagons == 0
            || lg.rail_builders == 0
        {
            return Some(
                "logistics: carriers and most above zero, out_to beyond reach, around above zero"
                    .into(),
            );
        }
        let ind = &self.industry;
        if !data
            .buildings
            .get(&ind.factory)
            .is_some_and(|b| b.produces.is_some())
            || ind.factories == 0
        {
            return Some(format!(
                "industry: \"{}\" makes nothing, or no factories wanted",
                ind.factory
            ));
        }
        if let Some(t) = ind.techs.iter().find(|t| !data.techs.contains_key(*t)) {
            return Some(format!("industry: no technology \"{t}\""));
        }
        if !data
            .unit(&ind.locomotive)
            .is_some_and(|u| u.haul.is_some() && u.rails)
            || !data
                .buildings
                .get(&lg.station)
                .is_some_and(|b| b.trains.contains(&ind.locomotive))
        {
            return Some(format!(
                "industry: \"{}\" is no carrier on rails that \"{}\" trains",
                ind.locomotive, lg.station
            ));
        }
        let nv = &self.naval;
        let shore_trains = |b: &str, u: &str| {
            data.buildings
                .get(b)
                .is_some_and(|d| d.shore && d.trains.iter().any(|t| t == u))
        };
        if !shore_trains(&nv.harbour, &nv.boat)
            || !data
                .buildings
                .get(&nv.dockyard)
                .is_some_and(|d| d.shore && !d.trains.is_empty())
        {
            return Some(format!("naval: \"{}\" is no shore building training \"{}\", or \"{}\" none training warships", nv.harbour, nv.boat, nv.dockyard));
        }
        if !shore_trains(&nv.harbour, &nv.transport)
            || !data.unit(&nv.transport).is_some_and(|u| u.hold.is_some())
        {
            return Some(format!(
                "naval: \"{}\" trains no \"{}\" with a hold",
                nv.harbour, nv.transport
            ));
        }
        if nv.boats == 0 || nv.shore_within <= 0.0 || nv.board_wait <= 0.0 {
            return Some("naval: boats and shore_within above zero".into());
        }
        if self.fronts.apart <= 0.0 || self.fronts.least == 0 {
            return Some("fronts: apart above zero, a soldier to a front at least".into());
        }
        if self.raid.least == 0
            || self.raid.party < self.raid.least
            || !data.units.values().any(|u| u.tags.contains(&self.raid.tag))
        {
            return Some(format!(
                "raid: a party of at least one, no smaller than its least, of units tagged \"{}\"",
                self.raid.tag
            ));
        }
        if !(0.0..=1.0).contains(&self.mix.counter) {
            return Some("mix: counter is a share".into());
        }
        let tagged = |tag: &str| data.units.values().any(|u| u.tags.iter().any(|t| t == tag));
        if let Some(c) = self
            .mix
            .counters
            .iter()
            .find(|c| !tagged(&c.seen) || !tagged(&c.train))
        {
            return Some(format!(
                "mix: no unit is tagged \"{}\"",
                if tagged(&c.seen) { &c.train } else { &c.seen }
            ));
        }
        None
    }

    /// The shares in `age`: its own, or the last given before it.
    pub fn shares_in(&self, age: Age) -> Shares {
        self.shares
            .range(..=age)
            .next_back()
            .map(|(_, s)| *s)
            .expect("checked: the Tribal age has shares")
    }
}

/// One step of an opening, taken in the file's order: the next waits until this one is done.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum OpeningStep {
    /// Waits until it has this many villagers (they are trained all along, up to the age's target).
    Villagers(u32),
    /// From here its villagers are split so: so many on each resource, any beyond in the same
    /// proportion. Done at once.
    Work { food: u32, wood: u32, gold: u32 },
    /// One more building of this kind going up.
    Build(String),
    /// Units of this kind trained until it has `count` (alive or in training).
    Train { unit: String, count: u32 },
    /// This technology researched or under way.
    Research(String),
    /// Into the next age (done once under way).
    Advance,
}

impl OpeningStep {
    /// The building, unit or technology the step names, if any.
    fn names(&self) -> Option<&str> {
        match self {
            OpeningStep::Build(id)
            | OpeningStep::Research(id)
            | OpeningStep::Train { unit: id, .. } => Some(id),
            _ => None,
        }
    }
}

/// A nation's opening (section 12, "Açılışlar"): `data/ai/openings/<nation>.ron`, its first
/// minutes played by a build order rather than planned.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opening {
    /// The nation that plays it, its id in `data/nations/`.
    pub nation: String,
    /// When the plan layer takes over even if steps are left, seconds into the match.
    pub until: f32,
    pub steps: Vec<OpeningStep>,
}

impl Opening {
    /// What is wrong with the opening, if anything: its nation, its time, a step naming what is
    /// not in the data or not this nation's to have, a split of no one.
    pub fn problem(&self, data: &super::GameData) -> Option<String> {
        let Some(nation) = data.nations.get(&self.nation) else {
            return Some(format!(
                "\"{}\" is not a nation in data/nations/",
                self.nation
            ));
        };
        if self.until <= 0.0 || self.steps.is_empty() {
            return Some("an opening lasts above zero seconds and has steps".into());
        }
        for step in &self.steps {
            if let OpeningStep::Work { food, wood, gold } = step {
                if food + wood + gold == 0 {
                    return Some("a Work step puts someone to work".into());
                }
            }
            let Some(id) = step.names() else { continue };
            let known = match step {
                OpeningStep::Build(_) => data.buildings.contains_key(id),
                OpeningStep::Research(_) => data.techs.contains_key(id),
                _ => data.units.contains_key(id),
            };
            if !known {
                return Some(format!(
                    "\"{id}\" is not in the data as what the step names"
                ));
            }
            let others = data
                .nations
                .values()
                .filter(|n| n.id != nation.id)
                .any(|n| n.own_things().any(|t| t == id));
            if others || nation.replaces.contains_key(id) {
                return Some(format!("\"{id}\" is not the {}' to have", nation.name));
            }
        }
        None
    }
}

/// The whole of `data/ai/units.ron`: the unit layer's behaviour tree and the numbers its leaves
/// read (section 12, "Birim: hedef seç, kovala, geri çekil, okçuyla mesafe koru").
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitRules {
    /// The tree each of a computer player's soldiers runs every step; its leaves name what
    /// `ai::units` does.
    pub tree: gizmo::ai::BtNode,
    /// Below this share of its hit points, a soldier that sees an armed enemy falls back.
    pub retreat_below: f32,
    /// Within this many metres of its town center a fall back is over.
    pub safe_within: f32,
    /// A soldier whose attack reaches this many metres or more keeps away from blades.
    pub ranged_from: f32,
    /// How near a blade may come, metres, before such a soldier steps back.
    pub keep_away: f32,
    /// How far one step back takes it, metres.
    pub step_back: f32,
    /// How many times better a target must score than the one it fights to turn to it.
    pub switch_margin: f32,
    /// How much more an enemy that can strike back counts than one that cannot.
    pub armed_weight: f32,
    /// The distance, metres, at which a target counts half.
    pub half_at: f32,
    /// The least time between two orders to one soldier, seconds.
    pub order_every: f32,
}

impl UnitRules {
    /// What is wrong with the numbers, if anything.
    pub fn problem(&self) -> Option<String> {
        let positive = [
            self.safe_within,
            self.ranged_from,
            self.keep_away,
            self.step_back,
            self.armed_weight,
            self.half_at,
            self.order_every,
        ];
        if positive.iter().any(|v| *v <= 0.0) {
            return Some("distances, weights and order_every are above zero".into());
        }
        if !(0.0..=1.0).contains(&self.retreat_below) || self.switch_margin < 1.0 {
            return Some("retreat_below is a share and switch_margin at least one".into());
        }
        None
    }
}

/// The computer opponent's rules: `data/ai/strategy.ron`, `data/ai/plan.ron`, `data/ai/units.ron`
/// and the nations' openings, `data/ai/openings/*.ron` (by nation; a nation without one plans from
/// the start).
#[derive(Clone, Debug, PartialEq)]
pub struct AiData {
    pub strategy: StrategyRules,
    pub plan: PlanRules,
    pub units: UnitRules,
    pub openings: BTreeMap<String, Opening>,
}
