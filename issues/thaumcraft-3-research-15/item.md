---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-research-b
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research-14']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research entries, part B

Pure data in the research module's types: every research entry that begins on lines 2321-2475 (the text runs on so the last is whole; one that began before 2321 belongs to the part before): key, aspects, map place, icon (an item of ours or vanilla, or the number of a picture), parents, siblings, hidden, stub, auto-unlock, and the metal it needs. Leave out the Flying Carpet and Rod of the Nine Hells entries (deferred) and say if another entry has one as parent. Done: tests that keys are unique and every parent and sibling named so far exists. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: research
Read first: spec Research entry table
Java: Config:2321-2483
Files: mods/thaumrust_3/src/research/entries_b.rs

## Comments

### 2026-12-28T03:30:27Z · @domain-builder

[domain-builder] done: Research entries part B: the 18 entries that begin on Config 2321-2475 (WANDEXCAVATE to INFERNALFURNACE), with unit tests.
Files: mods/thaumrust_3/src/research/entries_b.rs
STATUS: done
FILES: mods/thaumrust_3/src/research/entries_b.rs
TEST: cargo test pass (165 unit tests); cargo clippy -D warnings pass; make contract-check OWNER=domain-builder pass
Tests: keys unique and every link exists together with part A (built without any metal), no shared map place across A and B, flags, main aspects.
Range: line 2321 is inside WANDLIGHTNING, which is in part A. Part C starts at ARCANEBELLOWS (Config 2479).
No entry in the range is the Flying Carpet or Rod of the Nine Hells, and none has one as parent. None needs a metal, has siblings, or is stub or auto-unlock.
Golem icons: ItemGolemPlacer damage 0/16/32/48/64 = wood/clay/stone/tallow/straw_golem_worker; ItemGolemCore damage 1-4 = speed/intelligence/perception/strength core. INFERNALFURNACE uses picture 2. Icon ids are the contract file names; no test checks yet that these items are registered.
DEFERRED: the entries' texts (name, long text, popup text) are empty, as in part A: the ticket's field list does not name them (see follow_up).
CORE-NEEDS: none

## Resolution

### 2026-12-28T03:30:27Z · @conductor

Research entries part B: the 18 entries that begin on Config 2321-2475 (WANDEXCAVATE to INFERNALFURNACE), with unit tests.
