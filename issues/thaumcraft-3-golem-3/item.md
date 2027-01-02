---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-supply
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-config', '@thaumcraft-3-golem-2', '@thaumcraft-3-markers-10']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem item logic: what is missing, what goes where

Pure functions over slot lists, using rekkit_core stacks: what a container lacks against a filter, honouring the toggle; which filtered stack goes to which marker colour. Done: unit tests for a short, exact and full container, a double chest given as one list, and per-slot colours. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: wood_golem, clay_golem, advanced_clay_golem, stone_golem, advanced_stone_golem, tallow_golem
Read first: spec Clay golem entity, Advanced clay golem entity, Stone golem entity, Advanced stone golem entity
Java: EntityGolemClay#getMissingItems, EntityGolemTallow#getMissingItems
Files: mods/thaumrust_3/src/golems/mod.rs, mods/thaumrust_3/src/golems/supply.rs

## Comments

### 2026-12-28T07:30:58Z · @domain-builder

[domain-builder] done: golems/supply.rs: what a container lacks against a filter (with the toggle), which marker colours an item is fetched from or delivered to, how much each trip takes, what a wood golem picks up, how many phials a tallow golem wants; 18 unit tests.
Files: mods/thaumrust_3/src/golems/supply.rs, mods/thaumrust_3/src/golems/mod.rs
STATUS: done
TEST: cargo test pass (555 + 1, 1 ignored); cargo clippy --all-targets -D warnings pass; make contract-check OWNER=domain-builder pass. No scenario was played.
API for the entity AI: supply_orders(golem, home slots) -> orders with colours; take_supply; take_from_home; delivery_colors(golem); picks_up; missing_phials(work slot, empty phial). Nothing calls these yet: the golem entity code has to. Pass a double chest as one list, a sided container as only the slots of the touched side, and None when there is no home container.
DEVIATION: an item named in two filter slots. EntityGolemClay#getMissingItems:152-153 returns the slot's own amount minus what was found, which is zero or negative once the first slot's amount is there although the sum is still short. supply.rs then returns the rest of the sum; every other case is the original's formula (test an_item_named_twice_wants_the_sum).
KEPT AS THE ORIGINAL: InventoryMob#getAmountNeeded compares item and damage only, counting and delivery (Utils#compareSpecificItems) also the item's data. So an advanced stone golem can take an item from home whose data differs from the filter's and then have no colour to bring it to.
CONTRACT NOTES: of the covered contracts' notes, the health, slot counts, slot limits and saved keys are already tested in golems/state.rs; the wood golem's filter with the intelligence core and the tallow phial count are tested here.
DEFERRED: none
CORE-NEEDS: none

## Resolution

### 2026-12-28T07:30:58Z · @conductor

golems/supply.rs: what a container lacks against a filter (with the toggle), which marker colours an item is fetched from or delivered to, how much each trip takes, what a wood golem picks up, how man
