---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-aspect-data-a
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects-2', '@thaumcraft-3-enchantments', '@thaumcraft-3-enchantments-2']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aspects of vanilla items: plain entries

Write the plain entries. Confirm each obfuscated id; one any-damage entry becomes the modern items or tag it covered. Done: every line of the range is in the file and every id exists in 26.4.1. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: aspects
Read first: spec Aspects of items
Java: Config:1844-1966
Files: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/vanilla_plain.json

## Comments

### 2026-12-28T03:34:47Z · @content-author

[content-author] done: vanilla_plain.json has every entry of Config:1844-1966 (105 rows, 131 vanilla ids, all in the 26.4.1 client jar).
Files: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/vanilla_plain.json
COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 105 aspect rows. CHECK: make check-mods pass; content-gen wrote 0 files; make contract-check OWNER=content-author exits 1 with 192 problems, none naming aspects or this file (the ones seen are blocks and items not in the port yet, and one sounds scenario). Not run: any scenario, or loading the file through table.rs. Compared by script with the contract's plain-entry scenarios: all vanilla amounts match except chain armour, where the contract has 3/6/5/2 armor more: that is ThaumcraftCraftingManager#getBonusTags (src/aspects/bonus.rs), not the table; and crafting_table, which has no entry in this line range. CHOICES: itemNugget any-damage (line 1855) is iron_nugget, copper_nugget, quicksilver_drop and the tags c:nuggets/tin, silver, lead (those nuggets are shared with other mods). Native clusters are left out: they are the same Java item, but the last plain entry for an item wins, so an entry here could override their own one from another file, by load order. Pumpkin is also carved_pumpkin (the 1.4.7 block had the face). The water bottle is minecraft:potion with potion minecraft:water. MISSING: none.

## Resolution

### 2026-12-28T03:34:47Z · @conductor

vanilla_plain.json has every entry of Config:1844-1966 (105 rows, 131 vanilla ids, all in the 26.4.1 client jar).
