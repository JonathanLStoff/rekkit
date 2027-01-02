---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-known
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research-12', '@thaumcraft-3-research-18', '@thaumcraft-3-research-19', '@thaumcraft-3-research-20']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Known research: requirements

Pure logic: a player's set of finished keys, finishing one (says whether it was new), requirements by parents and hidden parents, an unknown key counting as finished, the auto-unlocked ones, and the form it is saved in. Done: tests for each rule pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: research_progress
Read first: spec Who knows which research, Research entries
Java: ResearchManager:358-429
Files: mods/thaumrust_3/src/research/known.rs

## Comments

### 2026-12-28T03:26:11Z · @domain-builder

[domain-builder] done: research/known.rs: a player's finished research (Known), with finishing, requirements, unknown keys, auto-unlock and the saved form, and unit tests for each rule.
Files: mods/thaumrust_3/src/research/known.rs
STATUS: done
FILES: mods/thaumrust_3/src/research/known.rs
TEST: cargo test pass (124 unit tests), cargo clippy -D warnings pass, contract-check OWNER=domain-builder pass
API: Known::{contains, is_complete(list, key), complete(key) -> new?, has_requirements(list, key), unlock_auto(list) -> new keys, iter}. One Known per player; serde saves it as a JSON array of keys in the order finished. Keys no longer in the list are kept, a repeated key is read once.
CHOICE: has_requirements is false for an unknown key; the original throws a NullPointerException there (ResearchManager:373).
DEFERRED: from the contract's notes, only the rules of this ticket are unit-tested here (unknown key, hidden parents, auto-unlock, save round trip, a second player). Auto-unlock is tested on a small table, because entries_a to entries_d were still empty; the real 18 are not checked. The rules about research notes, chances, fragments and crucible experiments are not in known.rs and are not tested by this ticket.
CORE-NEEDS: none

## Resolution

### 2026-12-28T03:26:11Z · @conductor

research/known.rs: a player's finished research (Known), with finishing, requirements, unknown keys, auto-unlock and the saved form, and unit tests for each rule.
