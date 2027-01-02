---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-map-record
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Map record: sizes, scale, states, save and stream form (pure Rust, unit tests)

Pure Rust (no world) for the map record: centre rounded to chunks (x >> 4 << 4), scale 0 to 4, two layers (terrain alpha -1, liquid -128), 64 x 64 pixels, the four states VALID, STUB, EMPTY and INVALID. Heights are kept in 16 bits (conductor's answer: below 0 counts as 0, above 255 kept), colours are MapColor ids 0 to 61. The sizes of the spec (blocks per pixel, chunks per side, coverage) are functions. A missing record is recreated with its two layers, and the shared EMPTY and INVALID values are never written. Unit tests for every size at scales 0 to 4 and for the states. Done: the unit tests pass; contract-check is not needed (no block or item).

Size: ~80k tokens.
Covers: map_record
Read first: spec The map record (`HeightMapData`, the world's saved data), Map size and scale (all numbers)
Java: HeightMapData
Files: mods/openblocks/src/maps/record.rs

## Comments

### 2026-12-30T20:08:46Z · @domain-builder

[domain-builder] partial: Record, sizes, states and byte form written; unit tests pass
Files: mods/openblocks/src/maps/record.rs, mods/openblocks/src/maps/squeeze.rs, mods/openblocks/src/maps/mod.rs
Record, sizes, states and byte form written; unit tests pass. INTERIM report, written while the first trial run (mapa) is still playing: nothing has been seen to pass in the game yet. It will be replaced.

### 2026-12-30T21:28:59Z · @domain-builder

[domain-builder] partial: The map record: sizes, two layers, heights in 16 bits, saved form.
Files: mods/openblocks/src/maps/record.rs, mods/openblocks/src/maps/squeeze.rs, mods/openblocks/src/maps/mod.rs
STATUS: partial (the token budget ended the work). LEFT: play again on build 3 or later: the drawn map with height 310 and water, once the mapping job draws (passed in mapc on build 2, whose temporary code drew it). TEST: cargo test (whole domain crate) 657 + 1 passed. In the game: run mapc (build 2, same record code, with temporary logging) drew a map whose middle is at height 310, highest 311, with 4 water pixels; checksum 4d3fe19dfbef4167 on the server, on the client, and on both after the world was closed and opened. DIFFERENT FROM THE ORIGINAL: a height is 16 bits (the original stores a byte): 256 to 319 are kept, everything below y 0 counts as 0. NOT PROVEN IN THE GAME: ground below y 0 (unit test only). DEFERRED: none. CORE-NEEDS: none.

### 2026-12-30T21:28:59Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:27Z · @conductor

Commit 7c26c0e0d. Sizes, scales and states covered by unit tests and by the data played in il1; code compared with HeightMapData.
