---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-5
labels:
- key:content-recipes-sigils
- mod:blood_magic
- role:content-author
- step:5
- ticket
- needs-split
blocked_by: ['@blood-magic-scaffold', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Crafting recipes: sigils, bound tools, lava crystal, key, teleposer and foci

Write the sigil, bound tool, lava crystal, key, teleposer and focus recipes from the plain and orb-aware tables in the spec (the machine-readable copy is recipes.json next to the spec). Exact ItemStacks keep their meta; orb cells take any orb of at least the level given. Orb-aware recipes match mirrored unless the entry says otherwise. Done: every recipe in the file has a contract-check hit for its output; the recipe scenario at level 1 passes.

Size: ~120k tokens.
Covers: sigil_of_holding, lava_crystal, teleposer, teleposition_focus, enhanced_teleposition_focus, reinforced_teleposition_focus, demonic_teleposition_focus, bound_pickaxe, bound_axe, bound_shovel
Read first: spec Crafting table: plain shaped (GameRegistry.addRecipe, exact ItemStacks), Crafting table: orb-aware shaped (ShapedBloodOrbRecipe)
Java: AlchemicalWizardry
Files: mods/blood_magic/content/data/recipes/sigils.json

## Comments

### 2026-12-28T20:59:46Z · @content-author

[content-author] blocked: Blocked: no recipe source for blood_magic crafting tables. Orb tier tags written; no recipe JSON written.
COUNTS: blocks 0, items 0, recipes 0, loot tables 0, lang keys 0. CHECK: make check-mods MOD=blood_magic pass. MISSING: all 69 plain shaped, 48 orb_shaped, 11 shapeless recipes: planning/mods/blood_magic.recipes.json does not exist and the spec (Crafting table sections, planning/mods/blood_magic.md:744-764) gives only summaries, not ingredient grids or outputs. Ticket path content/data/recipes/plain_a.json is wrong; recipes go in data/blood_magic/recipe/. Orb remainder: no crafting_remainder applied to the six orb item definitions; a same-id remainder would drop the orb's NBT (owner), so left as a gap.

### 2026-12-28T21:03:45Z · @content-author

[content-author] partial: Crafting-table recipes: shared generator, 69 written across shaped, orb-aware and shapeless; see skipped list.
Files: mods/blood_magic/gen_recipes.py, mods/blood_magic/content/data/blood_magic/recipe/ (69 files), mods/blood_magic/content/data/blood_magic/tags/item/orbs/tier_1..6.json
COUNTS: recipes 69 written (shaped 30, orb-aware 32, shapeless 7); blocks 0, items 0, loot tables 0, lang keys 0. CHECK: make check-mods MOD=blood_magic pass. SOURCE: Java AlchemicalWizardry.load lines 697-2350 (addRecipe, ShapedBloodOrbRecipe, addShapelessRecipe). SKIPPED (output id not in mod, Java line): conduit 1979, unattuned_crystal 2087, destination_clearer 2106, reagent_conduit 2116, blood rune meta 1-5 (720,736,752,768,1931: meta variants, no id), armour_forge 875, growth_sigil 880, hom_heart 885. SKIPPED (ambiguous): sacrificial dagger 697 (sacrificial_knife vs dagger_of_sacrifice), dusk/dawn diviner 1021/2237 (NBT only), sigil of wind 948, seer sigil 824, key of diablo 1086, blood pack 1089, mail catalogue (guideapi-conditional). SKIPPED (vanilla field not confirmed, Java line): writing table 917, crystal belljar 2112, haste 930, phantom bridge 983, compression 1949, harvest 1915, projectile core 1676, melee core 1712, cores 1747-1800 using Blocks/Items fields not mapped, pages 2350 crucible kept. NOT DONE: alchemy (AlchemyRecipeRegistry) and conditional recipes are not crafting-table recipes and are out of scope. CRAFTING REMAINDER: orb cells use #blood_magic:orbs/tier_N; the orb is not consumed in the original, so the remainder is left to the crafting_remainder hook (orb keeps owner data), not set in item definitions. Tool meta variants of ritual diviner were not expressed; c: tags used where the ore dictionary was used.

### 2026-12-28T21:03:45Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
