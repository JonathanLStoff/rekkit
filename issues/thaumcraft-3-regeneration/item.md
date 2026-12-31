---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-regen
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-2', '@thaumcraft-3-burial-2', '@thaumcraft-3-cinderpearl', '@thaumcraft-3-cinnabar-4', '@thaumcraft-3-config', '@thaumcraft-3-first', '@thaumcraft-3-greatwood', '@thaumcraft-3-hilltop-2', '@thaumcraft-3-infused-5', '@thaumcraft-3-messages', '@thaumcraft-3-messages-2', '@thaumcraft-3-research-20', '@thaumcraft-3-silverwood-2', '@thaumcraft-3-operator-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Regeneration of old chunks

Chunks marked with regen_key; a loaded chunk without the mark is queued when a switch is on, up to 10 a tick, and only the steps switched on run, through og-queue's steps with the chunk's own seed. The switches: trees (silverwood, greatwood, cinderpearl), structures, aura, cinnabar, amber, infused stone; the Nether has only the aura step. Ores, greatwoods and cinderpearl patches are engine features, and the host can place those in a loaded chunk: level.place_feature (configured feature, one position) and level.place_placed_feature (runs the placement modifiers), server only, both refusing NotLoaded unless the 3x3 chunks around the position are loaded, so wait as og-queue does. Use place_feature: the placed features' minecraft:biome filter is refused (BiomeFilter) in a direct call, and they roll with the level's random. Roll chance, tries and positions here from the chunk's seed with the numbers of generateSurface and check biome and flat world here; what a feature rolls inside itself uses the level's random. A new chunk is marked at once, so it never runs twice. Done: both chunk_regeneration scenarios pass. Also the test command `thaumrust_3 generate <x> <z> trees|structures|aura|cinnabar|amber|infused` (operators only): runs that step of new-chunk generation on the chunk at that position. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: chunk_regeneration
Read first: spec Chunk regeneration, Engine support
Java: ThaumcraftWorldGenerator#worldGeneration, ThaumcraftWorldGenerator#generateSurface, EventHandler:176-191
Files: mods/thaumrust_3/hooks/src/glue/worldgen/regen.rs

## Comments

### 2026-12-28T15:24:36Z · @hook-engineer

[hook-engineer] done: Old chunks without the current regen_key are regenerated with the steps switched on, 10 a tick, and `thaumrust_3 generate <x> <z> <step>` runs one step on one chunk. Unit tests pass; the scenarios were not played.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/regen.rs, mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/nodes.rs, mods/thaumrust_3/hooks/src/glue/commands.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/worldgen.md
STATUS: done
HOOKS: chunk_load -> regen::chunk_loaded -> compares the chunk's saved regen_key, marks or queues it. chunk_unload -> regen::chunk_unloaded -> drops it from the queue; its old mark brings it back. level_tick_post -> regen::tick -> up to 10 chunks a level and tick: marks, then runs the steps switched on. register_commands / run_mod_command -> regen::commands / run_command (called from commands.rs) -> `generate`. server_stopped -> regen::stopped.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAILS in the core crate on warding::tests::the_blocks_asked_for_are_those_the_content_defines (src/warding.rs, not this ticket) and stops there, so I ran the hooks crate by hand: 275 tests pass; clippy has 80 warnings in the crate, none in worldgen/, commands.rs or lib.rs; rustfmt is clean on regen.rs, queue.rs, nodes.rs and commands.rs.
NOT PLAYED: no scenario was run in the game, so placement by place_feature in a loaded chunk is only checked by the compiler and the reference.
FILES OUTSIDE THE BRIEF'S LIST: queue.rs got NewChunk::again, a `totems` field, and `site` and `is_flat` split out of its tick; nodes.rs skips the totem when `totems` is false (generateAura places one only with newGen). New chunks behave as before.
CHOICES: with every switch off a loaded chunk is marked with the current key, as the original marks every chunk it saves; so turning a switch on later needs a new regen_key for chunks already visited. The mark is set at load, so also for a chunk the original would not have saved. Steps wait for the 3x3 chunks around, structures for -1 to +2. Each step has its own generator from the original's chunk seed, so positions repeat under another key; the kind and shape of an infused vein, and what a tree or flower patch rolls, come from the level's random and do not. `generate` runs in the next tick of the level, with totems as for a new chunk, and refuses trees and structures in a flat world. The configured features are placed, not the placed ones that the older issues name, as the ticket says.

## Resolution

### 2026-12-28T15:24:36Z · @conductor

Old chunks without the current regen_key are regenerated with the steps switched on, 10 a tick, and `thaumrust_3 generate <x> <z> <step>` runs one step on one chunk. Unit tests pass; the scenarios we
