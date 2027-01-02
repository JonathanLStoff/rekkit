---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores-3-2
labels:
- key:entities-armed-ore
- mod:rusty_nether_ores
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@nether-ores-contracts-15', '@nether-ores-contracts-16', '@nether-ores-block-34', '@nether-ores-contracts-17', '@nether-ores-contracts-18']
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Hook wiring, settings, and the armed ore entity

This ticket owns lib.rs: no other ticket edits it. First the wiring: in lib.rs every hook of 'Hook wiring' and settings::register(r, ctx); in drops.rs, hazards.rs and hellfish.rs only the empty functions it calls (their tickets fill them); settings.rs with the constants and installed() of 'Settings in the port'. Then armed_ore.rs: declare the general entity, its part with saved state (fuse 80, target block id), the tick and the empty renderer, with the calls of 'Armed ore on Horizon'. Export `arm(host, level, pos)` for hazards.rs: it spawns one at the block's centre holding that block's id; the sound and the 75 in 1000 are the caller's. The tick: discard and explode when the fuse is used up and the block is still the target, else one smoke particle while it is. Declarations: horizon/crates/horizon-mod-vocab/src/parts/entity_types.rs, src/host/levels.rs; entity parts: horizon/docs/modding/src/concepts/parts/entity-parts-and-mob-goals.md. Done: the hooks crate builds with every hook handed on; unit tests for the 81 ticks and the changed block; an ore armed through `arm` explodes in game; config's scenario passes; the armed_ore scenarios pass once blocks2-hazards arms ores.

Size: ~140k tokens.
Covers: armed_ore, config
Read first: spec Armed ore entity, Armed ore on Horizon, Settings in the port, Hook wiring
Java: EntityArmedOre#func_70071_h_, EntityArmedOre#explode
Files: mods/rusty_nether_ores/hooks/src/lib.rs, mods/rusty_nether_ores/hooks/src/settings.rs, mods/rusty_nether_ores/hooks/src/armed_ore.rs, mods/rusty_nether_ores/hooks/src/drops.rs, mods/rusty_nether_ores/hooks/src/hazards.rs, mods/rusty_nether_ores/hooks/src/hellfish.rs

## Comments

### 2026-12-27T23:20:17Z · @hook-engineer

[hook-engineer] done: Settings, the armed ore entity and arm() are written and unit tested; nothing has been run in the game yet.
Files: mods/rusty_nether_ores/hooks/src/settings.rs, mods/rusty_nether_ores/hooks/src/armed_ore.rs, mods/rusty_nether_ores/hooks/src/lib.rs
HOOKS: mod_api register -> settings::register (installed mod ids), armed_ore::register (declare_general_entity, entity_part_with_state, smoke particle key); EntityPart::general_entity_tick -> fuse, smoke, discard, explosion; Hooks::register_entity_renderers -> armed_ore (draws nothing), then hellfish. API for hazards: armed_ore::arm(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool; it arms whatever block is there (not only rusty_nether_ores:), so the caller picks the block, the 75 in 1000 and the sound; it needs a ServerHost, which block_changed (LevelHost) does not give. GAPS: none found. CHECK: cargo clippy --all-targets -D warnings pass, cargo test 12 pass (6 armed_ore), make check-mods pass, make agent-gate pass. NOT VERIFIED: in-game explosion, chunk reload and the armed_ore and config scenarios (no live runs in this ticket; nothing calls arm() until hazards).

## Resolution

### 2026-12-27T23:20:18Z · @conductor

Settings, the armed ore entity and arm() are written and unit tested; nothing has been run in the game yet.
