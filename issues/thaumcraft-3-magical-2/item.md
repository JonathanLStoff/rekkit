---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-trees
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@markedly-fixed-cactus', '@thaumcraft-3-saplings', '@thaumcraft-3-saplings-2', '@thaumcraft-3-saplings-3', '@truly-astonishing-transport']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Magical logs and leaves: axis, decay, drops

What the content cannot do: the log axis on placing, leaves decaying without a log within 4 blocks through leaves, the sapling chance when leaves decay, silverwood sparkles, 400 ticks of fuel for the greatwood log only. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: greatwood_log, silverwood_log, greatwood_leaves, silverwood_leaves
Read first: spec Magical logs, Magical leaves
Java: BlockMagicalLog:34-69, BlockMagicalLeaves:94-120, BlockMagicalLeaves:170-205, Thaumcraft#getBurnTime
Files: mods/thaumrust_3/src/magical_trees.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_trees.rs

## Comments

### 2026-12-28T05:47:23Z · @domain-builder

[domain-builder] done: Magical leaves are marked when a log or leaf near them goes and decay at a random tick with no log within 4 steps through leaves; fire odds 0; rain drips and silverwood sparkles. Unit tests pass; the 38 scenarios have not been played.
Files: mods/thaumrust_3/src/magical_trees.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_trees.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done
TEST: cargo test mods/thaumrust_3: 338 pass; hooks crate: 116 pass; clippy -D warnings clean on the domain crate; hooks clippy (without -D warnings) reports nothing in these files; contract-check clean for domain-builder. Scenarios NOT played (step 8).
HOW: affect_neighbors_after_removal on tags minecraft:logs (reach 4) and minecraft:leaves (reach 1), vanilla's included, queues the place; level_tick_post sets decaying=true on our non-persistent leaves there. random_tick (the content ticks only decaying=true): held -> decaying=false; not held -> distance=7, and the template's own decay drops by the loot table (sapling 1/300, 1/500).
ALREADY IN CONTENT OR TEMPLATE, not changed here: axis on placing, persistent=true for leaves placed by hand, light 7, shears, sapling odds. Read in the content and the engine source, not seen in game.
FUEL: 300 for both logs, as the contract and the spec's third correction say, not the ticket's 400 for greatwood only.
DIFFERENCE: where the area around a leaf is not loaded, it waits and keeps its mark; the Java reused a stale array there.
DEFERRED: the sparkle is vanilla dust at size 1.0, a stand-in I chose, not the original's sprite.
CORE-NEEDS: none

## Resolution

### 2026-12-28T05:47:23Z · @conductor

Magical leaves are marked when a log or leaf near them goes and decay at a random tick with no log within 4 steps through leaves; fire odds 0; rain drips and silverwood sparkles. Unit tests pass; the
