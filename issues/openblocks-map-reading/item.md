---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-map-builder
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-map-record', '@openblocks-scaffold-openblocks']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Map reading and chunk jobs: heights, colours, job choice (pure Rust with unit tests; hook adapter)

The pure part (src/maps/builder.rs): the column scan of one pixel (2^s by 2^s columns from y 255 to 0; a column block counts when not air, its MapColor is not 0 and it is not in the blacklist), ground as the first non-liquid, liquid as the first liquid above the ground; ground colour by the most common, ties to the lower id; ground height as sum over the column count (integer division); liquid only when more than half the columns have it. Jobs: one bit per chunk, the jobs in chunk order, the nearest loaded chunk first, with the original's comparison of chunk and block units kept (conductor's answer). The hook adapter (hooks/src/maps/builder.rs) reads blocks with level_block_state, fluids with level_fluid_state, colours with map_color and air with block_state_is_air. Fix: a missing record is recreated before mapping (no index error). Unit tests for the scan, the colour ties, the liquid rule, the job order and resume. Done: the unit tests pass; the hook adapter builds.

Size: ~150k tokens.
Covers: map_builder
Read first: spec The builder (`MapDataBuilder`)
Java: MapDataBuilder#resetMap, MapDataBuilder#createJobs, MapDataBuilder#doNextChunk, BlockCount#average, ChunkJob#mapChunk
Files: mods/openblocks/src/maps/builder.rs, mods/openblocks/hooks/src/maps/builder.rs

## Comments

### 2026-12-30T20:08:42Z · @domain-builder-pro

[domain-builder-pro] partial: Scan, jobs and hook adapter written; unit tests pass, adapter compiles, not yet proven in the game
Files: mods/openblocks/src/maps/builder.rs, mods/openblocks/hooks/src/maps/builder.rs
Scan, jobs and hook adapter written; unit tests pass, adapter compiles, not yet proven in the game. INTERIM report, written while the first trial run (mapa) is still playing: nothing has been seen to pass in the game yet. It will be replaced.

### 2026-12-30T21:28:55Z · @domain-builder-pro

[domain-builder-pro] partial: Reading a chunk into the record, nearest chunk first.
Files: mods/openblocks/src/maps/builder.rs, mods/openblocks/hooks/src/maps/builder.rs
STATUS: partial (the token budget ended the work). LEFT: nothing calls run_job in the shipped mod until the mapping job is written; play a drawn map then. run_job(host, level, id, at, &mut Bits) draws one chunk; nothing in the shipped mod calls it yet, the mapping job of the next agent does (it carries an expect(dead_code)). Proven through a temporary call, now removed: runs mapb and mapc (build 2), 1.1 to 6.2 ms a chunk, middle 1.8 ms. In build 3 no map is drawn, so no build without the temporary call has shown a drawn map. NOT PROVEN IN THE GAME: columns below y 0, the Nether. DEFERRED: none. CORE-NEEDS: none.

### 2026-12-30T21:28:55Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:27Z · @conductor

Commit 7c26c0e0d. Heights, colours and nearest-first job order compared with MapDataBuilder, unit tests; drawing in the game is openblocks-cartographer-mapping.
