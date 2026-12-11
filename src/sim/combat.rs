//! Combat (design document, sections 5 and 13): picking a target, closing in, striking at the
//! attack's interval, arrows in flight, damage, death.
//!
//! Damage is `max(1, attack + bonus − armour)`: a bonus for each of the target's tags the attack
//! names (less what the target takes of it from such an attacker: the cataphract half the
//! spearmen's), the target's melee or pierce armour by the attack's kind (less the share the attack
//! goes through: the janissary's half). On a building the attack is its
//! `building_damage` if it has one (siege), the armour the building's, and every building carries
//! the tag `building` besides its own. A melee blow lands at once; a
//! pierce attack fires a [`SimProjectile`] that flies at the attack's speed to where its target
//! stood when it was loosed and strikes it only if it is still there (its body over that point): a
//! target that walked on is missed, and the shot falls, a siege shot still striking round where it
//! falls ([`Aim`]: ballistics aims where the target will be; the thumb ring's archers' arrows follow
//! it and never miss, and are lost if it dies first). Whatever reaches 0 hit points is removed the
//! same step — a building frees its ground; the corpse is the view's.
//!
//! Who a unit fights on its own depends on its [`Stance`] (design document, section 5: aggressive,
//! defensive — the default — stand ground, passive); a unit that is hit with nothing to fight turns
//! on whoever hit it, unless it is passive or standing its ground (an archer shooting from beyond a
//! spearman's sight is not left to shoot). A player's attack order is followed whatever the stance. Villagers start passive: they fight when told to. Every choice is made in [`SimId`]
//! order, nearest first and ties by id, so it is the same on every machine.

use std::collections::BTreeMap;
use std::sync::Arc;

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::building::SimBuilding;
use super::clock::HZ;
use super::health::Health;
use super::ids::{SimId, SimIndex};
use super::unit::{PrevPosition, SimUnit};
use super::PlayerId;
use crate::data::{AttackKind, GameData, Stat, UnitDef};
use crate::grid::CELL_SIZE;
use gizmo::physics::Velocity;

/// How far a defensive unit chases from where it stood before it turns back, metres (design
/// document, section 5).
pub const DEFENSIVE_CHASE: f32 = 12.0;
/// How far beyond the two bodies a melee blow reaches, metres: an arm and a weapon. Centre to
/// centre a blow lands from the attacker's radius, the target's and this (units.ron `radius`): a
/// spearman strikes a spearman from 1.5 m, a rider a villager from 2 m. It was 1.4 m centre to
/// centre for every unit, and a rider stood inside its target (playtest, 2026-11-30: "they go
/// too far into each other").
const WEAPON_REACH: f32 = 0.6;
/// How close to an attack-move's goal counts as there, metres.
const GOAL_SLACK: f32 = 1.4;
/// A body's radius when its unit is not in the data, metres: a person.
const DEFAULT_BODY: f32 = 0.4;
/// How far outside a building's footprint a melee attacker strikes it from, metres.
const BUILDING_REACH: f32 = 1.2;
/// Where an arrow leaves the archer and aims at its target: chest height, metres.
const SHOT_HEIGHT: f32 = 1.5;
/// How close an arrow comes to its target's chest before it lands, metres.
const ARROW_LANDS: f32 = 0.3;
/// How far a target may move before a chaser is sent after it again, metres.
const RETARGET: f32 = 0.5;

/// How a unit fights on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Stance {
    /// Attacks whatever it sees, even on the move, and chases it.
    Aggressive,
    /// Attacks what it sees while standing; chases up to [`DEFENSIVE_CHASE`] from its post, then
    /// goes back.
    Defensive,
    /// Attacks only what comes within reach, and never moves for it.
    StandGround,
    /// Never attacks on its own.
    Passive,
}

/// A unit that can fight: its stance, what it fights, and where it stands guard.
#[derive(Clone, Debug, PartialEq)]
pub struct Combat {
    pub stance: Stance,
    pub target: Option<SimId>,
    /// The target came from the player's order: followed whatever the stance.
    pub ordered: bool,
    /// Where it last stood idle: a defensive unit goes back here after a chase.
    pub post: Vec3,
    /// Steps until it may strike again.
    pub cooldown: u32,
    /// Where an attack-move goes: with nothing to fight, an aggressive unit walks on toward it.
    pub goal: Option<Vec3>,
    /// The last enemy that hit it.
    pub hit_by: Option<SimId>,
}
gizmo::core::impl_component!(Combat);

/// The step a unit was last hurt at (a component): out of combat is unhurt for a while.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LastHurt(pub u64);
gizmo::core::impl_component!(LastHurt);

/// Who struck a building last (a component).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StruckBy(pub SimId);
gizmo::core::impl_component!(StruckBy);

/// An arrow in flight.
#[derive(Clone, Debug, PartialEq)]
pub struct SimProjectile {
    pub id: SimId,
    pub owner: PlayerId,
    pub target: SimId,
    /// What it does when it lands, decided when it was fired.
    pub damage: f32,
    /// Who loosed it.
    pub from: SimId,
    /// Metres per step.
    pub step_length: f32,
    /// What else it strikes where it lands (a siege engine's shot).
    pub splash: Option<super::siege::Splash>,
    /// The point on the ground it flies to, fixed when it was loosed; `None` for an arrow that
    /// follows its target ([`Aim::Locked`]).
    pub aim: Option<Vec3>,
}

/// How a shot is aimed (design document, section 7: ballistics, the thumb ring).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    /// At where the target stands: a target that walks on is missed.
    WhereItStands,
    /// At where the target will be when the shot gets there, as it moves now (ballistics).
    Ahead,
    /// Following the target: it never misses (the thumb ring's archers).
    Locked,
}

/// How the shots of `owner`'s things carrying `tags` are aimed, by their technologies.
pub(super) fn aim_of(world: &World, owner: PlayerId, tags: &[String]) -> Aim {
    let Some(m) = world.get_resource::<super::Modifiers>() else {
        return Aim::WhereItStands;
    };
    if m.bonus(owner, tags, Stat::Homing) > 0.0 {
        Aim::Locked
    } else if m.bonus(owner, tags, Stat::Leads) > 0.0 {
        Aim::Ahead
    } else {
        Aim::WhereItStands
    }
}
gizmo::core::impl_component!(SimProjectile);

/// The combat state a new unit of `def` starts with, if it can fight.
pub(super) fn new_combat(def: &UnitDef, at: Vec3) -> Option<Combat> {
    def.attack.as_ref()?;
    let stance = if def.carry.is_some() {
        Stance::Passive
    } else {
        Stance::Defensive
    };
    Some(Combat {
        stance,
        target: None,
        ordered: false,
        post: at,
        cooldown: 0,
        goal: None,
        hit_by: None,
    })
}

/// The player's attack order: `unit` goes for `target` whatever its stance.
pub(super) fn order_attack(world: &mut World, unit: Entity, target: SimId) {
    if let Some(mut c) = world.query_mut::<&mut Combat>().get_mut(unit) {
        c.target = Some(target);
        c.ordered = true;
    }
}

/// A move or a stop: the unit stops fighting (its next post is where it ends up).
pub(super) fn disengage(world: &mut World, unit: Entity) {
    if let Some(mut c) = world.query_mut::<&mut Combat>().get_mut(unit) {
        c.target = None;
        c.ordered = false;
        c.goal = None;
    }
}

/// An attack-move: `unit` turns aggressive and makes for `goal`, fighting whatever it meets.
pub(super) fn attack_move(world: &mut World, unit: Entity, goal: Vec3) {
    if let Some(mut c) = world.query_mut::<&mut Combat>().get_mut(unit) {
        c.stance = Stance::Aggressive;
        c.goal = Some(goal);
        c.target = None;
        c.ordered = false;
    }
    walk(world, unit, goal);
}

pub(super) fn set_stance(world: &mut World, unit: Entity, stance: Stance) {
    if let Some(mut c) = world.query_mut::<&mut Combat>().get_mut(unit) {
        c.stance = stance;
        if stance == Stance::Passive && !c.ordered {
            c.target = None;
        }
    }
}

/// One step of combat: every fighter in id order, then the arrows, then the dead are removed.
/// Returns how many objects died.
pub(super) fn step(world: &mut World) -> usize {
    let fighters: Vec<Entity> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return 0;
        };
        let fighters = world.query::<&Combat>();
        index
            .iter()
            .filter(|(_, e)| fighters.get(*e).is_some())
            .map(|(_, e)| e)
            .collect()
    };
    index_units(world);
    index_buildings(world);
    let mut stats = Stats::default();
    for unit in fighters {
        think(world, unit, &mut stats);
    }
    // The towers, with the same view of where every unit stands.
    super::tower::step(world);
    // (outside this step, buildings come and go: the list is this step's)
    world.remove_resource::<Buildings>();
    fly(world);
    bury(world)
}

/// Each kind's fighting numbers for each player, this step: its definition with its attack and
/// its sight as the player's research has them ([`attack_of`], `modifiers::sight`). The same for
/// every unit of a kind and a player, so worked out once a step, not once a unit each step (roadmap,
/// phase 6: the simulation's step on a phone; `docs/perf.md`).
#[derive(Default)]
struct Stats(BTreeMap<PlayerId, BTreeMap<String, Option<Arc<UnitDef>>>>);

impl Stats {
    /// `owner`'s `kind`, researched; `None` for a kind with no attack, or not in the data.
    fn of(&mut self, world: &World, owner: PlayerId, kind: &str) -> Option<Arc<UnitDef>> {
        let kinds = self.0.entry(owner).or_default();
        if let Some(known) = kinds.get(kind) {
            return known.clone();
        }
        let data = world.get_resource::<GameData>();
        let made = data.as_deref().and_then(|d| d.unit(kind)).and_then(|def| {
            let attack = attack_of(world, owner, def)?;
            let sight = super::modifiers::sight(world, owner, kind).unwrap_or(def.sight);
            Some(Arc::new(UnitDef {
                attack: Some(attack),
                sight,
                ..def.clone()
            }))
        });
        kinds.insert(kind.to_string(), made.clone());
        made
    }
}

/// `def`'s attack for `owner`: its damage and range with what the owner has researched added
/// (Iron Casting, Fletching).
pub(super) fn attack_of(
    world: &World,
    owner: PlayerId,
    def: &UnitDef,
) -> Option<crate::data::Attack> {
    let mut attack = def.attack.clone()?;
    if let Some(m) = world.get_resource::<super::Modifiers>() {
        use crate::data::Stat;
        let tags = super::modifiers::unit_tags(def);
        let harder = m.factor(owner, &tags, Stat::Attack);
        let pierce = if attack.kind == AttackKind::Pierce {
            m.bonus(owner, &tags, Stat::PierceAttack)
        } else {
            0.0
        };
        attack.damage = (attack.damage + m.bonus(owner, &tags, Stat::Attack) + pierce) * harder;
        attack.building_damage = attack.building_damage.map(|b| b * harder);
        attack.range += m.bonus(owner, &tags, Stat::Range);
        attack.interval /= m.factor(owner, &tags, Stat::AttackSpeed);
        let at_buildings = m.factor(owner, &tags, Stat::BuildingAttack);
        if at_buildings != 1.0 {
            attack.building_damage =
                Some(attack.building_damage.unwrap_or(attack.damage) * at_buildings);
        }
    }
    Some(attack)
}

/// What one fighter does this step.
fn think(world: &mut World, unit: Entity, stats: &mut Stats) {
    let Some(mut c) = world.query::<&Combat>().get(unit).cloned() else {
        return;
    };
    // Its attack as researched, its sight as far as it sees.
    let Some((owner, def)) = world
        .query::<&SimUnit>()
        .get(unit)
        .map(|u| (u.owner, stats.of(world, u.owner, &u.kind)))
    else {
        return;
    };
    let Some(def) = def else { return };
    let Some(attack) = def.attack.as_ref() else {
        return;
    };
    // What it strikes with: a friendly aura's share on top (the royal knight's), where it stands
    // now; weaker cut off from supply (section 2). Only a strike needs it.
    let strikes_with = |world: &World| {
        let supply = super::supply::attack_factor(world, unit);
        let mut hit = attack.clone();
        hit.damage *= (1.0 + aura(world, unit, |a| a.attack)) * supply;
        hit.building_damage = hit.building_damage.map(|b| b * supply);
        hit
    };
    let at = position(world, unit);
    let standing = world
        .query::<&NavAgent>()
        .get(unit)
        .is_none_or(|a| a.target.is_none());
    c.cooldown = c.cooldown.saturating_sub(1);

    // Across the shore (section 7: archers and towers shoot ships; ships shoot units and buildings
    // on the shore as far as they reach) only a shot carries: a blow, or the fire ship's flame,
    // stays on its own side. A target that died or changed hands is dropped; so is one across the
    // shore it cannot strike, and one it took up there itself that got out of its sight — rather
    // than stand at the water's edge after a ship gone out to sea.
    let afloat = afloat(world, unit);
    let shoots = attack.kind == AttackKind::Pierce;
    let across = |t: SimId| {
        target_of(world, t, owner).is_some_and(|(e, _, building)| {
            if building.is_some() {
                afloat
            } else {
                self::afloat(world, e) != afloat
            }
        })
    };
    let gone_off = |t: SimId| {
        target_of(world, t, owner).is_some_and(|(_, there, building)| {
            building.map_or(at.distance(there), |b| b.distance_to(there, at)) > def.sight
        })
    };
    if c.target.is_some_and(|t| {
        target_of(world, t, owner).is_none()
            || (across(t) && (!shoots || (!c.ordered && gone_off(t))))
    }) {
        c.target = None;
        c.ordered = false;
    }
    if c.target.is_none() && standing {
        c.post = at;
    }
    // Looking for one: whoever hit it, then whatever its stance lets it see — unless it is on its
    // way into shelter, which it makes for whatever comes.
    let reach = attack.range;
    let sheltering = world
        .query::<&super::garrison::Entering>()
        .get(unit)
        .is_some()
        || world
            .query::<&super::transport::Boarding>()
            .get(unit)
            .is_some();
    let hit_by = c
        .hit_by
        .take()
        .filter(|&h| target_of(world, h, owner).is_some() && (shoots || !across(h)));
    if c.target.is_none()
        && !sheltering
        && matches!(c.stance, Stance::Aggressive | Stance::Defensive)
    {
        c.target = hit_by;
    }
    // An engine with a least range looks beyond it.
    let least = attack.min_range.unwrap_or(0.0);
    let striking = reach + def.radius + WEAPON_REACH + DEFAULT_BODY;
    let look = Look {
        unit,
        owner,
        at,
        least,
        afloat,
        shoots,
        striking,
        building_reach: reach + BUILDING_REACH,
    };
    if c.target.is_none() && !sheltering {
        c.target = match c.stance {
            Stance::Aggressive => look.find(world, def.sight, true),
            Stance::Defensive if standing => look.find(world, def.sight, false),
            Stance::StandGround => look.find(world, striking, false),
            _ => None,
        };
    }
    // A defensive unit goes no further than its leash.
    if c.stance == Stance::Defensive
        && !c.ordered
        && c.target.is_some()
        && at.distance(c.post) > DEFENSIVE_CHASE
    {
        c.target = None;
        walk(world, unit, c.post);
    }

    // One that shoots on the move, sent somewhere with nothing to fight, looses at what comes in
    // range and keeps going.
    if attack.on_the_move
        && !standing
        && c.target.is_none()
        && c.stance != Stance::Passive
        && !sheltering
        && c.cooldown == 0
    {
        if let Some(foe) = look.find(world, striking, false) {
            if let Some((foe_entity, foe_at, _)) = target_of(world, foe, owner) {
                if at.distance(foe_at)
                    <= reach + def.radius + body(world, foe_entity) + WEAPON_REACH
                {
                    let hit = strikes_with(world);
                    strike(world, unit, &def, &hit, owner, foe, foe_entity, at, foe_at);
                    c.cooldown = ((attack.interval * HZ as f32).round() as u32).max(1);
                }
            }
        }
    }

    if let Some(target) = c.target {
        let Some((target_entity, target_at, building)) = target_of(world, target, owner) else {
            return;
        };
        let in_reach = match &building {
            Some(b) => b.distance_to(target_at, at) <= reach + BUILDING_REACH,
            None => {
                at.distance(target_at)
                    <= reach + def.radius + body(world, target_entity) + WEAPON_REACH
            }
        };
        // Nearer than its least range: an ordered target it backs away from, another it lets go.
        let gap = match &building {
            Some(b) => b.distance_to(target_at, at),
            None => at.distance(target_at) - def.radius - body(world, target_entity),
        };
        if gap < least {
            if c.ordered {
                let away =
                    Vec3::new(at.x - target_at.x, 0.0, at.z - target_at.z).normalize_or(Vec3::X);
                walk(world, unit, at + away * (least - gap + 1.0));
            } else {
                c.target = None;
            }
        } else if in_reach {
            stop(world, unit);
            if !super::siege::ready(world, unit, attack) {
                super::siege::set_up(world, unit, attack);
            } else if c.cooldown == 0 {
                let hit = strikes_with(world);
                strike(
                    world,
                    unit,
                    &def,
                    &hit,
                    owner,
                    target,
                    target_entity,
                    at,
                    target_at,
                );
                c.cooldown = ((attack.interval * HZ as f32).round() as u32).max(1);
            }
        } else if c.stance != Stance::StandGround || c.ordered {
            let goal = building
                .as_ref()
                .map_or(target_at, |b| b.stand_spot(target_at, at));
            let walking_to = world.query::<&NavAgent>().get(unit).and_then(|a| a.target);
            if walking_to.is_none_or(|w| w.distance(goal) > RETARGET) {
                walk(world, unit, goal);
            }
        }
    } else if let (Some(goal), true) = (c.goal, standing) {
        if at.distance(goal) > GOAL_SLACK {
            walk(world, unit, goal);
        }
    } else if c.stance == Stance::Defensive && standing && at.distance(c.post) > 1.0 {
        walk(world, unit, c.post);
    }
    if let Some(mut slot) = world.query_mut::<&mut Combat>().get_mut(unit) {
        *slot = c;
    }
}

/// What a fighter looks for an enemy with.
struct Look {
    unit: Entity,
    owner: PlayerId,
    at: Vec3,
    /// Its least range (a siege engine's).
    least: f32,
    /// It is a ship.
    afloat: bool,
    /// Its shots carry across the shore.
    shoots: bool,
    /// How far from it a unit's centre can be and be struck.
    striking: f32,
    /// How far from it a building's footprint can be and be struck.
    building_reach: f32,
}

impl Look {
    /// The enemy it takes up within `radius`: the nearest unit on its own side of the shore that it
    /// can get to ([`super::reach`]): not across a river with no way over, on another island or, for
    /// a ship, on another body of water; else, for one that shoots, the nearest anywhere that it strikes from where
    /// it stands; else, with `buildings`, the nearest building — within `radius` from land (one it
    /// can walk to, or strike from here), within reach from a ship that shoots.
    fn find(&self, world: &World, radius: f32, buildings: bool) -> Option<SimId> {
        let Self {
            unit,
            owner,
            at,
            least,
            afloat,
            shoots,
            striking,
            building_reach,
        } = *self;
        let index = world.get_resource::<SimIndex>()?;
        let reached = |id: SimId| {
            index
                .entity(id)
                .is_none_or(|e| super::reach::can_get_to(world, unit, position(world, e)))
        };
        let ground = |id: SimId| {
            index
                .entity(id)
                .is_some_and(|e| self::afloat(world, e) == afloat)
        };
        nearest_enemy_where(world, owner, at, least, radius, |id| {
            ground(id) && reached(id)
        })
        .or_else(|| {
            shoots
                .then(|| {
                    nearest_enemy_beyond(world, owner, at, least, striking.min(radius), false, None)
                })
                .flatten()
        })
        .or_else(|| {
            if !buildings {
                return None;
            }
            if afloat {
                return shoots
                    .then(|| {
                        nearest_enemy_building(
                            world,
                            owner,
                            at,
                            least,
                            building_reach.min(radius),
                            |_| true,
                        )
                    })
                    .flatten();
            }
            nearest_enemy_building(world, owner, at, least, radius, reached).or_else(|| {
                shoots
                    .then(|| {
                        nearest_enemy_building(
                            world,
                            owner,
                            at,
                            least,
                            building_reach.min(radius),
                            |_| true,
                        )
                    })
                    .flatten()
            })
        })
    }
}

/// A blow, or an arrow loosed: `attack`, by a unit of kind `def`.
#[allow(clippy::too_many_arguments)]
fn strike(
    world: &mut World,
    unit: Entity,
    def: &UnitDef,
    attack: &crate::data::Attack,
    owner: PlayerId,
    target: SimId,
    target_entity: Entity,
    at: Vec3,
    target_at: Vec3,
) {
    // Harder from the hill (section 9).
    let amount = damage(world, attack, &def.tags, target_entity)
        * super::ground::high_ground(
            world,
            Vec2::new(at.x, at.z),
            Vec2::new(target_at.x, target_at.z),
        );
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    let Some(me) = world.query::<&SimUnit>().get(unit).map(|u| u.id) else {
        return;
    };
    match attack.kind {
        AttackKind::Melee => {
            hurt(world, target_entity, amount, me);
            tracing::trace!(step, unit = me.0, target = target.0, amount, "blow");
            // A building that pours hot oil on those striking it (the walls' owner's).
            if let Some(back) = recoil(world, target_entity) {
                hurt(world, unit, back, target);
                tracing::trace!(step, unit = me.0, target = target.0, back, "struck back");
            }
            if attack.cone.is_some() {
                super::siege::cone(
                    world,
                    owner,
                    me,
                    at,
                    target_at,
                    target_entity,
                    attack,
                    &def.tags,
                );
            }
        }
        AttackKind::Pierce => {
            let splash = attack.area.map(|radius| super::siege::Splash {
                radius,
                attack: attack.clone(),
                by: def.tags.clone(),
            });
            let aim = aim_of(world, owner, &super::modifiers::unit_tags(def));
            loose(
                world,
                owner,
                me,
                at,
                target,
                target_at,
                amount,
                attack.projectile_speed.unwrap_or(1.0),
                splash,
                aim,
            );
        }
    }
}

/// An arrow loosed by `from` (`owner`'s) standing at `at`, at `target` standing at `target_at`,
/// doing `amount` when it lands, flying `speed` metres a second, striking round it as `splash` says,
/// aimed as `aim` says.
#[allow(clippy::too_many_arguments)]
pub(super) fn loose(
    world: &mut World,
    owner: PlayerId,
    from: SimId,
    at: Vec3,
    target: SimId,
    target_at: Vec3,
    amount: f32,
    speed: f32,
    splash: Option<super::siege::Splash>,
    aim: Aim,
) {
    let start = Vec3::new(at.x, SHOT_HEIGHT, at.z);
    let ground = |p: Vec3| Vec3::new(p.x, 0.0, p.z);
    let aim = match aim {
        Aim::Locked => None,
        Aim::WhereItStands => Some(ground(target_at)),
        Aim::Ahead => {
            // Where it will be after the flight to where it will be: twice round is near enough.
            let moving = world
                .get_resource::<SimIndex>()
                .and_then(|i| i.entity(target))
                .and_then(|e| world.query::<&Velocity>().get(e).map(|v| v.linear));
            let moving = moving.map_or(Vec3::ZERO, |v| Vec3::new(v.x, 0.0, v.z));
            let mut ahead = ground(target_at);
            for _ in 0..2 {
                ahead = ground(target_at) + moving * (ground(at).distance(ahead) / speed.max(0.1));
            }
            Some(ahead)
        }
    };
    let pid = world.get_resource::<SimIndex>().expect("sim::setup").peek();
    let arrow = world.spawn_bundle((
        Transform::new(start).with_rotation(facing(
            start,
            Vec3::new(target_at.x, SHOT_HEIGHT, target_at.z),
        )),
        GlobalTransform::default(),
        PrevPosition(start),
        SimProjectile {
            id: pid,
            owner,
            target,
            damage: amount,
            from,
            step_length: speed / HZ as f32,
            splash,
            aim,
        },
    ));
    world
        .get_resource_mut::<SimIndex>()
        .expect("checked")
        .insert(arrow);
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    tracing::trace!(
        step,
        from = from.0,
        target = target.0,
        amount,
        "arrow loosed"
    );
}

/// `max(1, attack + bonuses − armour)` of `attack`, by an attacker tagged `by`, on `target`.
/// What one blow or shot of `attacker`'s does to `target` as they stand, before the hill: what a
/// player reads off the two units. `None` when either is gone or the attacker has no attack.
pub fn blow(world: &World, attacker: SimId, target: SimId) -> Option<f32> {
    let index = world.get_resource::<SimIndex>()?;
    let (a, t) = (index.entity(attacker)?, index.entity(target)?);
    let kind = world.query::<&SimUnit>().get(a)?.kind.clone();
    let def = world.get_resource::<GameData>()?.unit(&kind)?.clone();
    Some(damage(world, def.attack.as_ref()?, &def.tags, t))
}

pub(super) fn damage(
    world: &World,
    attack: &crate::data::Attack,
    by: &[String],
    target: Entity,
) -> f32 {
    if let Some(b) = world.query::<&SimBuilding>().get(target) {
        let amount = building_damage(world, attack, &b.kind);
        // Siege against a building that stands up to it, or its owner has strengthened (the
        // castle's masonry).
        if !by.iter().any(|t| t == "siege") {
            // Anything else, by its owner's age (the match rules' razing).
            let razing = world
                .get_resource::<GameData>()
                .and_then(|d| d.rules.razing.clone());
            let share = razing
                .filter(|r| !by.iter().any(|t| r.exempt.contains(t)))
                .and_then(|r| r.by_age.get(&super::age::of(world, b.owner)).copied())
                .unwrap_or(1.0);
            return (amount * share).max(1.0);
        }
        let def = world
            .get_resource::<GameData>()
            .and_then(|d| d.buildings.get(&b.kind).cloned());
        // Its own (the star fort's earthworks), then its owner's.
        let own = def.as_ref().and_then(|d| d.siege_taken).unwrap_or(1.0);
        let less = def
            .zip(world.get_resource::<super::Modifiers>())
            .map_or(1.0, |(d, m)| {
                m.factor(
                    b.owner,
                    &super::modifiers::building_tags(&d),
                    crate::data::Stat::SiegeDamageTaken,
                )
            });
        return (amount * own * less).max(1.0);
    }
    let target_unit = world
        .query::<&SimUnit>()
        .get(target)
        .map(|u| (u.owner, u.kind.clone()));
    let target_def = target_unit.as_ref().and_then(|(_, kind)| {
        world
            .get_resource::<GameData>()
            .and_then(|d| d.unit(kind).cloned())
    });
    // What it takes of a bonus from such an attacker.
    let taken: f32 = target_def.as_ref().map_or(1.0, |d| {
        d.bonus_taken
            .iter()
            .filter(|t| by.contains(&t.from))
            .map(|t| t.share)
            .product()
    });
    let (tags, armour) = target_def.map_or((Vec::new(), 0.0), |d| {
        let (armour, stat) = match attack.kind {
            AttackKind::Melee => (d.armor.melee, crate::data::Stat::MeleeArmor),
            AttackKind::Pierce => (d.armor.pierce, crate::data::Stat::PierceArmor),
        };
        // Its owner's armour technologies (Scale Armour, Horse Armour, Leather Vest).
        let researched = target_unit
            .as_ref()
            .and_then(|(owner, _)| {
                world
                    .get_resource::<super::Modifiers>()
                    .map(|m| m.bonus(*owner, &super::modifiers::unit_tags(&d), stat))
            })
            .unwrap_or(0.0);
        (d.tags, armour + researched)
    });
    let armour = (armour + aura(world, target, |a| a.armor)) * through(attack);
    let bonus: f32 = attack
        .bonuses
        .iter()
        .filter(|b| tags.contains(&b.against))
        .map(|b| b.amount)
        .sum::<f32>()
        * taken;
    (attack.damage + bonus - armour).max(1.0)
}

/// What of the target's armour `attack` meets: all of it, or what is left past the share it goes
/// through.
fn through(attack: &crate::data::Attack) -> f32 {
    1.0 - attack.armour_ignored.unwrap_or(0.0)
}

/// `attack` on a building of `kind`: its building damage (or its damage), its bonuses against the
/// building's tags and `building`, less the building's armour.
fn building_damage(world: &World, attack: &crate::data::Attack, kind: &str) -> f32 {
    let def = world
        .get_resource::<GameData>()
        .and_then(|d| d.buildings.get(kind).cloned());
    let (armour, tags) = def.map_or((0.0, Vec::new()), |d| {
        let armour = match attack.kind {
            AttackKind::Melee => d.armor.melee,
            AttackKind::Pierce => d.armor.pierce,
        };
        (armour, d.tags)
    });
    let bonus: f32 = attack
        .bonuses
        .iter()
        .filter(|b| b.against == "building" || tags.contains(&b.against))
        .map(|b| b.amount)
        .sum();
    (attack.building_damage.unwrap_or(attack.damage) + bonus - armour * through(attack)).max(1.0)
}

/// What a melee blow on `target` does back to the one who struck it, if its owner pours hot oil
/// from it.
fn recoil(world: &World, target: Entity) -> Option<f32> {
    let b = world.query::<&SimBuilding>().get(target)?.clone();
    let def = world
        .get_resource::<GameData>()?
        .buildings
        .get(&b.kind)?
        .clone();
    let back = world.get_resource::<super::Modifiers>()?.bonus(
        b.owner,
        &super::modifiers::building_tags(&def),
        crate::data::Stat::MeleeRecoil,
    );
    (back > 0.0).then_some(back)
}

/// What friendly auras around `target` (a unit) give it of what `gives` picks (armour, an attack
/// share): the largest of its own side's within their radius, itself included (a standard bearer's
/// banner covers it too), not added up.
fn aura(world: &World, target: Entity, gives: impl Fn(&crate::data::Aura) -> f32) -> f32 {
    let Some((owner, at)) = world
        .query::<(&SimUnit, &Transform)>()
        .get(target)
        .map(|(u, t)| (u.owner, t.position))
    else {
        return 0.0;
    };
    let (Some(grid), Some(index), Some(data)) = (
        world.get_resource::<UnitGrid>(),
        world.get_resource::<SimIndex>(),
        world.get_resource::<GameData>(),
    ) else {
        return 0.0;
    };
    let units = world.query::<&SimUnit>();
    let best = grid
        .0
        .within(at, crate::data::MAX_AURA_RADIUS)
        .into_iter()
        .filter(|((_, side), _)| *side == owner)
        .filter_map(|((id, _), d)| {
            let aura = data.unit(&units.get(index.entity(id)?)?.kind)?.aura?;
            (d <= aura.radius).then_some(gives(&aura))
        })
        .fold(0.0, f32::max);
    best
}

pub(super) fn hurt(world: &mut World, target: Entity, amount: f32, by: SimId) {
    let mut killed = false;
    if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(target) {
        killed = h.hp > 0.0 && h.hp - amount <= 0.0;
        h.hp -= amount;
    }
    if world.query::<&SimUnit>().get(target).is_some() {
        let step = world
            .get_resource::<super::SimClock>()
            .map_or(0, |c| c.step);
        world.add_component(target, LastHurt(step));
        // A unit killed: a killer that heals on a kill (the keshik) heals, once for each.
        if killed {
            reward(world, by);
        }
    }
    // Whatever is struck remembers who struck it last: a store destroyed is plundered by them, and
    // a kill is theirs ([`super::stats`]).
    world.add_component(target, StruckBy(by));
    if let Some(mut c) = world.query_mut::<&mut Combat>().get_mut(target) {
        c.hit_by = Some(by);
    }
}

/// `killer` (a unit, if it still stands) heals what its kind heals on a kill, up to full health.
fn reward(world: &mut World, killer: SimId) {
    let Some(entity) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(killer))
    else {
        return;
    };
    let Some(kind) = world
        .query::<&SimUnit>()
        .get(entity)
        .map(|u| u.kind.clone())
    else {
        return;
    };
    let Some(heal) = world
        .get_resource::<GameData>()
        .and_then(|d| d.unit(&kind).and_then(|u| u.heal_on_kill))
    else {
        return;
    };
    if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(entity) {
        if h.hp > 0.0 {
            h.hp = (h.hp + heal).min(h.max);
        }
    }
}

/// Arrows fly to where they were aimed — or, locked on, toward their target's chest — and land when
/// they get there: on their target if its body is over that point, else on the ground.
fn fly(world: &mut World) {
    let arrows: Vec<(Entity, SimProjectile)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let arrows = world.query::<&SimProjectile>();
        index
            .iter()
            .filter_map(|(_, e)| arrows.get(e).map(|p| (e, p.clone())))
            .collect()
    };
    for (arrow, p) in arrows {
        let target = world
            .get_resource::<SimIndex>()
            .and_then(|i| i.entity(p.target));
        let aim = match p.aim {
            Some(ground) => Some(Vec3::new(ground.x, SHOT_HEIGHT, ground.z)),
            None => target.and_then(|t| {
                world
                    .query::<&Transform>()
                    .get(t)
                    .map(|tr| Vec3::new(tr.position.x, SHOT_HEIGHT, tr.position.z))
            }),
        };
        let Some(aim) = aim else {
            // Locked on a target that is gone.
            remove(world, p.id, arrow);
            continue;
        };
        let at = position(world, arrow);
        let to = aim - at;
        if to.length() <= p.step_length + ARROW_LANDS {
            let struck = target.filter(|&t| p.aim.is_none() || lands_on(world, t, aim));
            if let Some(t) = struck {
                hurt(world, t, p.damage, p.from);
            } else {
                let step = world
                    .get_resource::<super::SimClock>()
                    .map_or(0, |c| c.step);
                tracing::trace!(step, from = p.from.0, target = p.target.0, "shot missed");
            }
            if let Some(splash) = &p.splash {
                super::siege::splash(world, p.owner, p.from, aim, struck, splash);
            }
            remove(world, p.id, arrow);
        } else if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(arrow) {
            t.position = at + to.normalize() * p.step_length;
            t.rotation = facing(at, aim);
        }
    }
}

/// Whether a shot falling at `at` strikes `target`: a building always (it stands where it was aimed
/// at), a unit when its body is over that point.
fn lands_on(world: &World, target: Entity, at: Vec3) -> bool {
    if world.query::<&SimBuilding>().get(target).is_some() {
        return true;
    }
    let Some(t) = world.query::<&Transform>().get(target).map(|t| t.position) else {
        return false;
    };
    let body = world
        .query::<&SimUnit>()
        .get(target)
        .and_then(|u| {
            world
                .get_resource::<GameData>()?
                .unit(&u.kind)
                .map(|d| d.radius)
        })
        .unwrap_or(0.0);
    Vec3::new(t.x - at.x, 0.0, t.z - at.z).length() <= body + ARROW_LANDS
}

/// Removes everything at 0 hit points or below. Returns how many.
fn bury(world: &mut World) -> usize {
    let dead: Vec<(SimId, Entity)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return 0;
        };
        let health = world.query::<&Health>();
        index
            .iter()
            .filter(|(_, e)| health.get(*e).is_some_and(|h| h.hp <= 0.0))
            .collect()
    };
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    // Who struck each down, found before any of them is gone: two that strike each other dead on
    // one step each kill the other.
    let killers: Vec<Option<PlayerId>> = dead
        .iter()
        .map(|&(_, e)| {
            let by = world.query::<&StruckBy>().get(e).map(|s| s.0);
            by.and_then(|by| super::stats::owner_of(world, by))
        })
        .collect();
    for (&(id, entity), killer) in dead.iter().zip(killers) {
        let owner = world
            .query::<&SimUnit>()
            .get(entity)
            .map(|u| u.owner)
            .or_else(|| world.query::<&SimBuilding>().get(entity).map(|b| b.owner));
        let building = world.query::<&SimBuilding>().get(entity).is_some();
        if let Some(owner) = owner {
            super::stats::count(world, owner, |r| {
                if building {
                    r.fallen += 1
                } else {
                    r.lost += 1
                }
            });
            if let Some(killer) = killer.filter(|k| *k != owner) {
                super::stats::count(world, killer, |r| {
                    if building {
                        r.razed += 1
                    } else {
                        r.killed += 1
                    }
                });
            }
        }
        if let Some((b, at)) = world
            .query::<(&SimBuilding, &Transform)>()
            .get(entity)
            .map(|(b, t)| (b.clone(), t.position))
        {
            let cells = world.get_resource::<gizmo::rts::PlacementGrid>().map(|g| {
                let size = (
                    (b.footprint.x / CELL_SIZE).round() as u32,
                    (b.footprint.y / CELL_SIZE).round() as u32,
                );
                g.footprint_at(at, size)
            });
            if let Some(cells) = cells {
                super::building::free_ground(world, &b, cells);
            }
            super::bridge::close(world, entity);
            super::rails::lift(world, entity);
            super::farm::remove_field(world, id);
            plunder(world, entity, &b);
            tracing::debug!(step, id = id.0, building = %b.kind, owner = b.owner.0, "building destroyed");
            // Whoever sheltered inside comes out into the rubble.
            super::garrison::release(world, entity);
        } else if let Some(u) = world.query::<&SimUnit>().get(entity).cloned() {
            tracing::debug!(step, id = id.0, unit = %u.kind, owner = u.owner.0, "unit killed");
            super::rails::leave(world, u.owner, id);
            // Whoever was aboard goes down with it (section 7).
            let aboard = world
                .query::<&super::garrison::Garrison>()
                .get(entity)
                .map_or(0, |g| g.0.len());
            if aboard > 0 {
                tracing::debug!(step, id = id.0, aboard, "units went down with the ship");
            }
        }
        remove(world, id, entity);
    }
    dead.len()
}

/// A store destroyed: half of what it held goes to the player whose unit struck it last
/// (section 2: "half the resources in a destroyed local store go to whoever destroyed it").
fn plunder(world: &mut World, building: Entity, b: &SimBuilding) {
    let Some(held) = world
        .query::<&super::depot::Store>()
        .get(building)
        .map(|s| s.held)
    else {
        return;
    };
    let Some(by) = world.query::<&StruckBy>().get(building).map(|s| s.0) else {
        return;
    };
    let Some(taker) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(by))
        .and_then(|e| world.query::<&SimUnit>().get(e).map(|u| u.owner))
    else {
        return;
    };
    if taker == b.owner {
        return;
    }
    let half = super::economy::Stock {
        food: held.food / 2,
        wood: held.wood / 2,
        gold: held.gold / 2,
    };
    if let Some(mut stocks) = world.get_resource_mut::<super::economy::Stocks>() {
        let s = stocks.0.entry(taker).or_default();
        s.add(crate::data::Resource::Food, half.food);
        s.add(crate::data::Resource::Wood, half.wood);
        s.add(crate::data::Resource::Gold, half.gold);
    }
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    tracing::debug!(
        step,
        taker = taker.0,
        owner = b.owner.0,
        food = half.food / super::economy::MICRO,
        wood = half.wood / super::economy::MICRO,
        gold = half.gold / super::economy::MICRO,
        "store plundered"
    );
}

fn remove(world: &mut World, id: SimId, entity: Entity) {
    world
        .get_resource_mut::<SimIndex>()
        .expect("sim::setup")
        .remove(id);
    if let Some(e) = world.live(entity) {
        world.despawn(e);
    }
}

/// A unit's body radius, from its data.
fn body(world: &World, unit: Entity) -> f32 {
    let kind = world.query::<&SimUnit>().get(unit).map(|u| u.kind.clone());
    kind.and_then(|k| {
        world
            .get_resource::<GameData>()
            .and_then(|d| d.unit(&k).map(|u| u.radius))
    })
    .unwrap_or(DEFAULT_BODY)
}

/// `target` if it is alive and `owner`'s enemy: its entity, where it stands, and its building if it
/// is one.
pub(super) fn target_of(
    world: &World,
    target: SimId,
    owner: PlayerId,
) -> Option<(Entity, Vec3, Option<SimBuilding>)> {
    let e = world.get_resource::<SimIndex>()?.entity(target)?;
    let at = world.query::<&Transform>().get(e)?.position;
    if let Some(u) = world.query::<&SimUnit>().get(e) {
        return (u.owner != owner).then_some((e, at, None));
    }
    let b = world.query::<&SimBuilding>().get(e)?.clone();
    (b.owner != owner && !indestructible(world, &b)).then_some((e, at, Some(b)))
}

/// Whether `b` cannot be attacked (a road: section 2).
fn indestructible(world: &World, b: &SimBuilding) -> bool {
    world
        .get_resource::<GameData>()
        .is_some_and(|d| d.buildings.get(&b.kind).is_some_and(|d| d.indestructible))
}

/// Where every unit stands this step, by id and owner (a resource): what the search for the
/// nearest enemy asks instead of walking every unit (roadmap, phase 2: target search on a spatial
/// query). Rebuilt at the start of each combat step; nobody moves until the step's end.
pub(super) struct UnitGrid(pub(super) gizmo::rts::PointGrid<(SimId, PlayerId)>);

/// Cell width of the [`UnitGrid`], metres: about a unit's sight.
const UNIT_GRID_CELL: f32 = 10.0;

pub(super) fn index_units(world: &mut World) {
    let mut grid = world
        .remove_resource::<UnitGrid>()
        .unwrap_or_else(|| UnitGrid(gizmo::rts::PointGrid::new(UNIT_GRID_CELL)));
    if let Some(index) = world.get_resource::<SimIndex>() {
        let units = world.query::<(&SimUnit, &Transform)>();
        grid.0.rebuild(
            index
                .iter()
                .filter_map(|(id, e)| units.get(e).map(|(u, t)| ((id, u.owner), t.position))),
        );
    }
    world.insert_resource(grid);
}

/// The nearest enemy unit within `radius` (and, with `buildings`, the nearest enemy building when
/// no unit is), ties by id.
pub(super) fn nearest_enemy(
    world: &World,
    owner: PlayerId,
    at: Vec3,
    radius: f32,
    buildings: bool,
) -> Option<SimId> {
    nearest_enemy_beyond(world, owner, at, 0.0, radius, buildings, None)
}

/// Whether `unit` is a ship, on the water.
pub(super) fn afloat(world: &World, unit: Entity) -> bool {
    world
        .query::<&NavAgent>()
        .get(unit)
        .is_some_and(|a| a.travel != gizmo::ai::Travel::Land)
}

/// [`nearest_enemy`] at least `least` metres away (a siege engine's least range), and of the units
/// only ships when `afloat` is `Some(true)`, only those on land when `Some(false)`.
pub(super) fn nearest_enemy_beyond(
    world: &World,
    owner: PlayerId,
    at: Vec3,
    least: f32,
    radius: f32,
    buildings: bool,
    on: Option<bool>,
) -> Option<SimId> {
    let index = world.get_resource::<SimIndex>()?;
    let ground =
        |id: SimId| on.is_none_or(|on| index.entity(id).is_some_and(|e| afloat(world, e) == on));
    let best = nearest_enemy_where(world, owner, at, least, radius, ground);
    if best.is_some() || !buildings {
        return best;
    }
    nearest_enemy_building(world, owner, at, least, radius, |_| true)
}

/// The nearest of another player's units between `least` and `radius` metres from `at` that
/// `wanted` keeps, ties by id (the grid's key order: id first). One a forest hides from `owner`
/// (`super::cover`) is not taken up.
fn nearest_enemy_where(
    world: &World,
    owner: PlayerId,
    at: Vec3,
    least: f32,
    radius: f32,
    wanted: impl Fn(SimId) -> bool,
) -> Option<SimId> {
    let grid = &world.get_resource::<UnitGrid>()?.0;
    let cover = world.get_resource::<super::cover::Cover>();
    let wanted = |id: SimId| wanted(id) && !cover.as_ref().is_some_and(|c| c.hides(owner, id));
    if least > 0.0 {
        grid.within(at, radius)
            .into_iter()
            .filter(|((id, o), d)| *o != owner && *d >= least && wanted(*id))
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0 .0.cmp(&b.0 .0)))
            .map(|((id, _), _)| id)
    } else {
        grid.nearest(at, radius, |(id, o)| o != owner && wanted(id))
            .map(|((id, _), _)| id)
    }
}

/// The buildings, in id order, during a combat step (a resource only then): what the search for
/// the nearest enemy building walks instead of every object — the trees and the rocks too.
struct Buildings(Vec<(SimId, Entity)>);

fn index_buildings(world: &mut World) {
    let list = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let sites = world.query::<&SimBuilding>();
        index
            .iter()
            .filter(|(_, e)| sites.get(*e).is_some())
            .collect()
    };
    world.insert_resource(Buildings(list));
}

/// The nearest building of another player's that can be struck, its footprint between `least` and
/// `radius` metres from `at`, that `wanted` keeps, ties by id.
fn nearest_enemy_building(
    world: &World,
    owner: PlayerId,
    at: Vec3,
    least: f32,
    radius: f32,
    wanted: impl Fn(SimId) -> bool,
) -> Option<SimId> {
    let index = world.get_resource::<SimIndex>()?;
    let sites = world.query::<(&SimBuilding, &Transform)>();
    let listed = world.get_resource::<Buildings>();
    let all: Box<dyn Iterator<Item = (SimId, Entity)>> = match &listed {
        Some(list) => Box::new(list.0.iter().copied()),
        None => Box::new(index.iter()),
    };
    all.filter_map(|(id, e)| {
        sites
            .get(e)
            .filter(|(b, _)| b.owner != owner && !indestructible(world, b))
            .map(|(b, t)| (id, b.distance_to(t.position, at)))
    })
    .filter(|(id, d)| *d <= radius && *d >= least && wanted(*id))
    .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
    .map(|(id, _)| id)
}

fn position(world: &World, e: Entity) -> Vec3 {
    world
        .query::<&Transform>()
        .get(e)
        .map_or(Vec3::ZERO, |t| t.position)
}

fn walk(world: &mut World, unit: Entity, to: Vec3) {
    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(unit) {
        agent.set_target(Vec3::new(to.x, 0.0, to.z));
    }
}

fn stop(world: &mut World, unit: Entity) {
    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(unit) {
        if agent.target.is_some() {
            agent.clear_target();
        }
    }
}

/// A rotation that points an arrow's +Z from `from` to `to`.
fn facing(from: Vec3, to: Vec3) -> Quat {
    let d = (to - from).normalize_or(Vec3::Z);
    Quat::from_rotation_arc(Vec3::Z, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Armor, Attack, Bonus, Cost};

    fn unit(tags: &[&str], armor: Armor, attack: Option<Attack>) -> UnitDef {
        UnitDef {
            id: "x".into(),
            name: "X".into(),
            description: None,
            age: crate::data::Age::Tribal,
            cost: Cost::default(),
            hp: 50.0,
            attack,
            speed: 2.0,
            radius: 0.4,
            armor,
            sight: 10.0,
            tags: tags.iter().map(|t| t.to_string()).collect(),
            pop: 1,
            carry: None,
            train_time: None,
            aura: None,
            heal: None,
            haul: None,
            road_affinity: None,
            load_time: None,
            unload_time: None,
            bonus_taken: Vec::new(),
            limit: None,
            heal_on_kill: None,
            water: None,
            rails: false,
            trades_at: None,
            trade_gold: None,
            hold: None,
            fuel: None,
            requires: None,
        }
    }

    #[test]
    fn damage_is_attack_plus_bonus_less_armour_and_at_least_one() {
        let spear = Attack {
            damage: 4.0,
            kind: AttackKind::Melee,
            range: 0.0,
            bonuses: vec![Bonus {
                against: "cavalry".into(),
                amount: 12.0,
            }],
            interval: 2.0,
            projectile_speed: None,
            shots: 1,
            building_damage: None,
            area: None,
            min_range: None,
            setup: None,
            armour_ignored: None,
            on_the_move: false,
            cone: None,
        };
        let militia = unit(&["infantry"], Armor::default(), Some(spear));
        let mut world = World::new();
        let mut data = GameData::load(&crate::data::default_dir()).unwrap();
        data.units.insert(
            "horse".into(),
            UnitDef {
                id: "horse".into(),
                ..unit(
                    &["cavalry"],
                    Armor {
                        melee: 1.0,
                        pierce: 2.0,
                    },
                    None,
                )
            },
        );
        data.units.insert(
            "wall".into(),
            UnitDef {
                id: "wall".into(),
                ..unit(
                    &[],
                    Armor {
                        melee: 30.0,
                        pierce: 0.0,
                    },
                    None,
                )
            },
        );
        world.insert_resource(data);
        let horse = world.spawn_bundle((SimUnit {
            id: SimId(1),
            owner: PlayerId(1),
            kind: "horse".into(),
        },));
        let wall = world.spawn_bundle((SimUnit {
            id: SimId(2),
            owner: PlayerId(1),
            kind: "wall".into(),
        },));
        let attack = militia.attack.clone().unwrap();
        assert_eq!(damage(&world, &attack, &[], horse), 4.0 + 12.0 - 1.0);
        assert_eq!(damage(&world, &attack, &[], wall), 1.0);
    }
}
