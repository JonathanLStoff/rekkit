---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:blocks-scaffold
- mod:ccsensors
- role:scaffolder
- step:3
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Scaffold the mod: crate, manifest, hooks crate

The mod's skeleton, copied from mods/example_mod. Mod id ccsensors, shown name ccRustSensors (planning/mod-names.json), original author yoskaz01. src/lib.rs declares cards; hooks/src/lib.rs declares blocks and cards and hands the hooks of '3.4 Crate layout' on to a function of the same name in each; create those files as stubs that change nothing. Every other ticket of steps 3 and 5, of every part, comes after this one. Done: make check-mods MOD=ccsensors is clean and both crates build without warnings.

Size: ~60k tokens.
Read first: spec 1. Overview & Version Target, 3.4 Crate layout
Files: mods/ccsensors/Cargo.toml, mods/ccsensors/horizon-registry.toml, mods/ccsensors/content/horizon-mod.toml, mods/ccsensors/hooks/Cargo.toml, mods/ccsensors/hooks/src/lib.rs, mods/ccsensors/src/lib.rs

## Comments

### 2026-12-29T23:18:00Z · @scaffolder

[scaffolder] done: Skeleton of ccrustsensors: domain crate, manifests and hooks crate with stub modules blocks and cards. Both crates clippy clean, check-mods OK, contract-check 32 missing content (expected).
Files: mods/ccsensors/Cargo.toml, mods/ccsensors/Cargo.lock, mods/ccsensors/horizon-registry.toml, mods/ccsensors/content/horizon-mod.toml, mods/ccsensors/src/lib.rs, mods/ccsensors/src/cards.rs, mods/ccsensors/hooks/Cargo.toml, mods/ccsensors/hooks/Cargo.lock, mods/ccsensors/hooks/src/lib.rs, mods/ccsensors/hooks/src/blocks.rs, mods/ccsensors/hooks/src/cards.rs
hooks/src/lib.rs hands on register, block_drops and block_animate_tick (the last two only for ccrustsensors: blocks). use_item_on, use_without_item, set_placed_by and should_redstone_wire_connect_to are block parts, on_item_use_first and tooltip are item parts: attach them in blocks::register / cards::register, lib.rs needs no change. Later parts that add a module (sensor, controller, network, reading, modules, settings) must add its mod line to lib.rs. No tests run or written, not run in the game, not packaged.

## Resolution

### 2026-12-29T23:18:00Z · @conductor

Skeleton of ccrustsensors: domain crate, manifests and hooks crate with stub modules blocks and cards. Both crates clippy clean, check-mods OK, contract-check 32 missing content (expected).
