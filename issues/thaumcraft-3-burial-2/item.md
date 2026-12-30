---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:og-mound
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-burial', '@thaumcraft-3-cinnabar-3', '@thaumcraft-3-first', '@thaumcraft-3-flowers-3', '@thaumcraft-3-nodes', '@thaumcraft-3-nodes-2', '@thaumcraft-3-obsidian', '@thaumcraft-3-site', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Burial mounds in the world

The queue's mound step: 1 chunk in 100 by a random seeded from the world and chunk, no dark node within 250, the site check, not on flat worlds; place the template 9 below the surface and make the dark node of 400-599 in its middle. It tells the hilltop step whether the chunk rolled a mound, placed or not. Done: the burial_mound scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: burial_mound
Read first: spec Engine support, Burial mound
Java: ThaumcraftWorldGenerator:143-165, WorldGenMound#GetValidSpawnBlocks, WorldGenMound#LocationIsValidSpawn
Files: mods/thaumrust_3/hooks/src/glue/worldgen/mound.rs

## Comments

### 2026-12-28T14:43:19Z · @hook-engineer

[hook-engineer] done: A new chunk now rolls (1 in 100, Java's own random), checks and builds its burial mound with a dark node of 400-599. Unit tests pass; nothing was played in game, the gate stops on other tickets' formatting, and the two node scenarios cannot pass as written.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/mound.rs, planning/mods/thaumrust_3.engine/worldgen.md
STATUS: done
HOOKS: level_tick_post (server) -> worldgen::queue::tick (already wired) -> mound::is_chosen (roll, dark node within 250 of the node's place) and mound::step (site check, template 9 below the surface, chests and spawners filled by merge_data, block shapes joined, dark node at +(9,8,9)). A chunk that rolled a mound keeps hilltop stones away also when its site is refused; one refused for a near dark node does not, as in the Java. is_chosen now takes &mut dyn ServerHost, because aura::is_nearby needs it; the call in queue.rs is unchanged.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAIL: when run, it stopped at cargo fmt --check of mods/thaumrust_3/Cargo.toml, on files of other tickets, so its later steps did not run. Run directly instead: cargo test worldgen in hooks, 22 pass (5 of them new in mound.rs); clippy names nothing in mound.rs; mound.rs is formatted. Clippy with -D warnings fails on the crate because of code outside mound.rs.
NOT VERIFIED: nothing was run in game: neither the placing, the merge_data on chests and spawners nor the shape pass.
ASSUMPTIONS: (1) The height the site check starts from is taken as the surface (origin + 9) at (9,9) and the four corners (0 or 18); the brief has LocationIsValidSpawn but not its calls, and the spec forbids reading WorldGenMound. (2) Granite, diorite, andesite, podzol and coarse dirt count as the original's stone, grass and dirt; ferns as tall grass. (3) The surface is Heightmap::MotionBlocking, as in nodes.rs.
The expected value for Random(42) in my first test was wrong (0); it is 30, from the known first nextInt() -1170105035, and the code was right. Java itself was not run.

## Resolution

### 2026-12-28T14:43:19Z · @conductor

A new chunk now rolls (1 in 100, Java's own random), checks and builds its burial mound with a dark node of 400-599. Unit tests pass; nothing was played in game, the gate stops on other tickets' forma
