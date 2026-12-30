---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-hole
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-empty-3', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Empty space: opens and closes

Remembers the block and its data, opens the tunnel step by step, restores everything after 120 ticks, also after a reload. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: empty_space
Read first: spec Empty Space block entity
Java: TileHole:34-106, ItemPortableHole#createHole, TileMemory:24-52
Files: mods/thaumrust_3/src/portable_hole.rs, mods/thaumrust_3/hooks/src/glue/blocks/portable_hole.rs

## Comments

### 2026-12-28T04:03:19Z · @domain-builder

[domain-builder] done: Empty space remembers the block state it replaced, digs the 3x3 tunnel one block a tick, and restores everything on tick 120, with its countdown saved. Unit tests, clippy and contract-check pass; no scenario has been played, because the mod registers no glue yet.
Files: mods/thaumrust_3/src/portable_hole.rs, mods/thaumrust_3/hooks/src/glue/blocks/portable_hole.rs
STATUS: done
TEST: cargo test (domain crate) pass, 195 unit tests; cargo clippy --all-targets -D warnings pass; make contract-check OWNER=domain-builder clean. The hooks crate also compiles; its only warnings in my file are 'never used', because nothing calls glue registration yet. Not tested: anything in the running game.
FOR THE ITEM TICKET (thaumcraft-3-portable): glue::blocks::portable_hole::create_hole(game, pos, &Hole::new(Some(clicked side), distance + 1)) opens the first hole; ground(game, pos) with Ground::ends_count says where the item's count of blocks stops.
CHOICES: blocks are set for clients only, without neighbour or shape updates, from my reading of the obfuscated 1.4.7 World calls (b/c = set without notify); not confirmed against a mapping. walk_through (getBlocksMovement) uses the modern collision shape plus a short name list for blocks whose 1.4.7 material differs (repeater, ladder, snow layer, lily pad, pressure plates, signs). An empty_space placed by a command has no old block and becomes air after 120 ticks.
DEFERRED: the edge sparkles (TileHole#surroundwithsparkles) and the blockSparkle on opening and closing: client effects, not in this ticket. The star field walls belong to the render ticket.
CORE-NEEDS: none

## Resolution

### 2026-12-28T04:03:19Z · @conductor

Empty space remembers the block state it replaced, digs the 3x3 tunnel one block a tick, and restores everything on tick 120, with its countdown saved. Unit tests, clippy and contract-check pass; no s
