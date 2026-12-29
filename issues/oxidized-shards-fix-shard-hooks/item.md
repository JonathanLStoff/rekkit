---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-4
labels:
- ticket
- step:4
- mod:oxidized_shards
- role:hook-engineer
blocked_by: ['@oxidized-shards-fix-cage-rules']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: parity corrections, shards and forge in the game

Corrections from the parity check, shards in the game. Spec: "Soul shard" (combining), "Soul collection", "Settings".

1. Two soul shards combine in an anvil, as in the original (planning/classic-bug-policy.md 17): take out `anvil_update` in hooks/src/shard.rs and its call in lib.rs, so that vanilla's own rule applies (both souls and 122 more, at most 1024, the left one's mob). Check that nothing else stops it. Crafting grid and grindstone stay refused.
2. hooks/src/collection.rs: a mob killed by `minecraft:player_explosion` gives no soul (in 1.4.7 an explosion's damage names nobody).
3. hooks/src/forge.rs: the block's lit state follows the forge's corrected rule in src/forge.rs (no dark tick when the fuel ends in the tick that finishes a smelt and new fuel follows).
4. One default of 200 for between_Tiers, not two. A unit test from a config text with another value to the souls a shard gains from a spawner: now a port that ignored the file would pass.

Files: mods/oxidized_shards/hooks/src/{shard,lib,collection,forge,settings}.rs
Done when: make agent-gate MOD=oxidized_shards passes. Playing it is step 8, that does not make this ticket partial.

## Comments

### 2026-12-28T19:43:34Z · @conductor

Compile and test the hooks crate with make hooks-cargo MOD=oxidized_shards CMD=test (horizon/ is in the main checkout; plain cargo cannot find it). Java: DIR=D:/Programming/rekkit/assets/decompiled/soulshards.

### 2026-12-28T19:53:38Z · @hook-engineer

[hook-engineer] done: Shards combine in an anvil by vanilla's rule, explosions give no soul, the forge's front follows the forge's lit rule (it already did; now tested), and between_Tiers has one default and a test from config text to souls. Not played.
Files: mods/oxidized_shards/hooks/src/shard.rs, mods/oxidized_shards/hooks/src/lib.rs, mods/oxidized_shards/hooks/src/collection.rs, mods/oxidized_shards/hooks/src/forge.rs, mods/oxidized_shards/hooks/src/settings.rs
STATUS: done
HOOKS:
- anvil_update: removed from shard.rs and lib.rs. Horizon documents that the anvil's combining keeps vanilla's test and does not ask is_combine_repairable; the item has max_damage 1024. No other hook of ours touches the anvil. That two shards really combine (souls of both + 122, left mob kept) is read from the docs, not played: check it in step 8. ItemPart is_combine_repairable and can_grindstone_repair still answer false.
- living_death -> collection: a kill by minecraft:player_explosion gives no soul. minecraft:explosion is left out too, beyond the ticket's text: the spec says 'whoever lit it', and it only matters if the engine names a causing player with that type.
- SoulForge block_entity_tick: no behaviour change was needed, the hook already set lit from Forge::is_lit(), which carries the corrected rule. Moved into advance(), with a test that saves and loads the forge between ticks: always lit over two essences, dark from tick 1602 with one.
- config_loading / config_reloading -> settings::load(mod_id, text). The new file's text is made from DEFAULT, so 200 is written once. The test goes from config text through load to the souls after a spawner (37, 0, a bad value, another mod's config); it does not cover the hand and spawner host calls in absorb().
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make hooks-cargo MOD=oxidized_shards CMD=test 55 passed

## Resolution

### 2026-12-28T19:53:38Z · @conductor

Shards combine in an anvil by vanilla's rule, explosions give no soul, the forge's front follows the forge's lit rule (it already did; now tested), and between_Tiers has one default and a test from co
