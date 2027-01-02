---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-research-model
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research entries

The entry, its links, flags and texts, the list with map bounds, main aspect and look-ups, built from the Rust tables entries_a.rs to entries_d.rs that o2-research-a to -d write (no JSON loader); this ticket defines their types. Reject a link to an unknown key. Done: tests for look-ups, bounds and main aspect pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~70k tokens.
Covers: research
Read first: spec Research entries
Java: ResearchItem:46-166, ResearchList:15-61
Files: mods/thaumrust_3/src/research/entry.rs, mods/thaumrust_3/src/research/list.rs

## Comments

### 2026-12-28T03:25:06Z · @domain-builder

[domain-builder] done: Research entry type and research list: texts, aspects, links, flags, look-ups, map bounds, main aspect; bad links are rejected. The real tables are still empty, so it is tested on small test tables only.
Files: mods/thaumrust_3/src/research/entry.rs, mods/thaumrust_3/src/research/list.rs
STATUS: done. TEST: cargo test (118 pass), clippy -D warnings (clean), contract-check OWNER=domain-builder (matches).
FOR o2-research-a to -d: each file writes `pub const ENTRIES: &[Entry]` with Entry::new(key, aspects, column, row, icon) and the const methods texts, parents, hidden_parents, siblings, special, stub, alternate, hidden, lost, auto_unlock, needs(Metal). Example at the top of entry.rs. List the aspects in the order of the Java's add calls: it settles ties for the main aspect (AspectList sorts by id, so it is not used here). TRANSCOPPER, TRANSTIN, TRANSSILVER and TRANSLEAD exist only if the metal is found (Config.java 2190-2224): give them .needs(Metal::...).
ResearchList::build(tables, found_metals) also rejects a repeated key and an aspect listed twice in one entry. Bounds start at 0,0 as the Java's static ints do. main_aspect_id gives 0 for an unknown key or an entry without aspects, as the Java does; Entry::main_aspect gives None for no aspects.
DEFERRED: ResearchPlayer (finished keys by player) is not in this ticket's text or files; research/known.rs is its place. Contract unit tests on the real 85 entries need the tables. The contract's other unit-test notes (tooltips, sounds, 150 ms between presses, table bonuses, map dragging) concern the screens and the table, not these files.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T03:25:06Z · @conductor

Research entry type and research list: texts, aspects, links, flags, look-ups, map bounds, main aspect; bad links are rejected. The real tables are still empty, so it is tested on small test tables on
