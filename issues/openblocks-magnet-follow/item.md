---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:crane-smooth-move
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-crane-control-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Magnet follow and crane length: the smoothed flight (pure Rust)

Build src/crane/smooth.rs as pure Rust: the smoother (d = target - position per axis; a gap above the snap distance or below 0.01 snaps to the target and zeroes the motion; else a gap above the cutoff is scaled to the cutoff, then the move is motion + d times damp; server damp 0.5, cutoff 5.0, snap 128.0; client damp 0.25, cutoff 1.0, snap 8.0) and the crane length (0.25 to 10.0 in steps of 0.1 a server tick while extending or retracting, clamped exactly, decision 3). The collision move is passed in as a function so the file has no engine code. Unit tests: snap both ways, cutoff, damp arithmetic, the length clamp at both ends (10.0 reached, never 10.05), a 98-tick round trip. Done: cargo test for the unit tests passes; levels 1 and 3 of crane_length pass.

Size: ~60k tokens.
Covers: crane_length
Read first: spec Crane length (`CraneRegistry.Data`), Sync and save
Java: EntitySmoothMove.MoveSmoother#update, CraneRegistry#updateLength
Files: mods/openblocks/src/crane/smooth.rs

## Comments

### 2026-12-31T01:16:10Z · @domain-builder

[domain-builder] partial: Line length and the shared smoother are written and unit tested; not played yet
Files: mods/openblocks/src/crane/smooth.rs
INTERIM. TEST: unit tests of the crane domain modules pass (cargo test crane: 18 passed, before two small later edits of magnet.rs and backpack.rs); clippy with -D warnings is clean for the domain and the hooks crate. NOT PROVEN IN THE GAME: the first native build is still waiting for the lock and no scenario has been played. Trial scenarios are in planning/mods/openblocks.contract/zz_crane.json, none seen passing yet.

### 2026-12-31T02:00:24Z · @domain-builder

[domain-builder] partial: The magnet's following passes in the game; the line's length is unit tested only, because the held button never reached it in a build that was played
Files: mods/openblocks/src/crane/smooth.rs
STATUS: partial. TEST: unit tests pass (cutoff, damping, both snaps, clamp at 0.25 and 10.0, 98 ticks each way). The smoother is the cartographer's (src/maps/cartographer.rs), not written twice. PASSED in run cr3 and again cr5: dd fix 'catches up with a player moved 8 blocks', 'hangs 2 blocks ahead, its feet 1.05 above', 'follows the player's turn'. NOT PROVEN: the length in the game (see openblocks-crane-control-4). DIFFERENCE: the length stops at exactly 10.0; the Java goes to 10.05.

### 2026-12-31T02:00:25Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T02:02:18Z · @conductor

Committed; compared with EntitySmoothMove and CraneRegistry; line length played at both ends (crx4).
