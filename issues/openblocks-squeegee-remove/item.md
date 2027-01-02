---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-squeegee
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-squeegee-data', '@openblocks-canvas-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Squeegee: remove paint from one side or all sides of a canvas

Build src/paint/squeegee.rs: use on a canvas removes the paint from the clicked side, or from all six sides when sneaking (the canvas's remove operation); plays openblocks:squeegee.use; use on any other block does nothing. Open question 3 (several stencils on one side) is not decided here: keep the original, only the top stencil drops, unless the spec says otherwise when you start. Done: levels 1 and 3 scenarios of squeegee pass; contract-check clean for squeegee.

Size: ~20k tokens.
Covers: squeegee
Read first: spec squeegee
Java: ItemSqueegee#func_77648_a, TileEntityCanvas#removePaint
Files: mods/openblocks/src/paint/squeegee.rs

## Comments

### 2026-12-30T12:08:16Z · @domain-builder

[domain-builder] partial: The squeegee cleans one side or, sneaking, all; the covered block comes back; two contract scenarios wait for the stencil item.
Files: mods/openblocks/src/paint/squeegee.rs, mods/openblocks/hooks/src/paint/squeegee.rs, mods/openblocks/hooks/src/paint/canvas.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test (370 pass) and clippy of the domain crate clean; hooks tests 20 pass; hooks clippy names two places only, both in files of others (hooks/src/gadgets/info_book_screen.rs:189, hooks/src/world/cannon.rs:243). Final build native-050b304-3c4455a1bca6. Contract squeegee.json, 6 scenarios: 3 pass as written (tt13, tt14), 1 is the recipe (see openblocks-squeegee-data), 2 not played: they use the stencil item. Proved instead: a stencil written by data merge drops with its pattern and is picked up (tt17), a log and a pillar come back with their axis (tt15). Cleaning all six sides by sneaking has a unit test only. SOUND for a person: openblocks:squeegee.use 1, 1 at the player. DEFERRED: the two scenarios (follow_up under openblocks-canvas-block).

## Resolution

### 2026-12-30T15:28:13Z · @conductor

Built; its scenarios pass, also with the stencil; only the top stencil drops, as in the original.
