---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-research-table
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-textures-3', '@thaumcraft-3-research-4', '@thaumcraft-3-research-12', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@truly-astonishing-transport', '@markedly-fixed-cactus', '@thaumcraft-3-aspect-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Research table screen: slots, buttons, aspects

The 240x242 screen on the table's block entity: seven slots, shift-click, the research button and the switch, and the five offered aspects. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/screens.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: research
Read first: spec Research table screen, Research and the Thaumonomicon
Java: GuiResearchTable:138-190, GuiResearchTable:344-373, ContainerResearchTable:8-138
Files: mods/thaumrust_3/src/research_table_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_screen.rs

## Comments

### 2026-12-28T16:14:54Z · @domain-builder

[domain-builder] done: The research table screen draws its button, its switch with the hover word, and the five offered aspects with amount, bonus, fading and tooltips. Slots, shift-click and clicks were already in research_table.rs. Not played.
Files: mods/thaumrust_3/src/research_table_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_screen.rs, planning/mods/thaumrust_3.engine/screens.md
STATUS: done. TEST: cargo test (domain crate): 907 pass, 1 fails: render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash, twice in a row, not this ticket's file. cargo clippy (domain crate, -D warnings): pass. Hooks crate clippy: compiles, no warning in this ticket's file. contract-check OWNER=domain-builder: clean. No scenario was played. look_with is now registered (it was not, although thaumcraft-3-research-30 is closed as done). DEFERRED: the picture of the button during the 150 ms pause (follow_up); the notes' aspects, lines and parchment belong to thaumcraft-3-research-2, which extends the draw and tooltip functions in the same two files. UNCONFIRMED: the tooltip's colours use section-sign codes, because the engine takes plain strings there; look at them in play. CORE-NEEDS: none.

## Resolution

### 2026-12-28T16:14:55Z · @conductor

The research table screen draws its button, its switch with the hover word, and the five offered aspects with amount, bonus, fading and tooltips. Slots, shift-click and clicks were already in research
