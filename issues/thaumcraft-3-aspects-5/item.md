---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-aspect-data-c
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects-2', '@thaumcraft-3-enchantments', '@thaumcraft-3-enchantments-2']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aspects of our own items

Write the entries of the mod's own items; phials and wisp essence follow their aspect component. Done: every line of the range is in the file and every id is in the registry. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~70k tokens.
Covers: aspects
Read first: spec Aspects of items
Java: Config:2036-2096
Files: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/own.json

## Comments

### 2026-12-28T03:36:51Z · @content-author

[content-author] done: item_aspects/own.json has all own-item entries of Config#initTags 2036-2096 (129 rows, 96 of them phials and wisp essence by aspect); check-mods still fails on a creative tab entry outside this ticket, and the phials' component form is my choice.
Files: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/own.json
COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 129 aspect rows.
CHECK: make check-mods MOD=thaumrust_3 FAIL, one error, not from own.json: creative_tab/thaumrust_3.json names thaumrust_3:empty_space, which has no item or block item yet. make contract-check OWNER=content-author FAIL: 192 problems, 187 of them '[missing]' blocks and items not authored yet, 4 multiblock 'build' problems and one 'sounds' scenario without an expect step; none names own.json. content-gen NAME=aspects wrote 0 files.
VERIFIED by script: valid JSON, every thaumrust_3 id is in the spec's registry tables, every aspect key is in aspect.rs (48 without unknown).
NOT RUN: no Rust test loads own.json with AspectTable::load, and no scenario was played (the items do not exist yet).
CHOSEN, please confirm: essentia_phial and wisp_essence match on minecraft:custom_data {aspect: "<key>"}, e.g. {aspect:"wind"}. The spec only says 'an aspect component'; this follows the custom_data form decided for research notes.
DETAILS: wisp essence of spirit is 5 spirit + 1 flux and of flux 5 flux + 1 spirit, as the original's add sums. Copper, tin, silver and lead clusters are 1 metal, from the any-damage nugget entry (Config:1855), which is outside the range but was not in vanilla_plain.json for them; quicksilver_drop already is there, and the tin, silver and lead nuggets rely on its c:nuggets/* tag row.
MISSING: none.

## Resolution

### 2026-12-28T03:36:51Z · @conductor

item_aspects/own.json has all own-item entries of Config#initTags 2036-2096 (129 rows, 96 of them phials and wisp essence by aspect); check-mods still fails on a creative tab entry outside this ticket
