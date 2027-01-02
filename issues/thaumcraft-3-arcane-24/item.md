---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-recipe-match
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-22', '@thaumcraft-3-arcane-23', '@thaumcraft-3-aspects']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Arcane and infusion recipes: matching

The recipe forms and one shared grid matcher; the player's finished research comes in as a function. Done: tests for offset, mirror, any damage, NBT, left-over ingredients, missing research and the NBT kind pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: arcane_crafting, infusion_crafting
Read first: spec Arcane and infusion recipe matching
Java: ShapedArcaneCraftingRecipes:30-94, ShapelessArcaneCraftingRecipes#matches, ShapelessInfusionCraftingWithNBTRecipes#matches
Files: mods/thaumrust_3/src/recipes/arcane.rs, mods/thaumrust_3/src/recipes/infusion.rs, mods/thaumrust_3/src/recipes/grid.rs

## Comments

### 2026-12-28T03:14:15Z · @domain-builder

[domain-builder] done: Arcane and infusion recipe forms with one shared 3x3 grid matcher; finished research comes in as a function. Matching logic only: nothing calls it in the game yet.
Files: mods/thaumrust_3/src/recipes/grid.rs, mods/thaumrust_3/src/recipes/arcane.rs, mods/thaumrust_3/src/recipes/infusion.rs
STATUS: done
TEST: cargo test pass (31 unit + 1 integration); cargo clippy -D warnings pass; make contract-check OWNER=domain-builder pass. The game scenarios were not played: they need the loaded recipes and the worktable/altar.
USE: ArcaneRecipe::matches(&CraftGrid, is_complete) and InfusionRecipe::matches(&CraftGrid, is_complete). CraftGrid.cells is row by row. Neither checks vis or aspects; the caller does.
TAGS: GridItem and Ingredient hold tags as name -> text with the type suffix (1b is not 1). The engine glue must write a given value the same way every time, compounds included.
AS IN THE ORIGINAL: shapeless takes the first ingredient that fits with no second try, so an any-damage ingredient listed before a strict one can fail a grid that could be made; the NBT kind ignores the ingredients' own tags.
DIFFERENCE: ShapedArcaneCraftingRecipes:84 throws a null pointer when the input has NBT but lacks the wanted tag; here that is no match.
DEFERRED: getCraftingRecipeKey and craftingRecipesForResearch (same spec section): they look over all loaded recipes, which is recipes/book.rs, not a file of this ticket.
CORE-NEEDS: named NBT tags of a stack, see follow_ups.

## Resolution

### 2026-12-28T03:14:17Z · @conductor

Arcane and infusion recipe forms with one shared 3x3 grid matcher; finished research comes in as a function. Matching logic only: nothing calls it in the game yet.
