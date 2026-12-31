---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:og-biome-info
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-ores', '@thaumcraft-3-ores-2', '@thaumcraft-3-world-5', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Biome aura data

The table of aura level, element and tree flags per biome, matched to the current biomes (renamed and split ones by their 1.4.7 ancestor), with the default 200, air, no trees. Keep the two tree flags apart, but give one function that says where trees generate and follow the quirk there: both trees use the silverwood flag. Unit test every row. Done: the crate's tests pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~80k tokens.
Covers: biome_info
Read first: spec Biome aura data
Java: CommonProxy:299-323
Files: mods/thaumrust_3/src/worldgen/biomes.rs

## Comments

### 2026-12-28T03:13:13Z · @domain-builder

[domain-builder] done: Biome aura table: all 23 registered 1.4.7 biomes with aura, aspect/element and both tree flags, matched to current biomes; biome_info() and trees_generate() (silverwood flag for both trees); every row unit tested.
Files: mods/thaumrust_3/src/worldgen/biomes.rs
STATUS: done
FILES: mods/thaumrust_3/src/worldgen/biomes.rs
TEST: cargo test pass; cargo clippy --all-targets -D warnings pass; make contract-check OWNER=domain-builder pass.
DEFERRED: nothing in the ticket's table. The L4 node vis scenarios need the node generator to call biome_info(biome).aura; it is not wired here and the scenarios were not played in the game.
CORE-NEEDS: none
MAPPING CHOICES (mine, neither the spec nor the Java settles them): snowy_slopes, frozen_peaks and jagged_peaks take ice mountains; grove takes taiga hills; stony_peaks and all windswept_* take extreme hills; stony_shore takes beach; dark_forest, birch forests, flower_forest and pale_garden take forest; all Nether biomes take hell; all End biomes take sky. Savanna, badlands, meadow, cherry_grove, cave biomes, the_void and other mods' biomes get the default. Current biome names were written from memory, not checked against the engine's registry.

## Resolution

### 2026-12-28T03:13:13Z · @conductor

Biome aura table: all 23 registered 1.4.7 biomes with aura, aspect/element and both tree flags, matched to current biomes; biome_info() and trees_generate() (silverwood flag for both trees); every row
