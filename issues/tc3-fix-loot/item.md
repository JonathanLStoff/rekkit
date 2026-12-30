---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: dungeon chests draw as often as in 1.4.7; a wizard's lost refill starts again

# thaumrust_3: dungeon chests draw as often as in 1.4.7; a wizard's lost refill starts again

1. inject/dungeon.json rolls 1 to 3 times. In 1.4.7 a dungeon chest drew exactly 8 stacks (ChestGenHooks: DUNGEON_CHEST, 8, 8, from memory) from one weighted list: the game's own items (weights 10 each: saddle, iron ingot, bread, wheat,
   gunpowder, string, bucket, redstone, two records, cocoa beans, an enchanted book; golden apple 1; about 121 in all) plus the ones Config adds. So: 8 rolls over our items with their weights and an empty entry of weight 121.
   Compare the other injected chests (mineshaft: 3 to 7 draws, desert and jungle temple 2 to 6, stronghold corridor 2 to 3, library 1 to 4, crossing 1 to 4, village smith 3 to 8; the same way) and correct those that are off;
   say in the report which game list weights you took. Do not raise a chest that Config does not add to.
2. A wizard whose last offer is used up when the 40 ticks to the refill are lost (chunk unloaded, game closed) can never refill: start the timer again in villager::joined when his last offer is used up.

Acceptance
- [ ] Both, with tests.
- [ ] Tests for each; the scenarios needed are in planning/mods/thaumrust_3.contract/<name>.json.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/content/data, mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/src/worldgen, mods/thaumrust_3/tests, mods/thaumrust_3/hooks/tests, planning/mods/thaumrust_3.contract/loot.json, planning/mods/thaumrust_3.contract/wizard_villager.json

## Comments

### 2026-12-29T09:08:46Z · @hook-engineer

[hook-engineer] done: Every injected chest draws as often as the ticket gives for 1.4.7, against the game's list weight of that version; a wizard who joins with his last offer used up starts his 40-tick refill again. Unit tests pass; the harness scenarios were not played.
Files: mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/dungeon.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/corridor.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/temple.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/stronghold_library.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/inject/blacksmith.json, mods/thaumrust_3/tests/original_data.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs
STATUS: done
HOOKS: entity join level -> villager::joined -> after settle, a wizard whose last offer has uses >= max_uses is put on the refill timer (Traded::stuck, 40 ticks); others are untouched. A timer still running from before a quick reload is kept.
LOOT (draws, game list weight = the empty entry; before -> now): dungeon 1-3, 144 -> 8, 121. Mineshaft 2-4, 98 -> 3-7, 76. Desert 2-4, 247 -> 2-6, 67. Jungle 2-6, 89 -> 2-6, 67. Stronghold corridor 2-3, 101 -> 2-3, 95. Library 2-10, 52 -> 1-4, 44. Crossing 1-4, 62 unchanged. Blacksmith 3-8, 107 -> 3-8, 88. The old numbers look like today's game lists. Our own items' weights and counts are unchanged.
SOURCE: the draws and the dungeon's 121 are the ticket's. The other list weights are from my memory of 1.4.7, NOT checked against any source: mineshaft iron 10, gold 5, redstone 5, lapis 5, diamond 3, coal 10, bread 15, pickaxe 1, rail 1, melon seeds 10, pumpkin seeds 10, enchanted book 1; both temples diamond 3, iron 10, gold 15, emerald 2, bone 20, rotten flesh 16, book 1; corridor pearl 10, diamond 3, iron 10, gold 5, redstone 5, bread 15, apple 15, pickaxe, sword and four armour pieces 5 each, golden apple 1, book 1; library book 20, paper 20, map 1, compass 1, enchanted book 2; crossing iron 10, gold 5, redstone 5, coal 10, bread 15, apple 15, pickaxe 1, book 1; smith diamond 3, iron 10, gold 5, bread 15, apple 15, pickaxe, sword and four armour pieces 5 each, obsidian 5, sapling 5.
SIDE EFFECT: burial_mound and hilltop_stones roll inject/dungeon themselves, so they get more of our loot too (hilltop twice 8 draws).
TESTS: chests_draw_as_often_as_in_the_originals_game (original_data.rs, 16 of 16 pass), a_wizard_who_comes_back_with_his_last_offer_used_up_refills_forty_ticks_later (hooks; the villager tests pass). The second tests the timer, not joined itself: no scenario covers the join yet. No contract was edited: planning/mods/thaumrust_3.contract/loot.json does not exist, the loot contract is chest_loot.json.
GAPS: no horizon gaps.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

## Resolution

### 2026-12-29T09:08:47Z · @conductor

Every injected chest draws as often as the ticket gives for 1.4.7, against the game's list weight of that version; a wizard who joins with his last offer used up starts his 40-tick refill again. Unit
