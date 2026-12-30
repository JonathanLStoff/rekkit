---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-research-notes
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research', '@thaumcraft-3-research-12', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Research table screen: the notes and parchment

The notes' aspects around the centre with their progress and shaking lines, the tooltips, and the parchment that unrolls. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: research
Read first: spec Research table screen
Java: GuiResearchTable:38-136, GuiResearchTable:192-342
Files: mods/thaumrust_3/src/research_table_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_screen.rs

## Comments

### 2026-12-28T16:23:52Z · @domain-builder

[domain-builder] done: The research table screen draws the notes' aspects with their shaking lines and boxes, their tooltips, and the parchment that unrolls. Compiled and unit-tested, not yet seen in the game.
Files: mods/thaumrust_3/src/research_table_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_screen.rs, planning/mods/thaumrust_3.engine/screens.md
TEST: cargo test (domain crate): 936 pass, 1 fails, in src/render/arcane_bore.rs, not this ticket's file. cargo clippy -D warnings on the domain crate: clean. Hooks crate builds; its research_table_screen test passes and clippy names nothing in this ticket's file, but clippy -D warnings on the whole hooks crate fails with 28 errors; those seen are in other files (e.g. glue/blocks/crucible.rs:86, glue/entities/special_items.rs:791, unused functions). make contract-check OWNER=domain-builder: clean. NOT PLAYED: no scenario or photo was run; the look of lines and parchment is unconfirmed. DIFFERENCES FROM THE ORIGINAL: (1) lines are additive in the original; the engine's screens have no additive blend, so each stroke has the panel's median field colour (21, 14, 12) plus the light, at the original's opacity: the same over the field, slightly different where lines cross or lie over an icon. (2) The parchment moves once a frame in the original; here at a fixed 60 steps a second, and it is rolled up again when not drawn for half a second. (3) An aspect's tooltip is left out where the parchment covers the mouse: the engine draws tooltips on top, the original drew the parchment over them. (4) The lines' colours wander with a 20-a-second clock instead of the player's age. As in the original, notes without any progress show neither aspects nor parchment. The wiring was there already (register and mod.rs). DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T16:23:52Z · @conductor

The research table screen draws the notes' aspects with their shaking lines and boxes, their tooltips, and the parchment that unrolls. Compiled and unit-tested, not yet seen in the game.
