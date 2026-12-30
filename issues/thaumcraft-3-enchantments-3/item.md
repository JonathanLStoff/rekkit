---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:o2-enchant-files
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-enchantments', '@thaumcraft-3-enchantments-2', '@thaumcraft-3-enchantments-4']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Enchantments: the six files

Write the six enchantments with the table's weight, levels and costs; the items and the exclusive sets are the tags of o2-enchant-tags. Slots: feet for haste, mainhand for the wand ones, any for repair. Haste carries a movement_speed attribute effect of +0.015 per level (added value); the other effects are code and stay empty. Done: the L2 enchantment scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: enchantments
Read first: spec Enchantment definitions
Java: EventHandler:243-249
Files: mods/thaumrust_3/content/data/thaumrust_3/enchantment/potency.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/frugal.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/charging.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/wandfortune.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/haste.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/repair.json

## Comments

### 2026-12-28T15:41:02Z · @content-author

[content-author] done: The six enchantment files are written with the table's weights, levels, costs, slots, item tags and exclusive sets; Haste adds 0.015 movement_speed per level. check-mods passes; no enchantment scenario has been played yet.
Files: mods/thaumrust_3/content/data/thaumrust_3/enchantment/potency.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/frugal.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/charging.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/wandfortune.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/haste.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/repair.json
STATUS: done
COUNTS: 6 enchantments; 0 blocks, items, recipes, loot tables; 0 lang keys added (the six names were already in en_us.json)
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author fails with 36 problems, none on enchantments: see the follow_ups. content-gen wrote nothing.
MISSING: none.
NOT PLAYED: the L2 enchantment scenarios were not run (step 8). No unit test was added or run for these files.
ASSUMPTION: neither the ticket, the spec nor the contract gives anvil_cost. I chose 2 for Frugal (weight 5) and 4 for the other five; it is not checked against 1.4.7's anvil.
Repair's exclusive set names Unbreaking only; the refusal in the other order depends on the engine checking both enchantments' sets.

## Resolution

### 2026-12-28T15:41:02Z · @conductor

The six enchantment files are written with the table's weights, levels, costs, slots, item tags and exclusive sets; Haste adds 0.015 movement_speed per level. check-mods passes; no enchantment scenari
