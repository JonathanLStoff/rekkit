---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-research-d
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research-16']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research entries, part D

Pure data in the research module's types: every research entry that begins on lines 2631-2780 (the text runs on so the last is whole; one that began before 2631 belongs to the part before): key, aspects, map place, icon (an item of ours or vanilla, or the number of a picture), parents, siblings, hidden, stub, auto-unlock, and the metal it needs. Leave out the Flying Carpet and Rod of the Nine Hells entries (deferred) and say if another entry has one as parent. Done: tests that keys are unique and every parent and sibling named so far exists. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: research
Read first: spec Research entry table
Java: Config:2631-2780
Files: mods/thaumrust_3/src/research/entries_d.rs

## Comments

### 2026-12-28T04:09:02Z · @domain-builder

[domain-builder] done: Research entries part D: the last 11 entries (TINYFEZ to GOLEMANCYADV). The whole table is now 85 entries, 81 without other mods' metals, and every link exists.
Files: mods/thaumrust_3/src/research/entries_d.rs
STATUS: done
FILES: mods/thaumrust_3/src/research/entries_d.rs
TEST: all tests in entries_d.rs pass (unique keys and existing links over parts a-d, one entry per map place, flags, main aspects, map bounds columns -7..8 and rows -9..25). cargo clippy -D warnings: pass. rustfmt: pass. make contract-check OWNER=domain-builder: pass. The full `cargo test` did NOT pass in the last run: 256 passed, 2 failed, both in src/aspects/objects_mods.rs, which is not this ticket's file (see follow_up). The crate was changing during this work (250, then 251, then 258 tests; the only one I added between runs was the map bounds test), so other tickets were probably being written at the same time. In the first run two tests of src/aura/exchange.rs failed instead (an_empty_node_draws_1_vis_from_a_fuller_neighbour, vis_drawn_in_a_merge_is_shown_at_the_survivor); they passed in the later runs without a change from me.
FLYING CARPET / ROD OF THE NINE HELLS: neither is in lines 2631-2780 and no entry has one as parent; nothing was left out.
CONTRACT NOTES: map bounds and main aspects are tested here for this part and the whole table. The other unit tests the notes ask for (tooltip and hover texts, sounds, 150 ms between presses, table bonuses, map dragging) belong to code outside this data file and were not written here.
DEFERRED: the entries' texts, which the ticket does not list (see follow_up).
CORE-NEEDS: none

## Resolution

### 2026-12-28T04:09:02Z · @conductor

Research entries part D: the last 11 entries (TINYFEZ to GOLEMANCYADV). The whole table is now 85 entries, 81 without other mods' metals, and every link exists.
