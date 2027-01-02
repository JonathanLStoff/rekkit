---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores-3-2
labels:
- key:entities-hellfish
- mod:rusty_nether_ores
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@nether-ores-contracts-15', '@nether-ores-contracts-16', '@nether-ores-block-34', '@nether-ores-hook']
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Hellfish: attributes, fire, calling and hiding

The hellfish as a content entity type on the silverfish, with an entity part in hellfish.rs, using the calls of 'Hellfish on Horizon'. Name: Hellfish. Texture: the original assets/netherores/textures/mob/hellfish.png (64x32), copied unchanged and drawn by our own renderer (guide: horizon/docs/modding/src/how-to/client/entity-renderers.md). No natural spawning, no spawn egg, no loot. lib.rs already hands the hooks on ('Hook wiring'): fill hellfish.rs only. Calling frees two per block: removing hellfish_netherrack frees one through blocks2-hazards' block_changed, so spawn only the second here (level_spawn_entity, SpawnBody::Living). The search order and the 1 in 2 stop are a pure function with unit tests. Hide with a write that sends no neighbour update, then the puff and entity_discard. Entity type file keys: horizon/docs/modding/src/how-to/content-mods.md, 'A living type'. Speed: start at 0.41 and compare with a vanilla silverfish in game. Done: contract-check clean for hellfish; the hellfish scenarios pass, and those of hellfish_swarm once blocks2-hazards is in.

Size: ~190k tokens.
Covers: hellfish, hellfish_swarm
Read first: spec Hellfish entity, Hellfish calling and hiding, Hellfish on Horizon
Java: EntityHellfish#func_110147_ax, EntityHellfish#func_70626_be, EntityHellfish#func_70652_k
Files: mods/rusty_nether_ores/content/data/rusty_nether_ores/horizon/entity_type/hellfish.json, mods/rusty_nether_ores/content/assets/rusty_nether_ores/lang/en_us.json, mods/rusty_nether_ores/content/assets/rusty_nether_ores/textures/entity/hellfish.png, mods/rusty_nether_ores/hooks/src/hellfish.rs

## Comments

### 2026-12-27T23:31:03Z · @hook-engineer

[hook-engineer] partial: Hellfish written (type, attributes, fire, bite, calling, hiding, renderer); clippy, 34 crate tests and contract-check pass. check-mods and agent-gate fail only because scripts/pack_mod.py does not allow horizon/entity_type/. Nothing was run in the game.
Files: mods/rusty_nether_ores/hooks/src/hellfish.rs, mods/rusty_nether_ores/content/data/rusty_nether_ores/horizon/entity_type/hellfish.json, mods/rusty_nether_ores/content/assets/rusty_nether_ores/textures/entity/hellfish.png, mods/rusty_nether_ores/content/assets/rusty_nether_ores/lang/en_us.json, mods/rusty_nether_ores/asset-map.json
HOOKS:
- register -> entity part with state on rusty_nether_ores:hellfish. general_entity_tick rolls the attributes once (saved flag), burns what it bit, clears its fire, calls 20 ticks after a hit, forgets an unreachable target, hides.
- entity_join_level -> removes the two silverfish goals, puts Stroll back at priority 5. The tick does the same for a hellfish it does not know (a change of dimension fires no join).
- entity_invulnerability_check -> fire damage is refused; hits are noted for the next tick in a static map by entity id (hit, bitten).
- register_entity_renderers -> our own SilverfishModel tree with the original hellfish.png.
FOR HAZARDS: hellfish::release(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool frees one with its puff. It needs a ServerHost; block_changed only has a LevelHost, so queue the position there and call release from a hook with a ServerHost. The call itself spawns only the second hellfish, so calling frees one per block until hazards does this.
DIFFERENCES FROM THE SPEC:
- Uses entity_invulnerability_check, not living_damage_post: lib.rs does not forward the latter, and the check also covers blocked hits, as the original does. A mod that queries invulnerability with a hellfish as the source would also count as a hit.
- The is_fire tag's damage types are a list in code: that hook's host has no damage tag read.
- A target without a path is forgotten after 20 ticks out of reach, not at once: today's paths end between searches.
- Hiding sends the block to clients (CLIENTS | KNOWN_SHAPE), no neighbour update; the original sent neither.
- The hurt flash is a red tint, an approximation of vanilla's overlay.
CHECK: make check-mods MOD=rusty_nether_ores fail (packer list); agent-gate fail (same error); contract-check pass.
NOT CHECKED: scenarios, speed against a silverfish, model look.

## Resolution

### 2026-12-28T03:55:22Z · @conductor

Attributes, fire, calling and hiding scenarios pass live.
