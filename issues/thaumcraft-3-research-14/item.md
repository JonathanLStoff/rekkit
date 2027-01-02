---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-research-a
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-5', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@thaumcraft-3-research-12']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research entries, part A

Pure data in the research module's types: every research entry that begins on lines 2160-2320 (the text runs on so the last is whole; one that began before 2160 belongs to the part before): key, aspects, map place, icon (an item of ours or vanilla, or the number of a picture), parents, siblings, hidden, stub, auto-unlock, and the metal it needs. Leave out the Flying Carpet and Rod of the Nine Hells entries (deferred) and say if another entry has one as parent. Done: tests that keys are unique and every parent and sibling named so far exists. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: research
Read first: spec Research entry table
Java: Config:2160-2328
Files: mods/thaumrust_3/src/research/entries_a.rs

## Comments

### 2026-12-28T03:28:43Z · @domain-builder

[domain-builder] done: Research entries part A: 40 entries (ASPECT to WANDLIGHTNING, Config:2160-2327) with places, aspects, icons, links, flags and needed metals, and 6 unit tests.
Files: mods/thaumrust_3/src/research/entries_a.rs
STATUS: done. TEST: cargo test pass (130 before a formatting-only change, the entries_a tests rerun after it), cargo clippy -D warnings pass, make contract-check OWNER=domain-builder pass. Part B starts at WANDEXCAVATE (Config:2328). No entry here has the Flying Carpet or the Rod of the Nine Hells as parent, and neither has an entry in this range. Every link of this part resolves inside this part. Entries are in registration order, so BALC comes after NITOR and BART after ROBES. Icons: the obfuscated vanilla items up.bq, up.M and up.bW were read as gold nugget, gunpowder and enchanted book from the 1.4.7 item field order, not from a mapping file. Iron and copper nuggets are minecraft's, as the spec says; tin and silver nuggets are rustpower_2's and the lead nugget thermal_expansion's, as the outline's shared_with says. DEFERRED: name, long text and popup text (research.xml) are empty: the ticket's field list does not include them. The other unit tests in the contract's notes (tooltips, sounds, 150 ms, table bonuses, map dragging) belong to other files of the research feature. CORE-NEEDS: none.

## Resolution

### 2026-12-28T03:28:43Z · @conductor

Research entries part A: 40 entries (ASPECT to WANDLIGHTNING, Config:2160-2327) with places, aspects, icons, links, flags and needed metals, and 6 unit tests.
