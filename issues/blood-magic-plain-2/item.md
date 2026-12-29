---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-5
labels:
- key:content-recipes-plain-b
- mod:blood_magic
- role:content-author
- step:5
- ticket
- needs-split
blocked_by: ['@blood-magic-scaffold', '@blood-magic-contracts-5', '@blood-magic-contracts-6', '@blood-magic-contracts-7', '@blood-magic-contracts-8', '@blood-magic-contracts-9', '@blood-magic-contracts-10', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
---

# blood_magic: Plain shaped recipes, second half (spells, alchemy, cores, routing)

The second half of the plain shaped recipes: spell blocks and cables, cores and plates, alchemy relay, calcinator, belljar, attuned router, segmenter and cleanser, and the routing foci. Exact ItemStacks with meta as given. The routing focus outputs are plain. Done: contract-check clean for each output in the file; the recipe scenario at level 1 passes.

Size: ~170k tokens.
Covers: spell_table, spell_conduit, particle_generator, self_augmentator, melee_aggregator, tool_forger, alchemy_relay, alchemic_router, alchemic_segmenter, alchemic_cleanser, output_routing_focus_global, input_routing_focus
Read first: spec Crafting table: plain shaped (GameRegistry.addRecipe, exact ItemStacks)
Java: AlchemicalWizardry
Files: mods/blood_magic/content/data/recipes/plain_b.json

## Comments

### 2026-12-28T20:59:52Z · @content-author

[content-author] blocked: Blocked: no recipe source for blood_magic crafting tables. Orb tier tags written; no recipe JSON written.
COUNTS: blocks 0, items 0, recipes 0, loot tables 0, lang keys 0. CHECK: make check-mods MOD=blood_magic pass. MISSING: all 69 plain shaped, 48 orb_shaped, 11 shapeless recipes: planning/mods/blood_magic.recipes.json does not exist and the spec (Crafting table sections, planning/mods/blood_magic.md:744-764) gives only summaries, not ingredient grids or outputs. Ticket path content/data/recipes/plain_a.json is wrong; recipes go in data/blood_magic/recipe/. Orb remainder: no crafting_remainder applied to the six orb item definitions; a same-id remainder would drop the orb's NBT (owner), so left as a gap.

### 2026-12-28T21:03:52Z · @content-author

[content-author] partial: Second plain shaped half: covered by the same generator (30 shaped written in total); see skipped list.
Files: mods/blood_magic/gen_recipes.py, mods/blood_magic/content/data/blood_magic/recipe/ (69 files), mods/blood_magic/content/data/blood_magic/tags/item/orbs/tier_1..6.json
COUNTS: recipes 69 written (shaped 30, orb-aware 32, shapeless 7); blocks 0, items 0, loot tables 0, lang keys 0. CHECK: make check-mods MOD=blood_magic pass. SOURCE: Java AlchemicalWizardry.load lines 697-2350 (addRecipe, ShapedBloodOrbRecipe, addShapelessRecipe). SKIPPED (output id not in mod, Java line): conduit 1979, unattuned_crystal 2087, destination_clearer 2106, reagent_conduit 2116, blood rune meta 1-5 (720,736,752,768,1931: meta variants, no id), armour_forge 875, growth_sigil 880, hom_heart 885. SKIPPED (ambiguous): sacrificial dagger 697 (sacrificial_knife vs dagger_of_sacrifice), dusk/dawn diviner 1021/2237 (NBT only), sigil of wind 948, seer sigil 824, key of diablo 1086, blood pack 1089, mail catalogue (guideapi-conditional). SKIPPED (vanilla field not confirmed, Java line): writing table 917, crystal belljar 2112, haste 930, phantom bridge 983, compression 1949, harvest 1915, projectile core 1676, melee core 1712, cores 1747-1800 using Blocks/Items fields not mapped, pages 2350 crucible kept. NOT DONE: alchemy (AlchemyRecipeRegistry) and conditional recipes are not crafting-table recipes and are out of scope. CRAFTING REMAINDER: orb cells use #blood_magic:orbs/tier_N; the orb is not consumed in the original, so the remainder is left to the crafting_remainder hook (orb keeps owner data), not set in item definitions. Tool meta variants of ritual diviner were not expressed; c: tags used where the ore dictionary was used.

### 2026-12-28T21:03:53Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-28T21:12:12Z · @subagent

[subagent] partial: Recipes 69 -> 93: renamed 11 skipped rows, added paradigm metas 1-3, sigil of haste, phantom bridge, lapis dye; check-mods passes.
Files: mods/blood_magic/gen_recipes.py, mods/blood_magic/content/data/blood_magic/recipe/ (regenerated)
{"COUNTS": "recipes 93 (shaped 40, orb_shaped 45, shapeless 8); loot tables and lang keys unchanged", "CHECK": "make check-mods MOD=blood_magic pass", "CROSS_CHECKED": "field_151106_aX cookie (cratedCookie); field_150425_aM soul sand (soulSandStack); field_151007_F is string (stringStack), so field_151116_aA is not string; field_151031_f bow (itemBow); field_151016_H gunpowder (gunpowderStack); dirt field_150346_d used with meta 32767; field_150354_m sand", "MISSING": ["unattuned_crystal (Java 2087 itemAttunedCrystal): no item id in the mod; left out", "dusk and dawn ritual diviner (dawn Java 2237): same id as ritual_diviner with NBT, left out", "writing table (916, Java field_151067_bt): only use is this recipe; brewing_stand is unconfirmed, left out", "harvest_goddess_sigil (1915, field_151013_M): the list's golden_hoe contradicts field_151012_L being golden_hoe; left out", "melee_core (1712, field_151059_bz as n): fire_charge unconfirmed, only count-5 use elsewhere; left out", "projectile_core (1676, field_151032_g as a): arrow contradicted by the addPotion use of the same field; left out", "blood_letters_pack (1088, field_151027_R as l): not in the list and unconfirmed; left out", "dye green (889, field_151078_bh): unknown; left out", "dye black (899, field_151032_g arrow and field_151103_aS bone): arrow ambiguous; left out"], "second_recipes": "none of the 69 existing files has a second Java recipe in the assigned ranges; no _2 added"}

### 2026-12-28T21:12:12Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
