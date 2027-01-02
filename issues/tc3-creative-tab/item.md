---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:content-author
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: creative tab names only what exists

`mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json` names items that are not defined yet (alumentum, iron_golem_guardian), so `make check-mods` fails for every ticket. Own that file only.
Take out every entry, and an icon, that no `horizon/item/` or `horizon/block/` file of the mod defines (a block with "item": false counts as not defined). If nothing valid is left, delete the file: `make content-gen` (fixed) writes it again as items are defined, and it-content tickets add theirs.
Done: `make check-mods MOD=thaumrust_3` passes, or names something other than the creative tab (say what in the report).

## Comments

### 2026-12-28T04:00:02Z · @content-author

[content-author] done: No edit needed: alumentum and iron_golem_guardian, the tab's only entries (alumentum is also the icon), now both have horizon/item files. make check-mods MOD=thaumrust_3 passes.
STATUS: done. COUNTS: 0 blocks, items, recipes, loot tables or lang keys authored by hand. CHECK: make check-mods MOD=thaumrust_3 pass (659 content files). The tab file reads the same before and after content-gen. frost_shard and golem_dart have item files but their contracts are projectile entities, so they stay out of the tab.
SIDE EFFECT outside this ticket's one file: the brief's `make content-gen MOD=thaumrust_3` has no NAMES, so it covers the whole mod. 573 generated files under mods/thaumrust_3/content had modification times within 15 minutes of my run: 99 blockstates, 99 block models, 88 item models, 187 items, 99 block loot tables and lang. I did not keep the first run's written count, so I cannot say that all of them came from my run rather than another agent's, nor whether any existing file was overwritten; the mod's content is untracked in git, so there is no diff to check. I left them in place; a second run wrote 0 and kept 579.
CONTRACT-CHECK: make contract-check MOD=thaumrust_3 OWNER=content-author FAILS with 191 problems. The 26 I saw are all '[missing] in the contract, not in the port'; the rest were not displayed. None were worked on here, as the ticket owns the tab file only.
MISSING: the horizon/block and horizon/item data files that content-gen lists under 'yours'.

## Resolution

### 2026-12-28T04:00:02Z · @conductor

No edit needed: alumentum and iron_golem_guardian, the tab's only entries (alumentum is also the icon), now both have horizon/item files. make check-mods MOD=thaumrust_3 passes.
