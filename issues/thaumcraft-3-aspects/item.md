---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-aspects
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspect', '@thaumcraft-3-enchantments', '@thaumcraft-3-enchantments-2', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aspects and aspect lists

The aspect enum with id, name, meaning, element, aggressive flag and colour, and the aspect list with add, merge, reduce, remove and the sort by name; saving and network forms by id. Done: tests for each operation, among them the negative amount from remove, and all 49 constants pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~70k tokens.
Covers: aspects
Read first: spec Aspect lists
Java: EnumTag:8-88, ObjectTags:10-106
Files: mods/thaumrust_3/src/aspects/aspect.rs, mods/thaumrust_3/src/aspects/list.rs

## Comments

### 2026-12-28T03:11:21Z · @domain-builder

[domain-builder] done: Aspect enum (49 constants with all fields) and AspectList (add, merge, reduce, remove with negative amounts, sort by name, saved by id), with unit tests.
Files: mods/thaumrust_3/src/aspects/aspect.rs, mods/thaumrust_3/src/aspects/list.rs
STATUS: done
TEST: cargo test pass; cargo clippy -D warnings pass; make contract-check OWNER=domain-builder pass. Unit tests only: the in-game contract scenarios were not played.
API: Aspect::{id, from_id (unused id gives Flux, as EnumTag.get), key/from_key (lower-case constant name, 'wind'), name, meaning, element, is_aggressive, color, ALL (includes Unknown, 49)}; AspectList::{add, merge, reduce, remove, amount, iter, sorted_by_name, len}. An entry worked off to exactly 0 by add stays in the list, as in ObjectTags.add.
SAVE/NETWORK: one form for both, serde pairs [[id, amount], ...]. This is our own form; I did not see the original's NBT or packet layout (not in the brief).
ORDER: iteration is by id. The type of the original's `tags` map was not in the brief, so its iteration order is not reproduced or checked; it only matters for ties when an entry is cut to five, which the contract scenarios allow either way.
DEFERRED: feature items outside this ticket's text and files: the cut to 5 aspects per entry, exact versus any-damage entries, and the object table (aspects/table.rs, derive.rs, bonus.rs, objects_mods.rs).
CORE-NEEDS: none

## Resolution

### 2026-12-28T03:11:21Z · @conductor

Aspect enum (49 constants with all fields) and AspectList (add, merge, reduce, remove with negative amounts, sort by name, saved by id), with unit tests.
