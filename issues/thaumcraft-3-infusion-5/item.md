---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-altar-form
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-infusion-4', '@thaumcraft-3-casting-4', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Infusion altar: forming and breaking

The 2x2 check and change a casting wand calls (the wand gives the vis), the unforming with fizz and smoke, dropping the contents, and finding part 1 from any part. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: infusion_altar, arcane_stone_block
Read first: spec Infusion Altar block entity
Java: BlockInfusionWorkbench:111-196, WandManager:242-276
Files: mods/thaumrust_3/src/infusion_altar/structure.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_structure.rs

## Comments

### 2026-12-28T07:11:22Z · @domain-builder

[domain-builder] done: A casting wand makes a flat 2x2 of arcane stone into the altar for 25 vis, and it turns back with fizz and smoke when a part goes. Dropping the contents and finding part 1 are written but not called yet: that needs the altar's block entity (thaumcraft-3-infusion-7). Unit tests and checks pass; nothing was played in the game.
Files: mods/thaumrust_3/src/infusion_altar/structure.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_structure.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done.
TEST: cargo test (pure crate) pass, 475 unit tests, 7 of them new; cargo clippy -D warnings (pure crate) pass; make contract-check OWNER=domain-builder pass; cargo test (hooks crate) pass, 188. The hooks crate compiles; clippy without -D warnings shows only 'never used' in my glue file, for part, first and throw_out.
HOOKS: ItemPart OnStone on the three casting wands (on_item_use_first on the server forms, use_on on the client only ends the click); BlockPart Formed on infusion_altar (neighbor_changed_v2). Both are registered in the module's own register; no line in lib.rs was needed.
FORMING: needs research MAGBLOCK; tries the squares in the Java's order; pays with casting_wand::spend, so discount, creative and the 'not enough charge' message are its. As in the Java, a refused payment goes on to the next square that fits, so in a 3x3 the message can come more than once. The parts are set without neighbour updates, else the first ones would turn back before all four stand. Then each part sparkles (colour 0).
BREAKING: each part checks its three others at a neighbour update and turns back to stone; the far corner follows by the stones' own updates (unit test). A place that is not loaded does not make it fall apart.
DEFERRED: the drop of grid and wand and the opening from any part cannot work until infusion_altar.rs registers the block entity and calls throw_out and first. So the scenarios that check dropped contents cannot pass yet.
CORE-NEEDS: none.
ENGINE: two entries added to blocks.md (neighbor_changed_v2, states by name, unloaded places reading as air, LevelWriteHost sound, particles and random). Taken from the SDK source and compiled, not played.

## Resolution

### 2026-12-28T07:11:22Z · @conductor

A casting wand makes a flat 2x2 of arcane stone into the altar for 25 vis, and it turns back with fizz and smoke when a part goes. Dropping the contents and finding part 1 are written but not called y
