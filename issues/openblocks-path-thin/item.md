---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-path
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-path-data']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Path: thin selection box, no collision, side-solid placement, baked render variants

Build src/simple/path.rs and hooks/src/simple/path.rs: no collision (func_149668_a returns null), selection box 0.1 tall, placement only on a side-solid block below, the neighbour rule (drop and remove when the block below is no longer side-solid; neighbor_changed), not opaque, the recipe. Drawing: bake 16 model variants of the 10-box pattern and pick one per position by a hash of x, y, z; inventory uses variant 0; a plain cube or single box fails the contract. Done: contract-check clean; levels 1 and 3 pass, the drawing scenario included.

Size: ~80k tokens.
Covers: path
Read first: spec path
Java: BlockPath#func_149742_c, BlockPath#isValidLocation, BlockPath#func_149695_a, BlockPathRenderer#renderWorldBlock
Files: mods/openblocks/src/simple/path.rs, mods/openblocks/hooks/src/simple/path.rs

## Comments

### 2026-12-30T03:12:54Z · @domain-builder

[domain-builder] partial: The path's rules and hooks are written; the unit tests pass, but no build with them has succeeded yet (simple/ladder.rs stops it) and no scenario has been played.
Files: mods/openblocks/src/simple/path.rs, mods/openblocks/hooks/src/simple/path.rs
can_survive refuses a cell whose ground is not side-solid on top; update_shape turns the path to air when the ground below stops being so, which the engine's documentation says breaks it with its drops. The last build named no error in path.rs, only the one in ladder.rs (see openblocks-jaded-ladder), so later errors are still possible.

LEFT: a build; cargo clippy; contract-check; all 4 scenarios; a drawn picture.

The drawing scenario will probably fail for a reason of its own, see the follow_up.

### 2026-12-30T03:12:55Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T03:52:42Z · @domain-builder

[domain-builder] done: The path works: firm ground only, walked through, drops with its ground, drawn as scattered stones
Files: mods/openblocks/src/simple/path.rs, mods/openblocks/hooks/src/simple/path.rs
Played: 4 of 4 passed, but the drawing scenario passes without showing a path (see the follow_up). Looked at instead in a picture of my own (scenario removed): nine paths in daylight, separate low stones of different sizes with path.png, a different scatter in neighbouring blocks, a thin outline. Differs from the original by the plan: 16 baked scatters picked by position, not one seeded for each position. TEST: cargo test 49 passed, clippy clean for the domain crate; make check-mods and contract-check OWNER=domain-builder clean.

## Resolution

### 2026-12-30T03:52:42Z · @conductor

The path works: firm ground only, walked through, drops with its ground, drawn as scattered stones
