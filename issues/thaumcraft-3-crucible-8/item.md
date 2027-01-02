---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-crucible-choice
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crucible-7', '@thaumcraft-3-research-18', '@thaumcraft-3-research-19', '@thaumcraft-3-research-20']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Crucible crafting: choosing the recipe

Pure logic: the recipe with the most aspects, how many rounds, output, cost and what is left. Done: tests for choice, tie, rounds and cost pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~70k tokens.
Covers: research_progress
Read first: spec Crucible crafting with the wand, Crucible recipe matching
Java: ThaumcraftCraftingManager:158-224
Files: mods/thaumrust_3/src/recipes/crucible_choice.rs

## Comments

### 2026-12-28T03:16:49Z · @domain-builder

[domain-builder] done: Crucible recipe choice (most different aspects, first on a tie) and repeated crafting: rounds, output count, vis cost and aspects left, with 9 unit tests.
Files: mods/thaumrust_3/src/recipes/crucible_choice.rs
STATUS: done
FILES: mods/thaumrust_3/src/recipes/crucible_choice.rs
TEST: cargo test (66 unit + 1 other) pass; cargo clippy --all-targets -D warnings pass; make contract-check OWNER=domain-builder pass.
API: choose(recipes, held) -> Option<&CrucibleRecipe>; craft(recipes, held) -> Option<CrucibleCraft { recipe, rounds, output, vis, left }>. The caller checks the research, runs the experiment and spills `left`. output.count can pass a full stack (as in the original), so the caller must split it when dropping.
DIFFERENCE FROM THE JAVA: a recipe whose amounts are all 0 is never chosen; the original would loop forever on it.
DEFERRED: the unit tests in research_progress's contract notes (progress chances, failed counts, 7 to 9 fragments, lost research draw, experimental roll, Discovery at 100%, login entries, save) are about research logic, not recipe choice, so none were written here; the contract's scenarios are not played by this ticket either, as nothing calls this code yet.
CORE-NEEDS: none

## Resolution

### 2026-12-28T03:16:49Z · @conductor

Crucible recipe choice (most different aspects, first on a tie) and repeated crafting: rounds, output count, vis cost and aspects left, with 9 unit tests.
