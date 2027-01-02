---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-jar-weather', '@tc3-goo-sparkles', '@tc3-book-result']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: new research notes are tinted, bonuses are worked out after every press

# thaumrust_3: new research notes are tinted, bonuses are worked out after every press

1. **Tint.** `src/items/research_items.rs:46-50` keeps the overlay of research notes white until there is progress. The original tints them from the moment they are made (`ItemResearchNotes:55-62`, `ResearchManager:54-55` and `69-70`); only aspect id 0 is white. Make the colour the Java's, also for notes written from blank ones (lost research), and correct the test at `hooks/src/glue/items/research_items.rs:447-461`, which asserts the wrong colour.
2. **Bonuses.** `hooks/src/glue/blocks/research_table.rs:102-112` reuses the old bonuses when a press changed no stack; `TileResearchTable:116-134` works them out again after every press.
3. **Ties between matching researches** (`src/research/notes.rs:187-205`): keep the table's order (the original's order is a HashMap's, so it has no rule to follow). Say so in the doc comment; no change of behaviour.

Acceptance: unit tests for the colours of new, blank-written and progressed notes and for the bonuses after an unchanged press; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/src/items/research_items.rs, mods/thaumrust_3/src/research/notes.rs, mods/thaumrust_3/hooks/src/glue/items/research_items.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table.rs

## Comments

### 2026-12-28T23:34:26Z · @hook-engineer

[hook-engineer] done: New research notes have their main aspect's colour from the start, notes written on blank ones follow the Java (white, then aspect 0's colour as a Discovery), and the table works out its bonuses again after every press.
Files: mods/thaumrust_3/src/items/research_items.rs, mods/thaumrust_3/src/research/notes.rs, mods/thaumrust_3/hooks/src/glue/items/research_items.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table.rs
STATUS: done
HOOKS: no new hook. BlockEntityPart::menu_button -> research_table -> forgets what the table offered after each press of the research button, so the next tick works out aspects and bonuses again (TileResearchTable:116-134, 68-76). The press itself still uses the values from before it, as the Java does.
TINT: the Java's colour is the item's damage. ResearchManager:54-55 and 69-70 set it to the main aspect's id for new notes. Blank notes are crafted with damage 0 (Config:824), and createNote and progressTableResearch (ResearchManager:128-208, 264-281) never change it. So a lost research written on blank notes stays white, and its Discovery (damage 64) has the colour of the aspect with id 0 (Wind), not the research's main aspect. The ticket can be read as wanting the main aspect there; the Java was followed. Such notes carry from_blank: 1b in minecraft:custom_data beside tcr to remember it.
EXISTING ITEMS: notes already in a world get the new colour only when they are next written. Notes written on blank ones before this change have no marker, so they take the main aspect's colour then.
TIES: doc comment only.
TESTS: unit tests cover the colours of new, blank-written and progressed notes, and that forgetting a table with unchanged contents makes it work out its offer again. The call from menu_button and the look in the game were not tested: no game was run.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked pass in the mod's crate; in hooks/ only the tests matching research_ were run directly (14 passed).

## Resolution

### 2026-12-28T23:34:26Z · @conductor

New research notes have their main aspect's colour from the start, notes written on blank ones follow the Java (white, then aspect 0's colour as a Discovery), and the table works out its bonuses again
