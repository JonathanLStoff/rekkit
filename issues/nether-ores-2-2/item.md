---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores
labels:
- mod:rusty_nether_ores
- step:2
- story
blocked_by: ['@nether-ores-1']
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: 2 Scaffold

## Description

## Comments

### 2026-12-27T22:51:05Z · @scaffolder

[scaffolder] partial: Scaffold of mods/rusty_nether_ores is complete and every check passes; partial only because the step's contract tickets are still open.
Files: mods/rusty_nether_ores/Cargo.toml, mods/rusty_nether_ores/Cargo.lock, mods/rusty_nether_ores/horizon-registry.toml, mods/rusty_nether_ores/content/horizon-mod.toml, mods/rusty_nether_ores/src/lib.rs, mods/rusty_nether_ores/tests/mod_tests.rs, mods/rusty_nether_ores/hooks/Cargo.toml, mods/rusty_nether_ores/hooks/Cargo.lock, mods/rusty_nether_ores/hooks/src/lib.rs, mods/rusty_nether_ores/hooks/src/drops.rs, mods/rusty_nether_ores/hooks/src/hazards.rs, mods/rusty_nether_ores/hooks/src/armed_ore.rs, mods/rusty_nether_ores/hooks/src/hellfish.rs, mods/rusty_nether_ores/hooks/src/worldgen.rs, mods/rusty_nether_ores/hooks/src/settings.rs
STATUS: partial (scaffold itself done). CHECK: cargo test domain crate pass (1 test); cargo check domain pass; cargo check hooks pass (4m45s cold); make check-mods MOD=rusty_nether_ores pass: '[OK] Validated rusty_nether_ores v0.1.0 (content files: 0, native sources: 7, hooks API: mod_api)'. No native/ folder. The hooks crate imports the domain crate as `nether`. Six hook modules each have an empty register(&mut dyn Registrar), called from hooks/src/lib.rs, settings first; other Hooks trait methods still need adding to lib.rs when a module needs them. Module doc comments and the descriptions in the manifests were written from the module names and general knowledge of the mod, not checked against the spec. No blocks, items, creative tab, assets or asset-map.json.

### 2026-12-27T22:53:32Z · @scaffolder

[scaffolder] partial: Addition to the scaffold: the seven mod_api::Hooks methods the plan needs are forwarded from lib.rs to module stubs; every check passes. Partial only because the step's contract tickets are still open.
Files: mods/rusty_nether_ores/hooks/src/lib.rs, mods/rusty_nether_ores/hooks/src/drops.rs, mods/rusty_nether_ores/hooks/src/hazards.rs, mods/rusty_nether_ores/hooks/src/armed_ore.rs, mods/rusty_nether_ores/hooks/src/hellfish.rs, mods/rusty_nether_ores/hooks/src/worldgen.rs, mods/rusty_nether_ores/hooks/src/settings.rs
Second report on this bead; the first (whole scaffold, one follow_up on the empty brief) was already collected.
CHECK, all pass: cargo check on both crates; cargo test domain (1 test); cargo clippy --all-targets -D warnings on both crates; make check-mods MOD=rusty_nether_ores: '[OK] Validated rusty_nether_ores v0.1.0 (content files: 0, native sources: 7, hooks API: mod_api)'.
Every module: register(r, ctx), settings first.
Hooks methods by module: drops: block_drops. hazards: player_destroyed_block, block_changed (called first). hellfish: block_changed (called second), entity_invulnerability_check, entity_join_level, finalize_spawn, register_entity_renderers. armed_ore, worldgen, settings: register only.
Left out, not Hooks methods: exp_drop, on_block_exploded, on_destroyed_by_player are BlockPart methods (attach with Registrar::block_part or block_part_tag in the module's register); general_entity_tick is an EntityPart method (attach with Registrar::entity_part or entity_part_with_state); mob_target is a host call; entity_part_with_state is a Registrar call. None of these needs lib.rs.
Stubs return the trait defaults (Flow::Continue or nothing).
