---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:it-jar-item
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crucible-6', '@thaumcraft-3-phials', '@thaumcraft-3-phials-2', '@thaumcraft-3-phials-4', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Jar of Essentia: placing and look

Name and tooltip by contents, placing the jar with them, and the item drawn as the jar with its fluid. Also the aspect names of wisp essence. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): draw the jar of essentia's fluid at its amount and colour (thaumcraft-3-draw-4); name filled essentia phials and jars of essentia from their aspect (thaumcraft-3-name-5). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: jar_of_essentia, wisp_essence
Read first: spec Jar of Essentia
Java: ItemJarFilledItem:52-117, ItemJarFilledRenderer#renderItem
Files: mods/thaumrust_3/hooks/src/glue/items/essentia.rs

## Comments

### 2026-12-28T16:07:25Z · @hook-engineer

[hook-engineer] done: Jar of essentia: name and tooltip from its contents, placed as a warded jar with them, drawn with its fluid at the amount's height in the aspect's colour; unit tests for it and for wispy essence. Compiled and unit tested, not played.
Files: mods/thaumrust_3/hooks/src/glue/items/essentia_jar.rs, mods/thaumrust_3/hooks/src/glue/items/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/assets/thaumrust_3/items/jar_of_essentia.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/jar_of_essentia_liquid.json, planning/mods/thaumrust_3.engine/items.md, planning/mods/thaumrust_3.engine/render.md
STATUS: done. HOOKS: ItemPart use_on -> essentia_jar::place -> puts the jar beside the clicked block or in place of a replaceable one, with aspect and amount, the block's sound, and uses one up (not in creative, where the 1.4.7 game restores the stack); item_name -> 'Jar of <aspect>'; tooltip -> meaning, 'Holds N essentia'; register_special_model_renderer (new method in lib.rs) -> essentia_jar::special_models -> draws the item. The code is in a new file next to essentia.rs, which is unchanged. The jar's drop (thaumcraft-3-warded-20) was already done in glue/blocks/warded_jar.rs. Wispy essence: the ticket mentions aspect names, but the contract says it is named Wispy Essence for every aspect without a tooltip, so nothing was added; its 48 tints and creative entries are unit tested. The two item content files were needed for the look. GAPS: no horizon gap. CHECK: make check-mods pass; hooks crate: 323 unit tests pass, clippy reports nothing in the new file; make agent-gate FAILS at cargo fmt, on files of other tickets, so its later steps did not run; make contract-check: 118 problems in the mod, one for the covered items (follow_up). No scenario was played.

## Resolution

### 2026-12-28T16:07:25Z · @conductor

Jar of essentia: name and tooltip from its contents, placed as a warded jar with them, drawn with its fluid at the amount's height in the aspect's colour; unit tests for it and for wispy essence. Comp
