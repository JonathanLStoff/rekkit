---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-drawingtable
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-drawing-table', '@openblocks-paint-layers']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Drawing table: unprepared stencil to a chosen pattern

Build src/paint/drawing_table.rs: the block with its four facings and wood material; the block entity with one slot that accepts an empty slot or an unprepared stencil (base's item); craft(pattern) when the slot holds an unprepared stencil replaces it with a stencil of the same count and the chosen pattern (damage = pattern ordinal); with an empty or other slot nothing happens. The pattern index is kept by the GUI, not the block. Done: levels 1, 3 and 5 scenarios of drawingtable pass; contract-check clean for drawingtable.

Size: ~40k tokens.
Covers: drawingtable
Read first: spec drawingtable, Stencil patterns
Java: TileEntityDrawingTable#craft
Files: mods/openblocks/src/paint/drawing_table.rs

## Comments

### 2026-12-30T15:04:50Z · @domain-builder

[domain-builder] done: The drawing table keeps one slot for unprepared stencils, for players and hoppers from every side, and Draw turns the whole stack into stencils of the chosen pattern.
Files: mods/openblocks/src/paint/drawing_table.rs, mods/openblocks/src/paint/mod.rs, mods/openblocks/hooks/src/paint/drawing_table_screen.rs, mods/openblocks/hooks/src/paint/mod.rs
Played: pdI with a window, as written: Draw with an empty slot, Draw with a stone, left button wraps to BALLOON, right button fifteen times, a stone is refused: passed. pmF: persistence passed. pdB/pbB: hopper proof and refused stencil (corrected steps) passed. With corrected steps 'Draw with three' and 'the stencil the table made' passed in pzC; both had failed in pdI and pdJ because of the steps. Drop of the table with two stencils in it: passed in pbB; in pdH and pmF items had rolled out of the player's reach. pzD ran both drop proofs: both passed. The table has a tick that writes once: the engine gives a new block entity its slot with its first written tick, and the harness's insert says 'container is full' without it. cargo test (485 passed), cargo clippy on the rules (no warning), make check-mods: pass. make hooks-cargo CMD=clippy: no error; its 4 other warnings are in files of other agents.

## Resolution

### 2026-12-30T15:04:52Z · @conductor

The drawing table keeps one slot for unprepared stencils, for players and hoppers from every side, and Draw turns the whole stack into stencils of the chosen pattern.
