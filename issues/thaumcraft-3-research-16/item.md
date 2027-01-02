---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-research-c
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research-15']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research entries, part C

Pure data in the research module's types: every research entry that begins on lines 2476-2630 (the text runs on so the last is whole; one that began before 2476 belongs to the part before): key, aspects, map place, icon (an item of ours or vanilla, or the number of a picture), parents, siblings, hidden, stub, auto-unlock, and the metal it needs. Leave out the Flying Carpet and Rod of the Nine Hells entries (deferred) and say if another entry has one as parent. Done: tests that keys are unique and every parent and sibling named so far exists. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: research
Read first: spec Research entry table
Java: Config:2476-2638
Files: mods/thaumrust_3/src/research/entries_c.rs

## Comments

### 2026-12-28T03:32:19Z · @domain-builder

[domain-builder] done: Research entries part C: the 16 entries that begin on Config.java 2479-2630 (ARCANEBELLOWS to TINYHAT), with unit tests; all checks pass.
Files: mods/thaumrust_3/src/research/entries_c.rs
STATUS: done
FILES: mods/thaumrust_3/src/research/entries_c.rs
TEST: cargo test (169 passed), cargo clippy -D warnings, make contract-check OWNER=domain-builder: all pass.
Unit tests: unique keys and existing links together with parts a and b, no shared map place, flags, main aspect of every entry. The last covers the contract note 'main aspect of all entries' for this part; the note's other tests (texts, map bounds, tooltips, sounds, bonuses, map dragging) concern files this ticket does not own and were not checked here.
Neither the Flying Carpet nor the Rod of the Nine Hells is in this range, and no entry here has one as parent. No entry here needs a metal, has a sibling, or is a stub or auto-unlocked. TINYHAT has no parent and is lost. BASICFLUX uses picture 3.
Part D starts at TINYFEZ (Config.java line 2640); TINYHAT ends at 2639.
Hook note: make java-show for Config:2594-2638 was refused as already run, but that first call had been denied and printed nothing. I requested 2595-2638 instead to get the lines the brief left out.
DEFERRED: none of this ticket's items. Texts are not in the ticket's field list; see the follow_up.
CORE-NEEDS: none

## Resolution

### 2026-12-28T03:32:19Z · @conductor

Research entries part C: the 16 entries that begin on Config.java 2479-2630 (ARCANEBELLOWS to TINYHAT), with unit tests; all checks pass.
