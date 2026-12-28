//! Soul Shards on the engine, run by the `souls` crate's rules.

#[derive(Default)]
pub struct SoulShards;

#[mod_api::horizon_mod]
impl mod_api::Hooks for SoulShards {}
