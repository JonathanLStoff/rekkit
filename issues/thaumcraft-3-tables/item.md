---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-table-form
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-table-3', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Tables: forming the research table

Turning two tables into a research table with scribing tools in four directions, turning back when a half goes, dropping the contents, finding the half with the contents. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): set the table's and research table's states in the structure glue (thaumcraft-3-set-4).

Size: ~110k tokens.
Covers: table, research_table
Read first: spec Table and Research Table block entities
Java: BlockTable:73-139, ItemInkwell:26-59
Files: mods/thaumrust_3/src/research_table/structure.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_structure.rs

## Comments

### 2026-12-28T07:45:47Z · @domain-builder

[domain-builder] done: Tables turn two ways when placed, scribing tools make two of them a research table in four directions, and a half turns back into a table when the other goes. Compiled and unit-tested, not played; dropping the contents and worn tools needs the block entity of thaumcraft-3-research-4.
Files: mods/thaumrust_3/src/research_table/structure.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_structure.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
FILES: structure.rs (rules, 7 unit tests), research_table_structure.rs (parts for the table, the research table and the scribing tools; holder() and throw_out() for research_table.rs), world.md (pre_remove_side_effects also has event.state, the removed state). glue/blocks/mod.rs already declared and registered the module; lib.rs needed no line.
TEST: cargo test (crate) pass, 591; cargo clippy --all-targets -D warnings (crate) pass; make contract-check OWNER=domain-builder clean; hooks cargo test pass, 197; rustfmt clean. Hooks clippy with -D warnings fails on unused functions in many glue files; in mine holder, throw_out and their helpers half and worn_tools, until research_table.rs calls them. No scenario was played.
DECIDED: a table looking south or north is facing=north, west or east is facing=east, so both looks give the same state. Each half's facing points at its partner, as the blockstates draw it. A half that turned back is facing=north (the original's state 0). A half stands only if its partner is the matching half turned to it. An unloaded partner is no reason to turn back. The scribing tools in the hand that clicked are used up, also in creative; the original takes the first scribing tools in the inventory (ItemInkwell:52), which differs only for a player who carries several.
DEFERRED: contents and worn tools dropping, opening the screen from either half, sneaking, slots and hoppers: they need the block entity, container and menu, which are thaumcraft-3-research-4 and the screen ticket. The contract's unit tests on bonuses, merging, notes, tooltips, reach and two players belong to those too. The table's solid top is tested only through its block file having no shape of its own.
CORE-NEEDS: none

## Resolution

### 2026-12-28T07:45:47Z · @conductor

Tables turn two ways when placed, scribing tools make two of them a research table in four directions, and a half turns back into a table when the other goes. Compiled and unit-tested, not played; dro
