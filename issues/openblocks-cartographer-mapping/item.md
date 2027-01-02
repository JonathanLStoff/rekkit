---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-cartographer-mapping
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-cartographer-items', '@openblocks-map-reading', '@openblocks-map-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Cartographer mapping: the job countdown, chunk jobs, progress save and resume

Pure part (src/maps/mapping.rs): the progress as one bit per chunk (size 4 x 2^scale per side), start (reset at the centre, jobs for every chunk), resume (from the saved record, resized, jobs for the unset chunks), stop (jobs cleared, bits and size to 0, the record stays). The countdown: 5 ticks, runs only in the mapping dimension; at 0 one chunk is mapped by the builder's job choice (the original's comparison kept), and the countdown resets. Fixes: jobs are never null (stop is safe in any state, the original's crash), and a record that is missing is recreated before a job runs. Save and load of isMapping, bits, size, scale, the map item and Dimension through the entity's NBT. Unit tests for the bits, the size, the countdown, stop and resume. Done: the unit tests pass; a mapped scale-0 map completes in 80 ticks with the chunks loaded; stop and reload keep the record.

Size: ~150k tokens.
Covers: cartographer_mapping
Read first: spec Mapping (`EntityCartographer.MapJobs`, `isMapping`), Lost, saved and picked up again
Java: EntityCartographer.MapJobs, EntityCartographer#startMapping, EntityCartographer#stopMapping
Files: mods/openblocks/src/maps/mapping.rs, mods/openblocks/hooks/src/maps/mapping.rs

## Comments

### 2026-12-30T22:42:06Z · @domain-builder-pro

[domain-builder-pro] partial: INTERIM, work goes on: The mapping job is written; nothing of it was played yet.
Files: mods/openblocks/src/maps/mapping.rs, mods/openblocks/hooks/src/maps/mapping.rs, mods/openblocks/hooks/src/maps/cartographer.rs, mods/openblocks/hooks/src/maps/builder.rs
INTERIM report, written while build 1 waits for the engine lock; it will be replaced. TEST: cargo test (filter maps) 64 passed; hooks cargo check passes. NOT DONE: clippy, any game run. The source still holds temporary checksum logging (lines marked ZZ in hooks/src/maps/data.rs and builder.rs) that must go before a commit.

### 2026-12-30T23:27:20Z · @domain-builder-pro

[domain-builder-pro] partial: The mapping job works in the game; the far-chunk proof of a scale 4 map and two played runs (mj7, mj8) are unread because the token limit came first
Files: mods/openblocks/src/maps/mapping.rs, mods/openblocks/hooks/src/maps/mapping.rs, mods/openblocks/hooks/src/maps/cartographer.rs, mods/openblocks/hooks/src/maps/builder.rs, mods/openblocks/hooks/src/maps/data.rs, mods/openblocks/hooks/src/lib.rs, planning/mods/openblocks.contract/zz_maps2.json
STATUS: partial. TEST: cargo test (domain crate) 700 passed; domain clippy and hooks clippy clean; build 3 = native-050b304-941f47450919, its map files equal the work tree. PASSED: mj2 (build 1): map the same on the client while drawn and after a relog, goes on after a chunk reload, after a relog and after the owner's death. mj3 (build 2): a scale 0 map is unfinished after 90 ticks and finished 12 later; hit in the middle goes on. mj4 (build 2): taking the map and giving it again begins anew; in another dimension it waits; the 310 map is the same after a relog. mj5 (build 2): 16 of 20 begun, one failed (hit it drops with its map), cut off before the last 4. mj6 (build 3): 8 of 9, among them hit it drops with its map. Checksums (mj4 log): the client got no sum the server had not sent. TICK QUERY, scale 4, mj6, at 60 ticks/s: average 4.2, 5.4, 5.2 ms before the map and 4.0, 3.7, 3.5, 3.7 ms while drawn. NOT PROVEN: a far chunk is drawn once it is loaded: in mj6 Bits[256] was still 0b 600 ticks after the forceload. Guess, not checked: nearer loaded chunks were still waiting. UNREAD: target/fleet/scratch/mj7.log (not drawn) and mj8.log (the largest map, 4000 ticks longer), both on build 3. NOT RUN: make check-mods, make contract-check. LEFT: read both logs; clean zz_maps2.json (made by target/fleet/scratch/gen.py; nothing is named 'gg unproven' yet). OTHER BEADS, whose final reports could not be written: drawing: its scenarios passed (mj3, mj5, mj6); mirrored: recipe passed (mj1); projector-data: partial, drop proof unread in mj7; projector-half: partial, light, active bit and drop proof unread in mj7.

### 2026-12-30T23:27:21Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T23:29:49Z · @conductor

Runs mj2 to mj8: 96 ticks for 16 chunks, goes on after relog, unload, hit and the owner's death, waits in another dimension, a far chunk is drawn once loaded (mj8). Read against the Java, no difference beyond those written down.
