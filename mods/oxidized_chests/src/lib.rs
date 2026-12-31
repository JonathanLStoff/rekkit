mod kind;
mod summary;
mod upgrade;

pub use kind::Kind;
pub use summary::top;
pub use upgrade::{Source, Upgrade, UPGRADES};

pub const ID: &str = "oxidized_chests";
