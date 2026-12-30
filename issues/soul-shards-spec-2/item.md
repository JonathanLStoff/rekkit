---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards
labels:
- step:1
- mod:oxidized_shards
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: spec part block_entities

## Description

## Comments

### 2026-12-28T15:08:01Z · @spec-writer

[spec-writer] done: Soul cage, soul forge and soul crystal block entities: outline, attributes and 15 tickets (1500k). Horizon cannot run a mob's spawn rules; replaced by our own table of the 1.4.7 rules.
Files: planning/mods/oxidized_shards.parts/block_entities.md, planning/mods/oxidized_shards.parts/block_entities.features.json, planning/mods/oxidized_shards.tickets/block_entities.json
STATUS: done
SPEC: planning/mods/oxidized_shards.parts/block_entities.md
COUNTS (registered, outlined): block entities 3, 3 (cage, soulforge, soultower); containers 1, 1; GUIs 1, 1; block entity renderers 1, 1 (TESRSoulTower); soul forge recipes 7, 7. Diffuser and Infuser left out (unregistered).
TICKETS: 15 tickets, 1500k tokens; depends on entities-cage-mobs. fleet-tickets CHECK=1: no problem in this part; the 15 left are items and features of parts not written yet.
HOOKS: block_entity_ticks/tick, block_entity_client_ticks/client_tick, block_entity_submit, block_entity_update_tag, screen_draw, menu_quick_move, neighbor_changed; host level_spawn_mob, level_entities_in, level_has_collisions, level_fluid_state, level_brightness, level_get_sky_darken, entity_type_dimensions, entity_broadcast_event, bake_layer, keep_model, kept_model, recipes_of_type, item_burn_time. All found with hook-find/hook-show; none run.
CORE: inventory, util::XorShift64.
SPAWN RULES: no host method runs SpawnPlacements.checkSpawnRules, Mob.checkSpawnRules or Mob.checkSpawnObstruction for a chosen kind and position. mob_spawn_placement_check and mob_spawn_position_check only listen when the game asks; level_spawn_mob applies no rules and returns a mob that has already joined. Replacement: a table of the 1.4.7 rules in pure Rust over host reads. The rule numbers are from knowledge of vanilla 1.4.7, whose classes are not in our archives: unverified. TESoulCage#getCanSpawnHere has no class check; it is room and no liquid only, and tier 5 accepts it OR the mob's own rules.
MAP CORRECTIONS (section 2.6): the crowd check runs before every mob, not once a wave; blaze/skeleton/zombie cages count only cage-made ones; positions are from the block's corner; the wave counter is not restored on reload. Section 9's 'block_animate_tick' for smoke and flame: use the client tick, the original does it every tick.
FOR THE BLOCKS PART: my tests tickets own the contract files soul_cage.json, soul_forge.json and soul_crystal.json (contract and contract_b): do not make them again, order block tickets after block_entities-tests-cage-a/b, -forge-a/b, -crystal-a/b. I assume it makes the three blocks' content and textures, and that block_entities-forge-hooks, -cage-hooks and -crystal-look come after that: their keys are not known yet, so that order is missing.
FOR THE ITEMS PART: the shard's use calls fill() in hooks/src/cage.rs (block_entities-cage-hooks).
FOR THE OTHER PART / SCAFFOLD: src/lib.rs must declare forge, cage, spawn_rules; hooks/src/lib.rs forge, forge_screen, cage, cage_look, crystal (and spawned_mobs), and attach their parts. No scaffold ticket exists yet; the tickets here should come after it.
SEEN IN BlockCage (blocks part): the shard dropped by a broken cage has mobtype and mobname but not specialmob, so a wither skeleton or zombie villager cage gives back a plain shard.
OPEN: 4
1. Forge shift-click as in the original (diamonds and essence are not moved in, coal goes to the fuel slot). Kept.
2. Forge sides as in the original: any item, any slot, any face, so hoppers put essence in the input first and take the input out. Kept.
3. Forge fault: swapping a half-done diamond for iron never finished and burnt fuel for ever. Changed: progress above the new time goes to 0.
4. The special flag lost on breaking a cage: keep or fix? For the blocks part.
TOOLING: the parts splitter missed the TE*, TESR* and GUI* prefixes (list was only the three containers). The role's 'Read narrowly' hook seems to refuse any command containing the word Makefile, also in a grep -v of its output (inferred: the same commands passed without it). fleet-tickets CHECK=1 writes: it merged the parts into planning/mods/oxidized_shards.md and oxidized_shards.features.json, which I did not edit by hand.

## Resolution

### 2026-12-28T15:08:02Z · @conductor

Soul cage, soul forge and soul crystal block entities: outline, attributes and 15 tickets (1500k). Horizon cannot run a mob's spawn rules; replaced by our own table of the 1.4.7 rules.
