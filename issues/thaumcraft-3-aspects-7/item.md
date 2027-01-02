---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-derive
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects-2', '@thaumcraft-3-recipe', '@thaumcraft-3-research-18', '@thaumcraft-3-research-19', '@thaumcraft-3-research-20']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Aspects from recipes: rules

Pure logic over a list of recipes given as output, count, ingredients (each a list of alternatives), kind, cost and own aspects, and a look-up of plain entries: the order of kinds, the choice in a kind, the rounding, the container item, loops and the limit of 100, and remembering results. Done: tests for every rule of the section pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~150k tokens.
Covers: derived_aspects
Read first: spec Aspects worked out from recipes, Aspects of items
Java: ThaumcraftCraftingManager:604-648, ThaumcraftCraftingManager:702-727, ThaumcraftCraftingManager:790-820, ThaumcraftCraftingManager:978-1002
Files: mods/thaumrust_3/src/aspects/derive.rs

## Comments

### 2026-12-28T05:39:06Z · @domain-builder-pro

[domain-builder-pro] done: Aspects worked out from recipes: aspects/derive.rs has the rules on top of AspectTable, with unit tests for each recipe rule; tests and clippy pass.
Files: mods/thaumrust_3/src/aspects/derive.rs
STATUS: done
FILES: mods/thaumrust_3/src/aspects/derive.rs
TEST: cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (325 unit tests); cargo clippy -q ... --all-targets -- -D warnings: pass. No contract scenario was played: nothing calls this code yet.
USE: build one Recipes from all recipes (kind, output, count, ingredients with their alternatives, cost, aspects) and keep it until recipes or table entries reload; it holds the remembered results. Per look-up, ItemAspects::new(&table, &recipes, &game).of(item), where game (trait Game) answers in_tag and container. ItemAspects implements table::Facts.
CHOICES: (1) As in the Java only a result is remembered; an item that gave nothing is worked out again at each look-up. (2) An arcane or crucible recipe that rounds to no aspects still wins over later kinds, as in the Java (its list is not null). (3) Recipes are found by output item id only, not by components; components of an ingredient only choose its table entry.
DEFERRED: the section's potion, filled jar and enchantment aspects, and the hover display that the contract notes also ask tests for: not in this ticket's text, and aspects/bonus.rs, not in this ticket's files, is still a stub. The Java also skips a crafting recipe with an Equivalent Exchange transmutation item in it (Utils#isEETransmutionItem, ThaumcraftCraftingManager:856,876,900,919,942,961); the spec does not mention it and the port does not do it.
CORE-NEEDS: none

## Resolution

### 2026-12-28T05:39:06Z · @conductor

Aspects worked out from recipes: aspects/derive.rs has the rules on top of AspectTable, with unit tests for each recipe rule; tests and clippy pass.
