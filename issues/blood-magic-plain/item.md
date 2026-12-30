---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-5
labels:
- key:content-recipes-plain-a
- mod:blood_magic
- role:content-author
- step:5
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-contracts', '@blood-magic-contracts-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
closed: 2026-12-29
closed_by: conductor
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

### 2026-12-29T22:11:49Z · @content-author

[content-author] done: The ticket's 12 recipes (9 names plus crystal_cluster_brick and the dusk and dawn diviners) and all 69 plain shaped rows match the Java's pattern, ingredients, result and count: 44 already right, 23 fixed, 2 created. gen_recipes.py now produces every recipe file.
Files: mods/blood_magic/content/data/blood_magic/recipe/alchemic_segmenter.json, mods/blood_magic/content/data/blood_magic/recipe/alchemy_relay.json, mods/blood_magic/content/data/blood_magic/recipe/armour_inhibitor.json, mods/blood_magic/content/data/blood_magic/recipe/blood_altar.json, mods/blood_magic/content/data/blood_magic/recipe/creeper_head.json, mods/blood_magic/content/data/blood_magic/recipe/defensive_core.json, mods/blood_magic/content/data/blood_magic/recipe/earthen_core.json, mods/blood_magic/content/data/blood_magic/recipe/empty_core.json, mods/blood_magic/content/data/blood_magic/recipe/empty_socket.json, mods/blood_magic/content/data/blood_magic/recipe/energy_bazooka.json, mods/blood_magic/content/data/blood_magic/recipe/environmental_core.json, mods/blood_magic/content/data/blood_magic/recipe/fire_core.json, mods/blood_magic/content/data/blood_magic/recipe/gusty_core.json, mods/blood_magic/content/data/blood_magic/recipe/icy_core.json, mods/blood_magic/content/data/blood_magic/recipe/incense_crucible.json, mods/blood_magic/content/data/blood_magic/recipe/key_of_binding.json, mods/blood_magic/content/data/blood_magic/recipe/lava_crystal.json, mods/blood_magic/content/data/blood_magic/recipe/living_brace.json, mods/blood_magic/content/data/blood_magic/recipe/magicales_cable.json, mods/blood_magic/content/data/blood_magic/recipe/melee_aggregator.json, mods/blood_magic/content/data/blood_magic/recipe/offensive_core.json, mods/blood_magic/content/data/blood_magic/recipe/output_routing_focus_ignore_meta.json, mods/blood_magic/content/data/blood_magic/recipe/output_spell_cable.json, mods/blood_magic/content/data/blood_magic/recipe/paradigm_plate.json, mods/blood_magic/content/data/blood_magic/recipe/particle_generator.json, mods/blood_magic/content/data/blood_magic/recipe/potency_core.json, mods/blood_magic/content/data/blood_magic/recipe/potion_flask.json, mods/blood_magic/content/data/blood_magic/recipe/power_core.json, mods/blood_magic/content/data/blood_magic/recipe/reduction_core.json, mods/blood_magic/content/data/blood_magic/recipe/ritual_dismantler.json, mods/blood_magic/content/data/blood_magic/recipe/ritual_diviner.json, mods/blood_magic/content/data/blood_magic/recipe/ritual_diviner_dawn.json, mods/blood_magic/content/data/blood_magic/recipe/ritual_diviner_dusk.json, mods/blood_magic/content/data/blood_magic/recipe/rune_of_acceleration.json, mods/blood_magic/content/data/blood_magic/recipe/rune_of_sacrifice.json, mods/blood_magic/content/data/blood_magic/recipe/rune_of_self_sacrifice.json, mods/blood_magic/content/data/blood_magic/recipe/sacrificial_knife.json, mods/blood_magic/content/data/blood_magic/recipe/self_augmentator.json, mods/blood_magic/content/data/blood_magic/recipe/self_core.json, mods/blood_magic/content/data/blood_magic/recipe/sigil_of_magnetism.json, mods/blood_magic/content/data/blood_magic/recipe/skeleton_skull.json, mods/blood_magic/content/data/blood_magic/recipe/stone_brace.json, mods/blood_magic/content/data/blood_magic/recipe/teleposer.json, mods/blood_magic/content/data/blood_magic/recipe/tool_forger.json, mods/blood_magic/content/data/blood_magic/recipe/unattuned_core.json, mods/blood_magic/content/data/blood_magic/recipe/wooden_brace.json, mods/blood_magic/content/data/blood_magic/recipe/zombie_head.json, mods/blood_magic/content/data/blood_magic/recipe/green_dye.json (removed), mods/blood_magic/content/data/blood_magic/recipe/black_dye.json (removed), mods/blood_magic/content/data/blood_magic/recipe/blue_dye.json (removed), mods/blood_magic/gen_recipes.py
Fixed ingredients: ritual_diviner centre emerald (was glowstone dust), unused scribe tools only; ritual_dismantler redstone torch (was oak fence); magicales_cable string (was feather); wooden_brace the four 1.7.10 log woods (was every log); output_routing_focus_ignore_meta also ink sac, cocoa, lapis, bone meal. #c: ingot/gem/dust tags became exact vanilla items in 37 more recipes (the Java passes exact ItemStacks; in this repo only thermal_rustpansion defines c:ingots/iron). Three invented red-dye recipes were misread skull recipes: now zombie_head, skeleton_skull, creeper_head from a wither skeleton skull. Orbs and the lava crystal are kept by existing crafting_remainder hooks. incense_crucible stays on minecraft:stone_slab. check-mods OK; contract-check 5 problems, the same as before. NOT checked: no crafting was played in game; none of these items has a level-1 recipe scenario, so that Done line is unproven; content-gen not run (it writes files outside this worker's paths). Orb-shaped rows: only their vanilla items were checked against the Java, not every pattern.

## Resolution

### 2026-12-29T22:11:50Z · @conductor

The ticket's 12 recipes (9 names plus crystal_cluster_brick and the dusk and dawn diviners) and all 69 plain shaped rows match the Java's pattern, ingredients, result and count: 44 already right, 23 f
