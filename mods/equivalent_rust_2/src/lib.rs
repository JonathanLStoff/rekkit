//! Equivalent Rust 2 domain logic: EMC values, fuel, Klein stars and charged items.

pub mod charge;
pub mod chest;
pub mod collector;
pub mod condenser;
pub mod emc;
pub mod furnace;
pub mod item;
pub mod klein;
pub mod pace;
pub mod passive;
pub mod relay;
pub mod repair;
pub mod stone;
pub mod tablet;
pub mod tools;

/// Namespace every id of this mod is registered under.
pub const NAMESPACE: &str = "equivalent_rust_2";
