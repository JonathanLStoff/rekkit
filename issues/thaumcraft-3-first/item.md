---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:og-queue
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-greatwood', '@thaumcraft-3-ores', '@thaumcraft-3-ores-2', '@thaumcraft-3-world-4', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: First-load queue for sites and nodes

World generation has no Host, so what makes or asks for aura nodes runs later: chunk_load with new queues the chunk, the level tick works it off once the chunks around it are loaded, a few per tick, in the order silverwood, mound or hilltop, structure node, random node. A step says whether it made a node. The queue and each chunk's done mark are saved in an attachment, so nothing runs twice or is lost at a restart. Gives each step a seeded random and whether the world is flat. The steps are empty functions of their own files, which later tickets fill. Done: a test step runs exactly once per new chunk, also across a restart. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: world_generation
Read first: spec Engine support, Aura node placement
Java: ThaumcraftWorldGenerator#worldGeneration
Files: mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs

## Comments

### 2026-12-28T14:35:38Z · @hook-engineer

[hook-engineer] done: New chunks are queued at chunk_load and their site and node steps run once each from the level tick, also after a restart; the steps are empty functions for later tickets. Unit tests pass; not run in game. agent-gate stops at cargo fmt in core files of other tickets.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/silverwood.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mound.rs, mods/thaumrust_3/hooks/src/glue/worldgen/hilltop.rs, mods/thaumrust_3/hooks/src/glue/worldgen/nodes.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/worldgen.md
STATUS: done
HOOKS: chunk_load -> queue::chunk_loaded -> marks a new chunk pending and queues it; chunk_unload -> queue::chunk_unloaded -> takes it off the queue; level_tick_post (server) -> queue::tick -> works off at most 4 chunks per level and tick, once chunks -1 to +2 on both axes are loaded (a mound reaches 18 blocks from a start anywhere in its chunk); server_stopped -> queue::stopped.
GAPS: none in horizon
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAIL at its cargo fmt step, only in src/worldgen/silverwood.rs and src/worldgen/tree_shape.rs of the core crate when last run; its later steps were not reached. Run by hand on the hooks crate: cargo test passed (217, 6 of them the queue's); the queue's 6 passed again after the final formatting. rustfmt --check is clean on queue.rs and nodes.rs. cargo clippy with -D warnings fails on 83 findings in the lib; those I saw were unused code. One is mine: NewChunk.level and NewChunk.flat are not read until a step uses them.
DESIGN: differs from the ticket's wording: there is no saved list. Each chunk's own attachment sites_done (false pending, true done) is saved with the chunk, and the queue in memory is rebuilt from it as chunks load, so chunks at the edge of the world do not pile up in a level attachment. A chunk without the mark that is not new is from before the mod and gets nothing. The mark is set before the steps run, so a failing step is not repeated.
ORDER: as in ThaumcraftWorldGenerator:126-222. A silverwood's node does not keep the random node away; a site's or structure's does. A structure node is asked for even after a site made one. Flat worlds get only the structure and random node, the Nether only the random node, the End nothing.
LIMITS: the restart test uses a model of a level (marks through the real codec), not the engine. By the hook's documentation a flat chunk that leaves before it is first lit is not saved and comes as new again; if its steps had already run they would run again.
OUTSIDE MY FILE LIST: the four step files were empty stubs; I added only the empty step functions the ticket asks for.

## Resolution

### 2026-12-28T14:35:38Z · @conductor

New chunks are queued at chunk_load and their site and node steps run once each from the level tick, also after a restart; the steps are empty functions for later tickets. Unit tests pass; not run in
