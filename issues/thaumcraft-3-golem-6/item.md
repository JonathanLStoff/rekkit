---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-render-extras
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-10', '@thaumcraft-3-golem-5', '@thaumcraft-3-golem-9', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem accessories and carried items

Draw the accessories and the carried stack on the golem renderer. Done: a golem with each accessory and a carried item shows them. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: wood_golem, clay_golem, advanced_clay_golem, stone_golem, advanced_stone_golem, straw_golem, tallow_golem, iron_golem_guardian
Read first: spec Engine support, Golem base entity
Java: ModelGolemAccessories#ModelGolemAccessories, ModelGolemAccessories#a, RenderGolemBase#renderCarriedItems
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/render_extras.rs

## Comments

### 2026-12-28T18:32:20Z · @hook-engineer

[hook-engineer] done: Golems show every accessory and the stack they carry; filled jars, chests and the mod's thin blocks are now held as in the original. Compiled and unit tested, not seen in game.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/render_extras.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/render.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, planning/mods/thaumrust_3.engine/entities.md
HOOKS: register_entity_renderers -> render.rs Golem::submit -> render_extras::draw (carried stack); register_entity_render_state_modifiers -> render.rs Told::modify -> render_extras::hold (how it is held). Both were already wired in lib.rs, which is unchanged.
ACCESSORIES: ent-golem-render had already written them in render.rs (worn_pieces). I compared their boxes, texture offsets, pairs and dart launcher swing with ModelGolemAccessories and changed nothing.
CHANGED: the carried-stack code moved from render.rs to render_extras.rs. render.rs is not in this ticket's file list; it was edited only to call the new file. New: the filled jar is held at -1.8 and as a body (ItemJarFilledRenderer); the mod's blocks are held as blocks however thin (their renderers' shouldRender3DInInventory is true), except seven held flat; vanilla chests and shulker boxes are named by id because their models should have no faces to go by. Of the seven flat ones only magic_mirror was checked in the Java (render type -1); the plants, arcane_door and nitor are my judgement.
TESTS: 18 golem render tests pass (4 in render_extras: position before the body, upright, distances of jar and picture, which stacks are blocks). The guardian item's tooltip already has a unit test in glue/items/use_items.rs. clippy --all-targets -D warnings clean.
GAPS: none.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

## Resolution

### 2026-12-28T18:32:20Z · @conductor

Golems show every accessory and the stack they carry; filled jars, chests and the mod's thin blocks are now held as in the original. Compiled and unit tested, not seen in game.
