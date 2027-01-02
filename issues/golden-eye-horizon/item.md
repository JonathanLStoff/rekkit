---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# golden eye / horizon: the search for a village can pass over a nearer one

Seen in run ee6: 56 blocks beside a village at [12704, 544] /locate and the eye named one at [12224, 80], 670 blocks away. level_find_nearest_structure answers as /locate. The original takes the nearest. Strongholds are not affected.

## Comments

### 2026-12-31T02:49:24Z · @conductor

Decided: repair in the mod. Besides the search of 100 rings ask with radius 0 from eight points 16 chunks around the player and take the nearest: a village's cell is 34 chunks wide, so a neighbour's village close by is found. For the learning and the throw. Measure the time of one click.

### 2026-12-31T03:53:57Z · @domain-builder-pro

[domain-builder-pro] done: The eye takes the nearest structure: beside the 100-ring search it asks the eight places 16 chunks around for their own cells
Files: mods/openblocks/src/eye/golden_eye.rs, mods/openblocks/hooks/src/eye/golden_eye.rs, planning/mods/openblocks.contract/zz_left.json
STATUS done. Passed on the final build (native-050b304-1f60dcedb755) in ffm, and before in ffe and ffk: "ff4 needs villages: close beside a village in the next cell ..." (throw and learning). In ffe the timing log showed the 100-ring search alone naming [-800,0], the new code [352,288]. The contract scenario with goldenEyeDebug passed in ffk (build before, same eye code). TIME (one sample of a learning click with the default list, run ffe): the first searches together 84.1 ms, with the eight places 87.4 ms: 3.3 ms more. Most of it is the swamp hut (60 ms) and the two pyramids (11 ms each), as before. One throw to a village: 0.74 ms before, 1.98 ms after (ffe); 0.76 and 2.47 ms (ffb). So the eight are always asked. The timing log is out again. LIMIT: a structure farther than 16 chunks away can still be passed over for one farther still, as the ring search returns the first find of a ring. TEST: cargo test (domain crate) 870 pass; clippy of the domain crate clean, of the hooks crate one warning, not mine (crane/draw_line.rs:121, useless f64::from). DEFERRED: see above. CORE-NEEDS: none.

## Resolution

### 2026-12-31T03:53:57Z · @conductor

The eye takes the nearest structure: beside the 100-ring search it asks the eight places 16 chunks around for their own cells
