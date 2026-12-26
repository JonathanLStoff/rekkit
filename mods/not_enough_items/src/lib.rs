//! Not Enough Items domain logic: the item list and its search, the options and the cheat modes.

pub mod brewing;
pub mod cheat;
pub mod config;
pub mod enchant;
pub mod items;

/// Namespace every id of this mod is registered under.
pub const NAMESPACE: &str = "not_enough_items";
/// The recipe views: which recipes a stack has, and where their slots sit.
pub mod recipes;
