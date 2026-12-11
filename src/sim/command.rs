//! The simulation's only way in. Every action of a player or of the AI is a [`Command`] in the
//! [`CommandQueue`]; the step changes the world only by applying them.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::age;
use super::combat::{self, Combat, Stance};
use super::construction;
use super::factory;
use super::farm;
use super::garrison;
use super::gather;
use super::haul;
use super::ids::{SimId, SimIndex};
use super::march;
use super::market;
use super::notice::{self, NoticeKind};
use super::packing;
use super::production::{self, Rally};
use super::rails;
use super::resource::SimResource;
use super::trade;
use super::unit::SimUnit;
use super::worker::{self, Worker};
use super::PlayerId;
use crate::data::Resource;

/// What a command does.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum CommandKind {
    /// Walk the units to a point on the ground, world `(x, z)`.
    Move { units: Vec<SimId>, to: Vec2 },
    /// Stop the units where they are.
    Stop { units: Vec<SimId> },
    /// Work a resource node: workers gather it, other units walk to it.
    Gather { units: Vec<SimId>, node: SimId },
    /// Lay a foundation of `building` (id in `data/buildings.ron`) as near world `(x, z)` `at` as
    /// the grid allows, paying for it, and set the workers among `units` to build it.
    Build {
        units: Vec<SimId>,
        building: String,
        at: Vec2,
    },
    /// Lay a foundation of `building` (a piece laid as a line) on each of world `(x, z)` `at`, in
    /// order, paying for each — stopping where the stock runs out — and set the workers among
    /// `units` to build them, the first first.
    BuildLine {
        units: Vec<SimId>,
        building: String,
        at: Vec<Vec2>,
    },
    /// Lay a foundation of `building` (a bridge) `size` `(x, z)` metres, as long as its crossing,
    /// as near world `(x, z)` `at` as the grid allows, paying for it, and set the workers among
    /// `units` to build it.
    BuildSpan {
        units: Vec<SimId>,
        building: String,
        at: Vec2,
        size: Vec2,
    },
    /// Set the workers among `units` to build `site`, one of the player's foundations.
    Construct { units: Vec<SimId>, site: SimId },
    /// Queue a `unit` (id in `data/units.ron`) at `building`, paying for it.
    Train { building: SimId, unit: String },
    /// Where the `buildings`' new units go.
    SetRally { buildings: Vec<SimId>, rally: Rally },
    /// Repeat mode on or off at `building`.
    Repeat { building: SimId, on: bool },
    /// The units that can fight go for `target` (another player's unit or building), whatever their
    /// stance; the others walk to it.
    Attack { units: Vec<SimId>, target: SimId },
    /// How the units fight on their own.
    SetStance { units: Vec<SimId>, stance: Stance },
    /// Queue `count` farm reseeds at `mill`, paying a farm's price for each.
    Reseed { mill: SimId, count: u32 },
    /// Queue `tech` (id in `data/techs.ron`) at `building`, paying for it.
    Research { building: SimId, tech: String },
    /// Start advancing into the next age at `building` (a town center), paying for it.
    Advance { building: SimId },
    /// Upgrade `building` into what its data upgrades it to (a watch tower into an arrow tower).
    Upgrade { building: SimId },
    /// Buy (or sell) a lot of `resource` at `market` for gold.
    Barter {
        market: SimId,
        resource: Resource,
        buy: bool,
    },
    /// `building` (a factory) makes `resource` from now on.
    SetOutput { building: SimId, resource: Resource },
    /// The traders among `units` trade between their nearest building of the kind they trade at
    /// (a caravan's market, a trade ship's harbour) and `market`; the others go to it.
    Trade { units: Vec<SimId>, market: SimId },
    /// The carriers among `units` haul from the store `from` to `to` (or the nearest drop-off
    /// writing to the main stock), back and forth; the others walk to `from`.
    Haul {
        units: Vec<SimId>,
        from: SimId,
        to: Option<SimId>,
    },
    /// The units `building` (one of the player's, with shelter) takes walk into it; the others are
    /// left as they were.
    Garrison { units: Vec<SimId>, building: SimId },
    /// The units `transport` (one of the player's ships, with a hold) takes go aboard it; the
    /// others are left as they were.
    Board { units: Vec<SimId>, transport: SimId },
    /// The loaded ships among `units` put their units ashore at the landing nearest world `(x, z)`
    /// `at`; the rest move there.
    Unload { units: Vec<SimId>, at: Vec2 },
    /// Everyone sheltering in `building` comes out at its door.
    Ungarrison { building: SimId },
    /// Pack `building` up (a building the player's nation packs, the Mongols').
    Pack { building: SimId },
    /// Send `unit`, a packed building, to be set up at world `(x, z)` `at`.
    SetUp { unit: SimId, at: Vec2 },
    /// The player gives up the match (section 8, "Teslim").
    Surrender,
}

/// Who, at which step, what.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Command {
    pub player: PlayerId,
    /// The step it is applied at.
    pub step: u64,
    pub kind: CommandKind,
}

/// Commands waiting for their step (a resource).
///
/// Commands due at the same step come out ordered by player, then by arrival, so one list of
/// commands always gives one result. A command stamped for a step already run (a late network
/// packet) is applied at the next step.
#[derive(Default)]
pub struct CommandQueue {
    pending: Vec<Pending>,
    arrivals: u64,
    /// Every command applied, with the step it was applied at.
    pub log: Vec<Command>,
    /// A replay is being watched: only its commands are taken ([`super::replay`]).
    pub(super) replaying: bool,
}

struct Pending {
    arrival: u64,
    command: Command,
}

impl CommandQueue {
    /// Queues `command` for its step — not while a replay is watched: the match is the recording's.
    pub fn push(&mut self, command: Command) {
        if self.replaying {
            tracing::debug!(step = command.step, player = command.player.0, ?command.kind, "an order while a replay plays is not taken");
            return;
        }
        self.push_replayed(command);
    }

    /// Queues `command`, a replay's or not.
    pub(super) fn push_replayed(&mut self, command: Command) {
        self.pending.push(Pending {
            arrival: self.arrivals,
            command,
        });
        self.arrivals += 1;
    }

    /// Takes out, in order, the commands due at `step` (or overdue), stamped with `step`.
    pub fn take_due(&mut self, step: u64) -> Vec<Command> {
        let (mut due, rest): (Vec<Pending>, Vec<Pending>) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition(|p| p.command.step <= step);
        self.pending = rest;
        due.sort_by_key(|p| (p.command.player, p.arrival));
        let due: Vec<Command> = due
            .into_iter()
            .map(|p| Command { step, ..p.command })
            .collect();
        self.log.extend(due.iter().cloned());
        due
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }
}

/// Applies one command. A player orders only their own units: an order for someone else's is
/// dropped with a warning (a client that sends one is buggy or cheating); an order for a unit that
/// has died meanwhile is normal under latency and only noted at `debug`.
pub(super) fn apply(world: &mut World, command: &Command) {
    // Orders to buildings: the simulation checks the player owns them.
    match &command.kind {
        CommandKind::Surrender => {
            super::victory::surrender(world, command.player);
            return;
        }
        CommandKind::Train { building, unit } => {
            match production::train(world, command.player, *building, unit) {
                Ok(()) => {
                    tracing::debug!(step = command.step, player = command.player.0, building = building.0, unit = %unit, "unit queued")
                }
                // The player's screen showed it possible; under latency it may no longer be.
                Err(refused) => {
                    tracing::debug!(step = command.step, player = command.player.0, building = building.0, unit = %unit, ?refused, "unit not queued");
                    let kind = match refused {
                        production::Refused::CannotAfford(short) => {
                            Some(NoticeKind::CannotAfford(short))
                        }
                        production::Refused::Full => Some(NoticeKind::QueueFull),
                        production::Refused::NotBuilt => Some(NoticeKind::NotBuilt),
                        production::Refused::AtLimit(limit) => Some(NoticeKind::AtLimit { limit }),
                        production::Refused::NotABuilding
                        | production::Refused::DoesNotTrain
                        | production::Refused::TooEarly
                        | production::Refused::NeedsTech
                        | production::Refused::Research(_)
                        | production::Refused::Advance(_) => None,
                    };
                    if let Some(kind) = kind {
                        notice::tell(world, command.player, kind);
                    }
                }
            }
            return;
        }
        CommandKind::SetRally { buildings, rally } => {
            tracing::debug!(
                step = command.step,
                player = command.player.0,
                buildings = buildings.len(),
                ?rally,
                "rally point"
            );
            return production::set_rally(world, command.player, buildings, *rally);
        }
        CommandKind::Repeat { building, on } => {
            tracing::debug!(
                step = command.step,
                player = command.player.0,
                building = building.0,
                on,
                "repeat mode"
            );
            return production::set_repeat(world, command.player, *building, *on);
        }
        CommandKind::Research { building, tech } => {
            match production::research(world, command.player, *building, tech) {
                Ok(()) => {
                    tracing::debug!(step = command.step, player = command.player.0, building = building.0, tech = %tech, "technology queued")
                }
                Err(refused) => {
                    tracing::debug!(step = command.step, player = command.player.0, building = building.0, tech = %tech, ?refused, "technology not queued");
                    let kind = match refused {
                        production::Refused::CannotAfford(short) => {
                            Some(NoticeKind::CannotAfford(short))
                        }
                        production::Refused::Full => Some(NoticeKind::QueueFull),
                        production::Refused::NotBuilt => Some(NoticeKind::NotBuilt),
                        _ => None,
                    };
                    if let Some(kind) = kind {
                        notice::tell(world, command.player, kind);
                    }
                }
            }
            return;
        }
        CommandKind::Advance { building } => {
            match production::advance(world, command.player, *building) {
                Ok(age) => tracing::debug!(
                    step = command.step,
                    player = command.player.0,
                    building = building.0,
                    ?age,
                    "advancing"
                ),
                Err(refused) => {
                    tracing::debug!(
                        step = command.step,
                        player = command.player.0,
                        building = building.0,
                        ?refused,
                        "not advancing"
                    );
                    let kind = match refused {
                        production::Refused::CannotAfford(short) => {
                            Some(NoticeKind::CannotAfford(short))
                        }
                        production::Refused::Full => Some(NoticeKind::QueueFull),
                        production::Refused::NotBuilt => Some(NoticeKind::NotBuilt),
                        production::Refused::Advance(age::Refused::Requires(
                            age::Unmet::KindsOf { age, count },
                        )) => Some(NoticeKind::NeedsKindsOf { age, count }),
                        production::Refused::Advance(age::Refused::Requires(
                            age::Unmet::Named { age },
                        )) => Some(NoticeKind::NeedsNamed { age }),
                        _ => None,
                    };
                    if let Some(kind) = kind {
                        notice::tell(world, command.player, kind);
                    }
                }
            }
            return;
        }
        CommandKind::Upgrade { building } => {
            match production::upgrade(world, command.player, *building) {
                Ok(to) => {
                    tracing::debug!(step = command.step, player = command.player.0, building = building.0, to = %to, "upgrade queued")
                }
                Err(refused) => {
                    tracing::debug!(
                        step = command.step,
                        player = command.player.0,
                        building = building.0,
                        ?refused,
                        "upgrade not queued"
                    );
                    let kind = match refused {
                        production::Refused::CannotAfford(short) => {
                            Some(NoticeKind::CannotAfford(short))
                        }
                        production::Refused::NotBuilt => Some(NoticeKind::NotBuilt),
                        _ => None,
                    };
                    if let Some(kind) = kind {
                        notice::tell(world, command.player, kind);
                    }
                }
            }
            return;
        }
        CommandKind::SetOutput { building, resource } => {
            match factory::set(world, command.player, *building, *resource) {
                Ok(()) => tracing::debug!(
                    step = command.step,
                    player = command.player.0,
                    building = building.0,
                    ?resource,
                    "factory output set"
                ),
                Err(refused) => tracing::warn!(
                    step = command.step,
                    player = command.player.0,
                    building = building.0,
                    ?refused,
                    "factory output not set"
                ),
            }
            return;
        }
        CommandKind::Barter {
            market,
            resource,
            buy,
        } => {
            match market::barter(world, command.player, *market, *resource, *buy) {
                Ok(gold) => tracing::debug!(
                    step = command.step,
                    player = command.player.0,
                    ?resource,
                    buy,
                    gold,
                    "barter"
                ),
                Err(market::Refused::CannotAfford(short)) => {
                    notice::tell(world, command.player, NoticeKind::CannotAfford(short))
                }
                Err(refused) => tracing::debug!(
                    step = command.step,
                    player = command.player.0,
                    ?refused,
                    "barter refused"
                ),
            }
            return;
        }
        CommandKind::Pack { building } => {
            match packing::pack(world, command.player, *building) {
                Ok(()) => tracing::debug!(
                    step = command.step,
                    player = command.player.0,
                    building = building.0,
                    "packing up"
                ),
                Err(packing::Refused::NotBuilt) => {
                    notice::tell(world, command.player, NoticeKind::NotBuilt)
                }
                Err(packing::Refused::NotPackable) => tracing::warn!(
                    step = command.step,
                    player = command.player.0,
                    building = building.0,
                    "packing ordered at a building the player does not pack; skipped"
                ),
                Err(refused) => tracing::debug!(
                    step = command.step,
                    player = command.player.0,
                    building = building.0,
                    ?refused,
                    "not packed"
                ),
            }
            return;
        }
        CommandKind::SetUp { unit, at } => {
            match packing::send(world, command.player, *unit, *at) {
                Ok(()) => tracing::debug!(
                    step = command.step,
                    player = command.player.0,
                    unit = unit.0,
                    x = at.x,
                    z = at.y,
                    "packed building sent"
                ),
                Err(refused) => tracing::debug!(
                    step = command.step,
                    player = command.player.0,
                    unit = unit.0,
                    ?refused,
                    "packed building not sent"
                ),
            }
            return;
        }
        CommandKind::Ungarrison { building } => {
            let target = world
                .get_resource::<SimIndex>()
                .and_then(|i| i.entity(*building));
            match target.filter(|&e| {
                world
                    .query::<&super::building::SimBuilding>()
                    .get(e)
                    .is_some_and(|b| b.owner == command.player)
            }) {
                Some(e) => {
                    tracing::debug!(
                        step = command.step,
                        player = command.player.0,
                        building = building.0,
                        "garrison released"
                    );
                    garrison::release(world, e);
                }
                None if target.is_some() => tracing::warn!(
                    step = command.step,
                    player = command.player.0,
                    building = building.0,
                    "release ordered at another player's building; skipped"
                ),
                None => tracing::debug!(
                    step = command.step,
                    player = command.player.0,
                    building = building.0,
                    "release ordered at a building no longer standing"
                ),
            }
            return;
        }
        CommandKind::Reseed { mill, count } => {
            match farm::queue(world, command.player, *mill, *count) {
                Ok(()) => tracing::debug!(
                    step = command.step,
                    player = command.player.0,
                    mill = mill.0,
                    count,
                    "reseeds queued"
                ),
                Err(refused) => {
                    tracing::debug!(
                        step = command.step,
                        player = command.player.0,
                        mill = mill.0,
                        count,
                        ?refused,
                        "reseeds not queued"
                    );
                    let kind = match refused {
                        farm::Refused::CannotAfford(short) => Some(NoticeKind::CannotAfford(short)),
                        farm::Refused::NotBuilt => Some(NoticeKind::NotBuilt),
                        farm::Refused::NotAMill => None,
                    };
                    if let Some(kind) = kind {
                        notice::tell(world, command.player, kind);
                    }
                }
            }
            return;
        }
        _ => {}
    }
    let (CommandKind::Move { units, .. }
    | CommandKind::Stop { units }
    | CommandKind::Gather { units, .. }
    | CommandKind::Build { units, .. }
    | CommandKind::BuildLine { units, .. }
    | CommandKind::BuildSpan { units, .. }
    | CommandKind::Trade { units, .. }
    | CommandKind::Haul { units, .. }
    | CommandKind::Garrison { units, .. }
    | CommandKind::Board { units, .. }
    | CommandKind::Unload { units, .. }
    | CommandKind::Construct { units, .. }
    | CommandKind::Attack { units, .. }
    | CommandKind::SetStance { units, .. }) = &command.kind
    else {
        return;
    };
    let mut own = Vec::with_capacity(units.len());
    let (mut gone, mut foreign) = (0usize, 0usize);
    {
        let Some(index) = world.get_resource::<SimIndex>() else {
            tracing::error!(step = command.step, "command applied before sim::setup");
            return;
        };
        let sim_units = world.query::<&SimUnit>();
        for &id in units {
            match index
                .entity(id)
                .and_then(|e| sim_units.get(e).map(|u| (e, u.owner)))
            {
                Some((e, owner)) if owner == command.player => own.push(e),
                Some(_) => foreign += 1,
                None => gone += 1,
            }
        }
    }
    if foreign > 0 {
        tracing::warn!(
            step = command.step,
            player = command.player.0,
            foreign,
            "order for units the player does not own; skipped"
        );
    }
    if gone > 0 {
        tracing::debug!(
            step = command.step,
            player = command.player.0,
            gone,
            "order for units no longer alive"
        );
    }
    tracing::debug!(step = command.step, player = command.player.0, units = own.len(), kind = ?command.kind, "command");

    // Any order a caravan is given ends its trading run (a Trade order starts a new one).
    // So does any going into shelter (a Garrison order sets a new one off).
    for &e in &own {
        trade::stop(world, e);
        haul::stop(world, e);
        if !matches!(command.kind, CommandKind::SetStance { .. }) {
            garrison::forget(world, e);
            super::transport::forget(world, e);
            super::siege::forget(world, e);
        }
    }
    match &command.kind {
        CommandKind::Trade { market, .. } => {
            let market_at = world
                .get_resource::<SimIndex>()
                .and_then(|i| i.entity(*market))
                .and_then(|e| world.query::<&Transform>().get(e).map(|t| t.position));
            for &e in &own {
                combat::disengage(world, e);
                if trade::trades_at(world, e).is_some() {
                    trade::start(world, command.player, e, *market);
                } else if let (Some(to), Some(mut agent)) =
                    (market_at, world.query_mut::<&mut NavAgent>().get_mut(e))
                {
                    agent.set_target(to);
                }
            }
        }
        CommandKind::Haul { from, to, .. } => {
            let from_at = world
                .get_resource::<SimIndex>()
                .and_then(|i| i.entity(*from))
                .and_then(|e| world.query::<&Transform>().get(e).map(|t| t.position));
            for &e in &own {
                combat::disengage(world, e);
                if world.query::<&haul::Hauler>().get(e).is_some() {
                    haul::route(world, command.player, e, *from, *to);
                } else if let (Some(at), Some(mut agent)) =
                    (from_at, world.query_mut::<&mut NavAgent>().get_mut(e))
                {
                    agent.set_target(at);
                }
            }
        }
        CommandKind::Move { to, .. } => {
            for &e in &own {
                worker::drop_task(world, e);
                combat::disengage(world, e);
            }
            // A wagon goes along its rails, to the rail nearest where it was sent.
            let (wagons, walkers): (Vec<Entity>, Vec<Entity>) =
                own.iter().partition(|&&e| rails::on_rails(world, e));
            for e in wagons {
                rails::send_toward(world, e, *to);
            }
            march::order(world, &walkers, *to);
        }
        CommandKind::Stop { .. } => {
            for e in own {
                worker::drop_task(world, e);
                combat::disengage(world, e);
                if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
                    agent.clear_target();
                }
            }
        }
        CommandKind::Gather { node, .. } => {
            let node_at = world
                .get_resource::<SimIndex>()
                .and_then(|i| i.entity(*node))
                .and_then(|e| {
                    world
                        .query::<(&SimResource, &Transform)>()
                        .get(e)
                        .map(|(n, t)| (n.open_to(command.player), t.position))
                });
            let Some((open, node_at)) = node_at else {
                tracing::debug!(
                    step = command.step,
                    node = node.0,
                    "gather order for a node that is gone"
                );
                return;
            };
            if !open {
                tracing::warn!(
                    step = command.step,
                    player = command.player.0,
                    node = node.0,
                    "gather order for another player's farm; skipped"
                );
                return;
            }
            // The workers spread over the clump (`gather::spread`); the rest walk to it.
            let workers: Vec<Entity> = own
                .iter()
                .copied()
                .filter(|&e| {
                    world.query::<&Worker>().get(e).is_some() && gather::can_work(world, e, *node)
                })
                .collect();
            for &e in &own {
                combat::disengage(world, e);
            }
            for (e, to) in gather::spread(world, command.player, *node, &workers) {
                gather::assign(world, e, to);
            }
            for e in own.into_iter().filter(|e| !workers.contains(e)) {
                if let Some(who) = world.query::<&NavAgent>().get(e).map(|a| a.mover()) {
                    // The rest go to it, as far as their own ground goes (villagers to the shore
                    // before fish).
                    let to = super::march::own_ground(world, e, who, node_at);
                    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
                        agent.set_target(to);
                    }
                }
            }
        }
        CommandKind::Build { building, at, .. } => lay(world, command, &own, building, *at, None),
        CommandKind::BuildSpan {
            building, at, size, ..
        } => lay(world, command, &own, building, *at, Some(*size)),
        CommandKind::BuildLine { building, at, .. } => {
            let (mut first, mut laid) = (None, 0usize);
            for spot in at {
                match construction::place(world, command.player, building, *spot) {
                    Ok((site, _)) => {
                        first.get_or_insert(site);
                        laid += 1;
                    }
                    Err(construction::Refused::CannotAfford(short)) => {
                        notice::tell(world, command.player, NoticeKind::CannotAfford(short));
                        break;
                    }
                    // Taken since the player's screen showed it free: that piece is left out.
                    Err(_) => {}
                }
            }
            tracing::debug!(step = command.step, player = command.player.0, building = %building, asked = at.len(), laid, "line laid");
            if let Some(site) = first {
                set_to_build(world, &own, site);
            }
        }
        CommandKind::Construct { site, .. } => set_to_build(world, &own, *site),
        CommandKind::Attack { target, .. } => {
            let target_at = world
                .get_resource::<SimIndex>()
                .and_then(|i| i.entity(*target))
                .and_then(|e| world.query::<&Transform>().get(e).map(|t| t.position));
            let Some(target_at) = target_at else {
                tracing::debug!(
                    step = command.step,
                    target = target.0,
                    "attack order on something already gone"
                );
                return;
            };
            for e in own {
                worker::drop_task(world, e);
                if world.query::<&Combat>().get(e).is_some() {
                    combat::order_attack(world, e, *target);
                } else if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
                    agent.set_target(target_at);
                }
            }
        }
        CommandKind::SetStance { stance, .. } => {
            for e in own {
                combat::set_stance(world, e, *stance);
            }
        }
        CommandKind::Garrison { building, .. } => {
            garrison::order(world, command.player, &own, *building)
        }
        CommandKind::Board { transport, .. } => {
            super::transport::board(world, command.player, &own, *transport)
        }
        CommandKind::Unload { at, .. } => {
            let rest = super::transport::land(world, &own, *at);
            for &e in &rest {
                worker::drop_task(world, e);
                combat::disengage(world, e);
            }
            march::order(world, &rest, *at);
        }
        CommandKind::Train { .. }
        | CommandKind::SetRally { .. }
        | CommandKind::Repeat { .. }
        | CommandKind::Reseed { .. }
        | CommandKind::Research { .. }
        | CommandKind::Advance { .. }
        | CommandKind::Upgrade { .. }
        | CommandKind::Barter { .. }
        | CommandKind::SetOutput { .. }
        | CommandKind::Ungarrison { .. }
        | CommandKind::Pack { .. }
        | CommandKind::SetUp { .. }
        | CommandKind::Surrender => {}
    }
}

/// Lays a foundation of `building` at `at` (`size` metres where given: a bridge) for the command's
/// player, and sets the workers among `own` to build it; a refusal the player should hear of is
/// told.
fn lay(
    world: &mut World,
    command: &Command,
    own: &[Entity],
    building: &str,
    at: Vec2,
    size: Option<Vec2>,
) {
    match construction::place_sized(world, command.player, building, at, size) {
        Ok((site, _)) => {
            tracing::debug!(step = command.step, player = command.player.0, building = %building, site = site.0, "foundation laid");
            set_to_build(world, own, site);
        }
        // The player's screen showed a free, affordable spot; under latency it may no longer be.
        Err(refused) => {
            tracing::debug!(step = command.step, player = command.player.0, building = %building, ?refused, "foundation not laid");
            let kind = match refused {
                construction::Refused::CannotAfford(short) => Some(NoticeKind::CannotAfford(short)),
                construction::Refused::Taken => Some(NoticeKind::PlaceTaken),
                construction::Refused::AtLimit(limit) => Some(NoticeKind::AtLimit { limit }),
                construction::Refused::Unknown
                | construction::Refused::NoFootprint
                | construction::Refused::TooEarly => None,
            };
            if let Some(kind) = kind {
                notice::tell(world, command.player, kind);
            }
        }
    }
}

/// The workers among `units` build `site`; the others are not builders and stay as they are.
fn set_to_build(world: &mut World, units: &[Entity], site: SimId) {
    for &e in units {
        if world.query::<&Worker>().get(e).is_some() {
            combat::disengage(world, e);
            construction::assign(world, e, site);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stop(player: u8, step: u64) -> Command {
        Command {
            player: PlayerId(player),
            step,
            kind: CommandKind::Stop {
                units: vec![SimId(player.into())],
            },
        }
    }

    #[test]
    fn due_commands_come_out_by_player_then_arrival() {
        let mut q = CommandQueue::default();
        q.push(stop(1, 3));
        q.push(stop(0, 3));
        q.push(stop(1, 5));
        q.push(stop(0, 2)); // overdue at step 3
        assert!(q.take_due(1).is_empty());

        let due = q.take_due(3);
        let players: Vec<u8> = due.iter().map(|c| c.player.0).collect();
        assert_eq!(players, [0, 0, 1]);
        assert!(
            due.iter().all(|c| c.step == 3),
            "stamped with the step that applied them"
        );
        assert_eq!(q.pending_len(), 1);
        assert_eq!(q.log, due);
    }
}
