---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-recipe-crucible
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-22', '@thaumcraft-3-arcane-23', '@thaumcraft-3-aspects']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Crucible recipes: matching

The recipe form, the match and taking its aspects. Done: tests for enough, exact, too little and what is left pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~40k tokens.
Covers: crucible_alchemy
Read first: spec Crucible recipe matching
Java: RecipeCrucible:13-54
Files: mods/thaumrust_3/src/recipes/crucible.rs

## Comments

### 2026-12-28T03:15:15Z · @domain-builder

[domain-builder] done: CrucibleRecipe: the recipe form, matching held aspects, and taking exactly the recipe's aspects.
Files: mods/thaumrust_3/src/recipes/crucible.rs
STATUS: done
FILES: mods/thaumrust_3/src/recipes/crucible.rs
TEST: cargo test pass (35 + 1, 4 of them new: enough, exact, too little, own key); cargo clippy -D warnings pass; make contract-check OWNER=domain-builder pass; cargo fmt --check clean for the file.
API: CrucibleRecipe::new(research, output, aspects, vis), with_key(key), matches(&held) -> bool, remove_matching(&held) -> Option<AspectList> (None when there is too little; held is not changed). Neither method checks the research or the vis: the caller must.
DEFERRED: outside this ticket: choosing between several matches (getCrucibleOutput), the recipe list, and the crucible block using this. The 6 contract scenarios were not played in the game; only the matching and taking logic is unit-tested.
CORE-NEEDS: none

## Resolution

### 2026-12-28T03:15:15Z · @conductor

CrucibleRecipe: the recipe form, matching held aspects, and taking exactly the recipe's aspects.
