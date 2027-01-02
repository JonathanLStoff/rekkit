---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-projector-hologram
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-projector-half', '@openblocks-map-reading', '@openblocks-map-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Projector hologram: height planes from the map, cache with frees, placement

Pure part (src/maps/hologram.rs): from a valid record, the planes: the terrain layer then the liquid layer, each pixel with a colour id not 0 goes to the plane of its height (liquid wins on the same pixel and height); one plane per height that has a pixel, at y = h / 64. Unit tests for the grouping and the winner. Hook part (hooks/src/maps/hologram.rs): the planes as quads over a DynamicTextureAtlas cell or one texture per map (no fixed plane count), through block_entity_submit at y + 1.0 in the block's rotation. The cache is one entry per map id, rebuilt when the record object changes, bounded, and an entry's quads and textures are freed when the record is replaced or unloaded (the original's leak is fixed). A map that is not valid draws nothing. Done: the unit tests pass, the hook part builds, and the hologram shows in the game without growing memory when the map is replaced.

Size: ~150k tokens.
Covers: projector_hologram
Read first: spec projector (hologram: `HeightMapRenderer`)
Java: HeightMapRenderer
Files: mods/openblocks/src/maps/hologram.rs, mods/openblocks/hooks/src/maps/hologram.rs

## Comments

### 2026-12-30T23:52:37Z · @domain-builder-pro

[domain-builder-pro] partial: Hologram planes, one texture per map and the cache are written; unit tests and hooks check pass; not yet played in the game.
Files: mods/openblocks/src/maps/hologram.rs, mods/openblocks/hooks/src/maps/hologram.rs, mods/openblocks/hooks/src/maps/data.rs, mods/openblocks/hooks/src/lib.rs
Interim report: the first build is running, no scenario of this bead has been played yet, so nothing is proven in the game. Trials: planning/mods/openblocks.contract/zz_proj.json, made by target/fleet/scratch/openblocks-projector-model/t1.py.

### 2026-12-31T00:39:05Z · @domain-builder-pro

[domain-builder-pro] partial: The hologram is written and its five scenarios passed in the game on build 2 (run pj8); the runs on the final build were played, but the budget ended before I could read their results.
Files: mods/openblocks/src/maps/hologram.rs, mods/openblocks/hooks/src/maps/hologram.rs, mods/openblocks/hooks/src/maps/data.rs, mods/openblocks/hooks/src/lib.rs, planning/mods/openblocks.contract/zz_proj.json
PASSED (seen), run pj8 on build 2: 'ee map lies as the land and each button turns it a quarter', 'ee water is half clear over the ground below it', 'ee it is shown again after a relog', 'ee a map drawn anew while it is shown changes', 'ee a number no map has shows nothing'. Compared by eye with a landscape of four towers and a pool from above and from two sides in pj3: not mirrored, no flicker seen in the still pictures.
BUILD: build 2 has the same hologram code as the final source except log::info instead of log::debug.
MEMORY, run pj5 on build 2, counted with dynamic_texture_budget in the log: 4096 images free before; after 20 changes between two maps 4094 (two textures); after both were out of sight 4096 and all 536870912 bytes free. In pj6 one map was made anew 18 times while it was shown and kept one texture.
FRAME TIME, run pj5, five projectors in view, two measurements each: scale 4: GPU 0.117 ms without, 0.130 with; median frame 1.18 and 1.05 ms without, 1.25 and 1.36 with. Scale 0: GPU 0.117 and 0.126. The scale-4 map had 44 planes: only the loaded chunks near the player were drawn, so a full scale-4 map is not measured.
LEFT: read target/fleet/scratch/openblocks-projector-model/pj10.txt (these scenarios on the final build).
DIFFERENCES: seen from below, lower ground hides higher ground (the original paints by height only). A map out of sight for 200 client ticks is freed and made again when seen.

### 2026-12-31T00:39:05Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T00:39:35Z · @conductor

Committed 305caa9f0. Five scenarios passed on the final build in pj10; compared with the Java. A full scale-4 map's drawing time is not measured.
