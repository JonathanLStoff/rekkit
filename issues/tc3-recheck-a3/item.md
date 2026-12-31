---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: recheck: every recipe and its cost, the arcane worktable

# thaumrust_3: recheck: every recipe and its cost, the arcane worktable

A review only: change no file of the port. Write each finding to target/fleet/progress/<this ticket>.md when you make it. One context holds about ten classes: compare those a player meets first.

Recheck mode, over one part of the finished port (not a diff). Everything here has unit tests and has passed its contract scenarios in the

game, so do not repeat those: look for what a scenario would not notice. For each feature in the area take the original's method

(`make java-outline CLASS=`, `java-show MEMBER=`; never whole classes) and hold our Rust beside it, line by line for constants, order,

conditions and random ranges. Known kinds of fault found late in this port:

- something right on the server but wrong on the player's screen (a client's copy that moves, turns or is lit differently; an old picture name);

- an effect across dimensions or in unloaded chunks;

- a value lost on /summon or on a save and reload;

- behaviour nobody wrote a scenario for: other mobs than the player using it, dispensers, creative mode, survival costs, sounds, particles, tooltips,

  config options, what happens when a block is replaced or its chunk unloads.



Left out by the person's decision, not findings: Flying Carpet, Rod of the Nine Hells, own art. Deferred features are named in the spec.

Never report a difference you did not see in both sources: give both places (Java method:line, our file:line), what a player would notice, and how sure

you are. Report at most the 15 that matter most; rank them.



Area: Every recipe registered in Config (crafting, arcane with its vis, crucible, infusion, smelting, infernal furnace bonus) against mods/thaumrust_3/content/data/thaumrust_3/recipe and mods/thaumrust_3/src/recipes: ingredients, counts, vis, aspects, required research; the arcane worktable (tile, container, wand slot, discounts). A script that lists both sides is fine (keep it in tmp/).

Acceptance
- [ ] The report lists what was compared and what was not.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T08:06:32Z · @test-smith

[test-smith] partial: Recipes and the arcane worktable compared with the Java: 2 findings, both about other mods' metals. The three checks were not run (context limit).
STATUS: partial
TESTS: 0 added; cargo test NOT run
E2E: e2e-gen and the dry run NOT run
No file of the port was changed. The listing script is tmp/tc3_a3_list.py.

COMPARED, by reading both sides:
- Every recipe file (crafting, arcane, infusion, crucible, smelting) against Config:609-613, 800-1841 and the cluster smelting in 2822-3097: ingredients, counts, vis, aspects, research and recipe keys, order. No wrong value seen.
- Warded stone, marker and candle colours against the dye or wool of their recipe (BlockWardedItem:6-11, BlockMarkerItem:4-9).
- Smelting bonus: table, dust exclusion and roll (ThaumcraftApi:49-63, TileArcaneFurnace:212-252).
- Arcane worktable: TileMagicWorkbench, TileArcaneWorkbench, ContainerArcaneWorkbench, SlotCraftingArcaneWorkbench, SlotWorkbenchWand, GuiArcaneWorkbench, WandManager:13-88 (discounts 5/2/2/1, capped at 50), shaped and shapeless arcane matching, a wand used on a table (ItemWandCasting:137-148).
- Crucible: choice of recipe, rounds and cost (ThaumcraftCraftingManager:138-224).

LOOKED WRONG BUT IS RIGHT (do not file again):
- Clusters give 2.0 xp for the Java's 1.0: the Java's is per item and two come out.
- The meat nugget bonuses are registered with a count of 1, but addSmeltingBonus:50 sets every count to 0.

NOT COMPARED OR NOT CHECKED:
- Finding 1: that the metal's research still shows was taken from the comment at smelting_bonus.rs:20-21; the callers of metal_found were not read. Nothing was tried in the game.
- ResearchManager#isCrucibleCreationSuccessful against hooks/src/glue/crucible_wand.rs (only our side was read).
- The ingredient and result parser, src/recipes/book.rs from line 395; infusion matching (src/recipes/infusion.rs) and the infusion altar.
- The fake and structure recipes of the book pages (craftingRecipesForResearch).
- The worktable's block model and the wand drawn on it: the Java renderer was read, ours was not.
- Whether the original's smelting xp also changes vanilla ingots and charcoal: vanilla's code was not at hand.

LEFT: run the three checks of the brief, then the list above.
UNTESTED: not assessed; this was a review.

### 2026-12-29T08:09:05Z · @test-smith

[test-smith] done: Recipes, costs and the arcane worktable compared with the Java: 2 findings, both about other mods' metals; no wrong ingredient, count, vis, aspect or research key seen. The three checks pass.
STATUS: done
TESTS: 0 added (review only); cargo test passes (1050 unit tests plus the test files; 1 test is marked ignored)
E2E: e2e-gen adds nothing new; dry-run pass
No file of the port was changed. The listing script is tmp/tc3_a3_list.py. Everything is from reading both sources; nothing was tried in the game.

FINDINGS, ranked (details in the follow_ups)
1. A metal with an ingot but no nugget tag gets its research but no crucible recipe and no furnace bonus. In this repo: tin, with inrustrialcraft_2 as the only metal mod. Sure of both sources and of the data files.
2. Tin, silver and lead cluster smelting is registered twice, by two rules. Sure of the duplicate, not of what a player sees.

COMPARED
By the earlier agent (from its notes, not repeated by me):
- Every recipe file (crafting, arcane, infusion, crucible, smelting) against Config:609-613, 800-1841 and the cluster smelting in 2822-3097: ingredients, counts, vis, aspects, research and recipe keys, order.
- Warded stone, marker and candle colours against the dye or wool of their recipe.
- Smelting bonus: table, dust exclusion, roll.
- Arcane worktable: tile, container, output slot, wand slot, screen, discounts, shaped and shapeless arcane matching, a wand used on a table.
- Crucible: choice of recipe, rounds and cost.
By me:
- The crucible's research roll: ResearchManager:14-64, 210-231, 358-404 and ThaumcraftCraftingManager:138-156, 190-224 against hooks/src/glue/crucible_wand.rs, src/research/notes.rs:293-361, src/research/known.rs:23-43, hooks/src/glue/items/research_items.rs:192-252: same.
- TileCrucible#ejectItem:219-238 against hooks/src/glue/blocks/crucible.rs:86-98: same stack splitting; the item's motion is in spawn_rising_magic_item, which was not read.
- Infusion matching, shaped, shapeless and with NBT (the three matches methods and findMatchingInfusionRecipe:290-320) against src/recipes/grid.rs and infusion.rs: same. The Java's private checkMatch was not read.
- The recipe file parser, src/recipes/book.rs:145-554: read, no fault seen.
- That a metal's research shows by its ingot tag alone: hooks/src/glue/research.rs:55-60, src/research/entries_a.rs:118.

LOOKED WRONG BUT IS RIGHT (do not file again)
- Clusters give 2.0 xp for the Java's 1.0: the Java's is per item and two come out.
- The meat nugget bonuses are registered with a count of 1, but addSmeltingBonus:50 sets every count to 0.

NOT COMPARED
- The infusion altar itself (tile, container, slot, screen, taking aspects): only its recipe matching.
- The recipes drawn on the book's pages (craftingRecipesForResearch, structures).
- The worktable's block model and the wand drawn on it: only the Java renderer was read.
- Whether the original's smelting xp also changes vanilla ingots and charcoal: vanilla's code was not at hand.

UNTESTED: not assessed; this was a review.

## Resolution

### 2026-12-29T08:09:05Z · @conductor

Recipes, costs and the arcane worktable compared with the Java: 2 findings, both about other mods' metals; no wrong ingredient, count, vis, aspect or research key seen. The three checks pass.
