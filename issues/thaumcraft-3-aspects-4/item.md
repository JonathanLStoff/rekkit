---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-aspect-data-b
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects-2', '@thaumcraft-3-enchantments', '@thaumcraft-3-enchantments-2']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aspects of vanilla items: complex entries

Write the complex and derived entries, keeping the order of remove and add, and every potion as the water bottle. Done: every line of the range is in the file and every id exists in 26.4.1. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: aspects
Read first: spec Aspects of items
Java: Config:1967-2034
Files: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/vanilla_complex.json

## Comments

### 2026-12-28T03:37:13Z · @content-author

[content-author] done: vanilla_complex.json written: 57 rows for Config#initTags 1967-2034; all 58 vanilla ids exist in the 26.4.1 jar. make check-mods and contract-check still fail for the mod, on files of other tickets.
Files: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/vanilla_complex.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 57 aspect rows. CHECK: make check-mods MOD=thaumrust_3 FAIL, on creative_tab/thaumrust_3.json naming thaumrust_3:empty_space, which is not an item yet; it is the only error printed, and nothing was reported for vanilla_complex.json. make contract-check OWNER=content-author: 192 problems for the mod; none names aspects, one names glass_phial (item not in the port yet). content-gen NAME=aspects wrote 0 files. The scenarios were not run. Ids of the obfuscated names were matched against the contract's scenarios; every minecraft: id was looked up in the 26.4.1 client jar's assets/minecraft/items. CHOICES: (1) Potions: one plain row without components for minecraft:potion and minecraft:splash_potion, with the water bottle's amounts (1 water, 1 crystal) written out, because `from` looks up an item without components and the water bottle's row in vanilla_plain.json has one. It also covers potions without effects (awkward, mundane, thick), as the ticket says every potion; the Java loop registers only damages with effects, one per distinct effect list. Lingering potions are newer than 1.4.7 and have no row. What a potion's effects add (Swiftness: 2 magic, 3 motion) belongs to the look-up code, not this file. (2) Doors, buttons, plates, gates, trapdoors and boats: only the oak ones have a row; other woods are newer than 1.4.7 items and get aspects from recipes. MISSING: none.

## Resolution

### 2026-12-28T03:37:13Z · @conductor

vanilla_complex.json written: 57 rows for Config#initTags 1967-2034; all 58 vanilla ids exist in the 26.4.1 jar. make check-mods and contract-check still fail for the mod, on files of other tickets.
