//! A match's starting state: the map, the players and what each of them starts with.

use gizmo::prelude::*;

use super::map::MapSpec;
use super::PlayerId;
use crate::data::GameData;

/// One player's start.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerStart {
    pub player: PlayerId,
    /// Where the base stands, world `(x, z)`.
    pub base: Vec2,
    /// Unit ids from `data/units.ron`, in the order they are placed.
    pub units: Vec<String>,
}

/// Why a scenario does not fit the data.
#[derive(Debug, PartialEq)]
pub enum SetupError {
    UnknownUnit { player: PlayerId, unit: String },
    DuplicatePlayer(PlayerId),
    BaseOffMap(PlayerId),
}

impl std::fmt::Display for SetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SetupError::UnknownUnit { player, unit } => {
                write!(f, "player {} starts with \"{unit}\", which is not in units.ron", player.0)
            }
            SetupError::DuplicatePlayer(p) => write!(f, "player {} is listed twice", p.0),
            SetupError::BaseOffMap(p) => write!(f, "player {}'s base is off the map", p.0),
        }
    }
}

impl std::error::Error for SetupError {}

/// Everything needed to begin a match.
#[derive(Clone, Debug, PartialEq)]
pub struct Scenario {
    pub map: MapSpec,
    pub players: Vec<PlayerStart>,
}

/// Spacing of the starting line-up, metres — a cell apart, wider than units push each other.
pub const START_SPACING: f32 = 2.0;

impl Scenario {
    /// Phase 0's test match: the flat 1v1 map, two players in opposite corners, each with one of
    /// every unit in the data so far. Not the real start (a town center, four villagers and a scout):
    /// that comes with buildings in phase 1.
    pub fn test_duel() -> Self {
        let units: Vec<String> = ["villager", "villager", "villager", "villager", "militia", "archer", "light_cavalry"]
            .map(String::from)
            .into();
        let corner = MapSpec::DUEL.half_extent() * 0.6;
        Scenario {
            map: MapSpec::DUEL,
            players: vec![
                PlayerStart { player: PlayerId(0), base: Vec2::new(-corner, corner), units: units.clone() },
                PlayerStart { player: PlayerId(1), base: Vec2::new(corner, -corner), units },
            ],
        }
    }

    /// Checks the scenario against the data: every unit exists, every player once, every base on the map.
    pub fn validate(&self, data: &GameData) -> Result<(), SetupError> {
        let half = self.map.half_extent();
        let mut seen = std::collections::BTreeSet::new();
        for start in &self.players {
            if !seen.insert(start.player) {
                return Err(SetupError::DuplicatePlayer(start.player));
            }
            if start.base.abs().max_element() > half {
                return Err(SetupError::BaseOffMap(start.player));
            }
            if let Some(unit) = start.units.iter().find(|u| data.unit(u).is_none()) {
                return Err(SetupError::UnknownUnit { player: start.player, unit: unit.clone() });
            }
        }
        Ok(())
    }

    /// Where the `i`-th starting unit of a player stands: rows of four in front of the base.
    pub fn start_position(base: Vec2, i: usize) -> Vec3 {
        let (col, row) = ((i % 4) as f32 - 1.5, (i / 4) as f32);
        Vec3::new(base.x + col * START_SPACING, 0.0, base.y + row * START_SPACING)
    }
}
