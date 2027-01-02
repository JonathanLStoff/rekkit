---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:crane-whitelists
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-crane-control-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Magnet whitelists: what the magnet may lift (pure Rust)

Build src/crane/whitelist.rs as pure Rust over a plain description of a candidate (entity kind, or block: hardness, full-cube collision or leaves, its kind tag, and its tile entity kind when it has one). Entities: item, boat, minecart and subclasses, any living entity (other players too), the owner excluded by the caller. Blocks, first answer wins: hardness below 0 refused (bedrock, command block); full cube or leaves accepted (answer 4); sand, gravel, stairs, fences, fence gates, cactus accepted; otherwise refused. Containers: the tile entity kinds Beacon, BrewingStand, Chest, Dispenser, EnchantmentTable, EnderChest, Furnace, Hopper, Note, Jukebox, and the blocks added since that extend these kinds (trapped chest, dropper, blast furnace, smoker, copper chests); any other container refused. Give a table test with one row per rule, including the refusals (bedrock, command block, spawner, a plain stone with a chest's tile kind). Done: cargo test for the table passes; contract-check clean for the magnet rules; levels 1 and 3 pass.

Size: ~60k tokens.
Covers: magnet_whitelists
Read first: spec Whitelists (`MagnetWhitelists`, `initTesters` at `OpenBlocks.java` 351, in preInit after the entity registrations)
Java: MagnetWhitelists#initTesters
Files: mods/openblocks/src/crane/whitelist.rs

## Comments

### 2026-12-31T01:16:13Z · @domain-builder

[domain-builder] partial: Rules for liftable blocks and entities are written and unit tested; not played yet
Files: mods/openblocks/src/crane/whitelist.rs
INTERIM. TEST: unit tests of the crane domain modules pass (cargo test crane: 18 passed, before two small later edits of magnet.rs and backpack.rs); clippy with -D warnings is clean for the domain and the hooks crate. NOT PROVEN IN THE GAME: the first native build is still waiting for the lock and no scenario has been played. Trial scenarios are in planning/mods/openblocks.contract/zz_crane.json, none seen passing yet.

### 2026-12-31T02:00:27Z · @domain-builder

[domain-builder] partial: What the magnet takes and refuses passes in the game for nearly every rule; an extended piston and a lifted player are unit tested or untested only
Files: mods/openblocks/src/crane/whitelist.rs
STATUS: partial. PASSED in run cr4: takes and puts back iron ore, glass, leaves, sand, stairs, a fence, a fence gate, a note block, a piston; leaves bedrock, a spawner, a shulker box, a door, a bed, a slab, a torch, a barrel and the mod's tank. Run cr6: takes a cow, a boat, a cart with a chest, a villager and an item, moves them with the magnet and lets them go; a burning furnace and a jukebox with its disc. Chests in cr4 and cr5. NOT PROVEN IN THE GAME: an extended piston (unit test only), the other listed containers (unit test only), lifting another player (the harness has one player). OPEN QUESTION, from memory and not checked against the Java: in 1.7.10 logs may have had another render type, and flat blocks such as slabs type 0; the port follows the conductor's answer 4 (full cubes only).

### 2026-12-31T02:00:28Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T02:02:18Z · @conductor

Committed; compared with MagnetWhitelists; taken and refused kinds played (crx3).
