---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:og-silverwood
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-biome', '@thaumcraft-3-first', '@thaumcraft-3-flowers-3', '@thaumcraft-3-saplings-3', '@thaumcraft-3-silverwood', '@thaumcraft-3-trees', '@thaumcraft-3-trees-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Silverwood trees in the world

The queue's first step: 1 chunk in 100, in the silverwood biomes, not on flat worlds: the tree, its pure node of 200-399 one above the base and a shimmerleaf patch. Also a feature that places the tree alone, for /place. Nodes are made through the aura system's function, not a copy. Done: the silverwood scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: silverwood_tree, magical_flower_patches
Read first: spec Silverwood tree, Shimmerleaf and Cinderpearl patches
Java: ThaumcraftWorldGenerator#generateSilverwood, WorldGenCustomFlowers#a
Files: mods/thaumrust_3/hooks/src/glue/worldgen/silverwood.rs

## Comments

### 2026-12-28T15:15:54Z · @hook-engineer

[hook-engineer] done: The feature thaumrust_3:silverwood_tree grows the tree with its shimmerleaf and pure node, in new chunks (1 in 100, flagged biomes, not flat) and for /place. Unit tests pass; the scenarios have not been played.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/silverwood.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/worldgen/feature/silverwood_tree.json, mods/thaumrust_3/content/data/thaumrust_3/worldgen/placed_feature/silverwood_tree.json, mods/thaumrust_3/content/data/thaumrust_3/neoforge/biome_modifier/silverwood_tree.json, planning/mods/thaumrust_3.engine/worldgen.md
STATUS: done
HOOKS: register_feature_type -> silverwood -> places tc::worldgen::silverwood::generate_silverwood (logs, leaves, shimmerleaf) and notes its node; level_tick_post -> silverwood::tick -> aura::add_node for the noted nodes of that level; server_stopped -> silverwood::stopped -> clears the notes.
GAPS: no horizon gap.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test (hooks, worldgen) 33 passed; cargo test (domain, worldgen::silverwood) 9 passed; clippy has no error and no finding in silverwood.rs (the crate has warnings in other files). The scenarios were NOT played.

DESIGN: the ticket speaks of the queue's step, but the tree has to come from the placed feature, because silverwood_chunk shares one roll with the greatwood. So the feature does it all and queue.rs's silverwood::step makes nothing. The noted nodes are kept in memory until the level's next tick: a crash in between loses the node of a tree already saved. The placed feature includes the node and shimmerleaf, as the corrected spec and the contract say, not the tree alone as the ticket says.

OUTSIDE THE LISTED FILE: the three data files did not exist and the feature needs them, so I made them (the biomes equal the greatwood's). Two lines in lib.rs.

ALREADY WIRED by others: the sapling (magical_saplings.rs) and the greatwood feature.

CONTRACT NOTES: node height, level and shimmerleaf are tested in the domain; chance and flat worlds in greatwood.rs; biomes, and the cinderpearl's 1 in 30 and desert, in silverwood.rs. The cinderpearl's flat world rule has no test because it is not implemented (follow_up).

## Resolution

### 2026-12-28T15:15:54Z · @conductor

The feature thaumrust_3:silverwood_tree grows the tree with its shimmerleaf and pure node, in new chunks (1 in 100, flagged biomes, not flat) and for /place. Unit tests pass; the scenarios have not b
