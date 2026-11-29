//! The simulation's only way in. Every action of a player or of the AI is a [`Command`] in the
//! [`CommandQueue`]; the step changes the world only by applying them.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::unit::{SimUnit, UnitId, UnitIndex};
use super::PlayerId;

/// What a command does.
#[derive(Clone, Debug, PartialEq)]
pub enum CommandKind {
    /// Walk the units to a point on the ground, world `(x, z)`.
    Move { units: Vec<UnitId>, to: Vec2 },
    /// Stop the units where they are.
    Stop { units: Vec<UnitId> },
}

/// Who, at which step, what.
#[derive(Clone, Debug, PartialEq)]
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
    /// Every command applied, with the step it was applied at: a replay is this list.
    pub log: Vec<Command>,
}

struct Pending {
    arrival: u64,
    command: Command,
}

impl CommandQueue {
    pub fn push(&mut self, command: Command) {
        self.pending.push(Pending { arrival: self.arrivals, command });
        self.arrivals += 1;
    }

    /// Takes out, in order, the commands due at `step` (or overdue), stamped with `step`.
    pub fn take_due(&mut self, step: u64) -> Vec<Command> {
        let (mut due, rest): (Vec<Pending>, Vec<Pending>) =
            std::mem::take(&mut self.pending).into_iter().partition(|p| p.command.step <= step);
        self.pending = rest;
        due.sort_by_key(|p| (p.command.player, p.arrival));
        let due: Vec<Command> = due.into_iter().map(|p| Command { step, ..p.command }).collect();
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
    let (CommandKind::Move { units, .. } | CommandKind::Stop { units }) = &command.kind;
    let mut own = Vec::with_capacity(units.len());
    let (mut gone, mut foreign) = (0usize, 0usize);
    {
        let Some(index) = world.get_resource::<UnitIndex>() else {
            tracing::error!(step = command.step, "command applied before sim::setup");
            return;
        };
        let sim_units = world.query::<&SimUnit>();
        for &id in units {
            match index.entity(id).and_then(|e| sim_units.get(e).map(|u| (e, u.owner))) {
                Some((e, owner)) if owner == command.player => own.push(e),
                Some(_) => foreign += 1,
                None => gone += 1,
            }
        }
    }
    if foreign > 0 {
        tracing::warn!(step = command.step, player = command.player.0, foreign, "order for units the player does not own; skipped");
    }
    if gone > 0 {
        tracing::debug!(step = command.step, player = command.player.0, gone, "order for units no longer alive");
    }
    tracing::debug!(step = command.step, player = command.player.0, units = own.len(), kind = ?command.kind, "command");

    let mut agents = world.query_mut::<&mut NavAgent>();
    for e in own {
        let Some(mut agent) = agents.get_mut(e) else { continue };
        match &command.kind {
            CommandKind::Move { to, .. } => agent.set_target(Vec3::new(to.x, 0.0, to.y)),
            CommandKind::Stop { .. } => agent.clear_target(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stop(player: u8, step: u64) -> Command {
        Command { player: PlayerId(player), step, kind: CommandKind::Stop { units: vec![UnitId(player.into())] } }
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
        assert!(due.iter().all(|c| c.step == 3), "stamped with the step that applied them");
        assert_eq!(q.pending_len(), 1);
        assert_eq!(q.log, due);
    }
}
