---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-metal-nuggets
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-tin', '@thaumcraft-3-tin-2', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Tin, silver and lead nuggets: use the other mods' items

No items of our own: tin and silver nuggets are rustpower_2's, lead thermal_expansion's (outline: shared_with). Tags that point at c:nuggets/<metal> for the recipes, empty and harmless without those mods. Done: make contract-check is clean for these ids. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~50k tokens.
Covers: tin_nugget, silver_nugget, lead_nugget
Read first: spec Nuggets, clusters and food
Java: Config:1823-1840
Files: mods/thaumrust_3/content/data/thaumrust_3/tags/item/tin_nuggets.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/silver_nuggets.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/lead_nuggets.json

## Comments

### 2026-12-28T04:09:56Z · @content-author

[content-author] done: Three item tags (tin_nuggets, silver_nuggets, lead_nuggets) point at c:nuggets/<metal> as optional entries; no nugget items of our own were added.
Files: mods/thaumrust_3/content/data/thaumrust_3/tags/item/tin_nuggets.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/silver_nuggets.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/lead_nuggets.json
COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys, 3 item tags. CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check (VERBOSE=1, all roles) lists nothing for tin_nugget, silver_nugget or lead_nugget; for the whole mod it still fails with 191 content-author problems, all on other ids (the ones shown are mostly blocks not in the port yet). MISSING: the horizon/item/<name>.json files content-gen lists as mine were deliberately not written, because the ticket says these items belong to rustpower_2 and thermal_expansion. The entries use "required": false, which horizon-world's tag_layers.rs reads; no other mod's item tag here uses it, and it was not tried in a running game. c:nuggets/silver and c:nuggets/tin each hold both rustpower_2's and thermal_expansion's nugget when both mods are loaded. The 12 crucible scenarios were not played (step 8).

## Resolution

### 2026-12-28T04:09:56Z · @conductor

Three item tags (tin_nuggets, silver_nuggets, lead_nuggets) point at c:nuggets/<metal> as optional entries; no nugget items of our own were added.
