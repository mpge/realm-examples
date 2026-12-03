use realm::{Replicate, network::PlayerId};
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub(crate) const HALF_WIDTH: f32 = 14.;
pub(crate) const HALF_HEIGHT: f32 = 8.;
pub(crate) const REACH: f32 = 2.;

/// Interactable inhabitants and resources found in the meadow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// A ribbonwillow that yields logs and Woodcutting XP.
    Willow,
    /// An amber seam that yields ore and Mining XP.
    Seam,
    /// A wandering reedcap goblin.
    Goblin,
}

/// Positions are in Realm world units. The client uses this same planting plan for offline drawings.
pub(crate) const PLANTING: &[(Kind, [f32; 2])] = &[
    (Kind::Willow, [-11., -5.]),
    (Kind::Willow, [-9., -3.6]),
    (Kind::Willow, [-6.4, -4.5]),
    (Kind::Willow, [-4.2, -2.3]),
    (Kind::Willow, [-10.5, 3.8]),
    (Kind::Willow, [-8.8, 5.3]),
    (Kind::Willow, [0.8, 5.6]),
    (Kind::Willow, [3.1, 6.2]),
    (Kind::Seam, [3.4, -1.7]),
    (Kind::Seam, [7.3, -4.5]),
    (Kind::Seam, [9.1, -3.4]),
    (Kind::Seam, [10.6, -5.2]),
    (Kind::Goblin, [-4.2, 3.3]),
    (Kind::Goblin, [6.8, 2.3]),
    (Kind::Goblin, [10.6, 5.1]),
];

/// A resource or goblin as seen by a connected player.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Landmark {
    /// Determines the drawing and interaction.
    pub kind: Kind,
    /// Remaining health for goblins, or one when a resource can be harvested.
    pub remaining: u32,
}
impl Landmark {
    pub(crate) fn fresh(kind: Kind) -> Self {
        Self {
            kind,
            remaining: if kind == Kind::Goblin { 6 } else { 1 },
        }
    }
}
impl Replicate for Landmark {
    const NAME: &'static str = "clearing.landmark";
}

/// Replicated inventory counts and skill levels for a character.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Pack {
    /// Number of ribbonwillow logs.
    pub logs: u64,
    /// Number of amber ore pieces.
    pub ore: u64,
    /// Current Woodcutting level.
    pub wood_level: u8,
    /// Current Mining level.
    pub mine_level: u8,
}
impl Default for Pack {
    fn default() -> Self {
        Self {
            logs: 0,
            ore: 0,
            wood_level: 1,
            mine_level: 1,
        }
    }
}
impl Replicate for Pack {
    const NAME: &'static str = "clearing.pack";
}

/// Item offered in a one-for-one barter through `trade.offer`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goods {
    /// Offer a ribbonwillow log for one amber ore.
    Log,
    /// Offer an amber ore for one ribbonwillow log.
    Ore,
}
impl Goods {
    pub(crate) fn other(self) -> Self {
        match self {
            Self::Log => Self::Ore,
            Self::Ore => Self::Log,
        }
    }
    #[cfg(feature = "client")]
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Log => "log",
            Self::Ore => "ore",
        }
    }
}

/// An outstanding barter, replicated on both participants until it closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    /// Identifies the exact terms when responding with `trade.reply`.
    pub ticket: u64,
    /// Player who proposed the swap.
    pub from: PlayerId,
    /// Player who can accept the swap.
    pub to: PlayerId,
    /// The sender gives one of this item and receives one of the other kind.
    pub give: Goods,
    /// Deadline on the server's elapsed simulation clock.
    pub expires: Duration,
}
impl Replicate for Offer {
    const NAME: &'static str = "clearing.offer";
}
