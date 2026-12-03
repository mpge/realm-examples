//! Clearing's meadow, game server and native client.
#[cfg(feature = "server")]
mod accounts;
#[cfg(feature = "server")]
pub use accounts::configure;
#[cfg(feature = "server")]
mod game;
#[cfg(feature = "server")]
pub use game::meadow;
#[cfg(feature = "client")]
pub mod client;
#[cfg(any(feature = "client", feature = "server"))]
mod meadow_map;
#[cfg(any(feature = "client", feature = "server"))]
pub use meadow_map::{Goods, Kind, Landmark, Offer, Pack};
#[cfg(feature = "server")]
mod trade;
