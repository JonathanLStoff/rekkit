---
created: 2026-12-28
updated: 2026-12-29
type: task
status: open
priority: normal
epic: blood-magic-5
labels:
- key:content-recipes-plain-a
- mod:blood_magic
- role:content-author
- step:5
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-contracts', '@blood-magic-contracts-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
---

# blood_magic: Plain shaped recipes, first half (altar, rituals, blood items)

The first half of the 69 plain shaped recipes, the altar, ritual and blood-material entries: exact ItemStacks with the meta given (32767 is any meta). Recipes register by item id only, so they do not wait for the item builds. Shards, orb_of_testing and ethereal_slate are altar-lane outputs. Done: contract-check clean for each output in the file; the recipe scenario at level 1 passes.

Size: ~170k tokens.
Covers: blood_altar, bloodstone_brick, large_bloodstone_brick, ritual_diviner, ritual_dismantler, alchemic_chemistry_set, crystal_belljar, alchemic_calcinator, crystal_cluster
Read first: spec Crafting table: plain shaped (GameRegistry.addRecipe, exact ItemStacks)
Java: AlchemicalWizardry
Files: mods/blood_magic/content/data/recipes/plain_a.json

## Comments

### 2026-12-28T20:59:54Z · @content-author

[content-author] blocked: Blocked: no recipe source for blood_magic crafting tables. Orb tier tags written; no recipe JSON written.
COUNTS: blocks 0, items 0, recipes 0, loot tables 0, lang keys 0. CHECK: make check-mods MOD=blood_magic pass. MISSING: all 69 plain shaped, 48 orb_shaped, 11 shapeless recipes: planning/mods/blood_magic.recipes.json does not exist and the spec (Crafting table sections, planning/mods/blood_magic.md:744-764) gives only summaries, not ingredient grids or outputs. Ticket path content/data/recipes/plain_a.json is wrong; recipes go in data/blood_magic/recipe/. Orb remainder: no crafting_remainder applied to the six orb item definitions; a same-id remainder would drop the orb's NBT (owner), so left as a gap.

### 2026-12-28T20:59:55Z · @content-author

[content-author] blocked: Blocked: no recipe source for blood_magic crafting tables. Orb tier tags written; no recipe JSON written.
COUNTS: blocks 0, items 0, recipes 0, loot tables 0, lang keys 0. CHECK: make check-mods MOD=blood_magic pass. MISSING: all 69 plain shaped, 48 orb_shaped, 11 shapeless recipes: planning/mods/blood_magic.recipes.json does not exist and the spec (Crafting table sections, planning/mods/blood_magic.md:744-764) gives only summaries, not ingredient grids or outputs. Ticket path content/data/recipes/plain_a.json is wrong; recipes go in data/blood_magic/recipe/. Orb remainder: no crafting_remainder applied to the six orb item definitions; a same-id remainder would drop the orb's NBT (owner), so left as a gap.

### 2026-12-29T18:50:12Z · @orchestrator

Unblocked: copied planning/mods/blood_magic.parts/recipes.json to planning/mods/blood_magic.recipes.json (50 KB, all 69 plain shaped, 48 orb_shaped, and 11 shapeless recipes). Output recipes under mods/blood_magic/content/data/blood_magic/recipe/.
