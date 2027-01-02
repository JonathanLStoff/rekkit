---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:og-node-rules
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-6', '@thaumcraft-3-biome', '@thaumcraft-3-config', '@thaumcraft-3-nodes', '@thaumcraft-3-nodes-2', '@thaumcraft-3-world-5']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aura node placement rules

The pure half: rarity, height above ground, level from the biome's aura, type, and the totem (whether, ground search, height), from a seeded random and a "what is here" query. node_rarity 23 and special_node_rarity 75 are parameters. Unit tests with fixed seeds and for the odds. Done: the crate's tests pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: node_placement
Read first: spec Aura node placement, Biome aura data
Java: ThaumcraftWorldGenerator#generateAura
Files: mods/thaumrust_3/src/worldgen/nodes.rs

## Comments

### 2026-12-28T04:05:14Z · @domain-builder

[domain-builder] done: Aura node placement rules written as pure code in worldgen/nodes.rs: rarity, height, 64-block spacing, level, type, totem, and the structure node's level and height; 15 unit tests.
Files: mods/thaumrust_3/src/worldgen/nodes.rs
TEST: cargo test pass (224 lib tests), cargo clippy -D warnings pass, contract-check pass for domain-builder. The game scenarios were not run: nothing calls this code yet. API: implement nodes::Site (here, surface, aura, node_nearby, is_nether), then call place(rng, site, [chunk_x, chunk_z], Rarity) -> Option<NewNode>; the caller registers the node and places the Totem (tile, then `height` totems above it). structure_node(rng, [x, surface, z]) gives the 800-999 node. DEFERRED: finding the nearest structure, and calling all this from chunk_load, belong to the wiring. As in the original, the search for the first air starts at y 5, so nodes may hang in caves, and snow or tall grass on the ground prevents a totem. At a rarity of 0 or less the original crashes; here the roll always succeeds. CORE-NEEDS: none.

## Resolution

### 2026-12-28T04:05:14Z · @conductor

Aura node placement rules written as pure code in worldgen/nodes.rs: rarity, height, 64-block spacing, level, type, totem, and the structure node's level and height; 15 unit tests.
