---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:og-nodes
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura', '@thaumcraft-3-aura-8', '@thaumcraft-3-first', '@thaumcraft-3-nodes', '@thaumcraft-3-nodes-2', '@thaumcraft-3-ores', '@thaumcraft-3-ores-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Aura nodes and totems in new chunks

The queue's last two steps, overworld and Nether. Structure node (overworld): the nearest scattered feature the finder gives for this chunk, a desert or jungle temple or a witch hut, gets a normal node of 800-999, 3 above the surface at its place. The tag has_aura_node holds minecraft:desert_pyramid, minecraft:jungle_pyramid and minecraft:swamp_hut. Run it once per structure, from the chunk where it starts. Random node: the rules, no node within 64 blocks, only if no earlier step made one; then the totem. Nodes are made and asked for through the aura system's functions. Done: the node_placement and biome_info scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): call worldgen::nodes from chunk_load for new chunks (thaumcraft-3-call-10). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: node_placement, biome_info
Read first: spec Engine support, Aura node placement
Java: ThaumcraftWorldGenerator#generateNether, ThaumcraftWorldGenerator:167-176
Files: mods/thaumrust_3/hooks/src/glue/worldgen/nodes.rs, mods/thaumrust_3/content/data/thaumrust_3/tags/worldgen/structure/has_aura_node.json

## Comments

### 2026-12-28T14:39:33Z · @hook-engineer

[hook-engineer] done: New chunks get their structure node (temples, witch huts) and their random node with its totem, in the overworld and the Nether. Compiled and unit tested; not played in the game. make agent-gate fails, at formatting, only on files of other tickets.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/nodes.rs, mods/thaumrust_3/content/data/thaumrust_3/tags/worldgen/structure/has_aura_node.json, planning/mods/thaumrust_3.engine/worldgen.md
HOOKS: chunk_load (queues) and level_tick_post (runs) -> worldgen::queue (was already wired in lib.rs) -> nodes::structure_step: a normal node of 800-999, 3 above the surface at the middle of the first piece of a tagged structure that starts in this chunk; nodes::random_step: the rules of tc::worldgen::nodes on the live world, then tile and totems, then the node through aura::add_node. No change to lib.rs or mod.rs was needed.
GAPS: no horizon gap found.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAIL at its first step, cargo fmt --check; none of the files it names is this ticket's, and its later steps did not run. Run by hand instead: 17 worldgen tests of the hooks crate pass (3 new, in nodes.rs), 56 worldgen tests of the rules crate pass (they include the biome table and today's biomes, which the biome_info notes ask for). Clippy names nothing in nodes.rs, but with -D warnings the hooks crate fails on lints in other files; those seen were unused code.
CHOICES: the surface is the MotionBlocking heightmap (leaves and fluids count). Ground for totems is exactly the contract's list, so today's deepslate, granite, red sand, podzol and the like carry none. The biome is read at the surface, not in a cave biome.
NOT SEEN IN GAME: that structure_starts still answers when the queue reaches the chunk; if it answers None, that temple silently gets no node.

## Resolution

### 2026-12-28T14:39:34Z · @conductor

New chunks get their structure node (temples, witch huts) and their random node with its totem, in the overworld and the Nether. Compiled and unit tested; not played in the game. make agent-gate fails
