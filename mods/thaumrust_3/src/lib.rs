//! ThaumRust 3: the domain crate of the Thaumcraft 3 (Minecraft 1.4.7) port.
//!
//! Pure rules, testable without the engine. `hooks/` connects them to Horizon.

pub mod alembic;
pub mod arcane_bore;
pub mod arcane_bore_base;
pub mod arcane_bore_dig;
pub mod arcane_bore_screen;
pub mod arcane_door;
pub mod arcane_ear;
pub mod arcane_levitator;
pub mod arcane_pressure_plate;
pub mod arcane_worktable;
pub mod arcane_worktable_screen;
pub mod aspects;
pub mod aura;
pub mod bellows;
pub mod block_tints;
pub mod brain_jar;
pub mod client;
pub mod config;
pub mod crucible;
pub mod crystal_capacitor;
pub mod crystal_cluster;
pub mod crystal_core;
pub mod flux_goo;
pub mod golem_screens;
pub mod golem_screens_advanced;
pub mod golems;
pub mod hand_mirror_screen;
pub mod hungry_chest;
pub mod infernal_furnace;
pub mod infused_stone;
pub mod infusion_altar;
pub mod infusion_altar_screen;
pub mod items;
pub mod magic_mirror;
pub mod magical_flowers;
pub mod magical_saplings;
pub mod magical_trees;
pub mod marker;
pub mod net;
pub mod nitor;
pub mod obsidian_totem;
pub mod portable_hole;
pub mod recipes;
pub mod render;
pub mod research;
pub mod research_popup;
pub mod research_table;
pub mod research_table_screen;
pub mod tallow_candle;
pub mod thaumonomicon_map;
pub mod thaumonomicon_pages;
pub mod thaumonomicon_recipes;
pub mod warded_glass;
pub mod warded_jar;
pub mod warded_stone;
pub mod warding;
pub mod worldgen;

/// The mod's id and the namespace of everything it registers.
pub const MOD_ID: &str = "thaumrust_3";
