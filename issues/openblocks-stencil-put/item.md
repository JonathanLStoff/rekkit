---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-stencil
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-stencil-data', '@openblocks-canvas-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Stencil: put a pattern on a canvas side, icon bounds check

Build src/paint/stencil.rs: one stencil item whose pattern is a component (15 patterns in the creative list, one stack each); use on a block: when the isAllowedToReplace rule holds, the block becomes a canvas first; on a canvas, the pattern from the component (out of range returns false) goes on the clicked side through the canvas's use-stencil operation; when that returns true the stack loses one; returns true when the block is a canvas even if nothing changed; the icon with an out-of-range pattern shows the default icon (bounds checked). Loot: stencilLoot (base's setting, default off) adds each pattern to dungeon and mineshaft chests through base's loot injection if base provides it; otherwise a follow-up. Done: levels 1, 3 and 5 scenarios of stencil pass; contract-check clean for stencil.

Size: ~30k tokens.
Covers: stencil
Read first: spec stencil, Stencil patterns
Java: ItemStencil#func_77648_a, ItemStencil#func_77617_a, TileEntityCanvas#useStencil
Files: mods/openblocks/src/paint/stencil.rs

## Comments

### 2026-12-30T15:05:55Z · @domain-builder

[domain-builder] partial: A stencil laid on a canvas, a stone or a glass covers the clicked side, replaces another pattern and is used up; dungeon chests can hold stencils when switched on.
Files: mods/openblocks/src/paint/stencil.rs, mods/openblocks/hooks/src/paint/stencil.rs, mods/openblocks/hooks/src/paint/mod.rs, mods/openblocks/hooks/src/paint/canvas.rs, mods/openblocks/hooks/src/lib.rs
Played. Stencil contract: pstB as written 4 of 9; the other five passed with corrected steps, four in pstD, 'a canvas breaks and drops' in pbB (it failed in pstD, where the item was picked up before the check). Eight scenarios of the canvas group: canvas 'plain brush, no cover' (pstF) and the glass canvas one (pstE) passed as written; canvas 'same stencil', squeegee 'north side' (pstD), canvas 'sneak brush', 'squeegee sneak', squeegee 'sneaking' (pstG) passed with corrected steps; canvas 'plain click rotates': NOT passed in three plays (pstF, pdJ, pzC): the harness held the click 0.23 to 1.2 s and a held button turns the cover again. A cover turned by one click is seen in the pictures of pstG. LEFT: play it alone on a quiet computer. Proofs: no loot by default, loot when on (pstD), laid, turned, painted through, taken off, on glass (pstG, pictures looked at, all right). Changed in a file of the canvas beads: hooks/src/paint/canvas.rs, one #[expect(dead_code)] removed. Shared files were changed with the Edit tool only, own lines only. cargo test (485 passed), cargo clippy on the rules (no warning), make check-mods: pass. make hooks-cargo CMD=clippy: no error; its 4 other warnings are in files of other agents.

## Resolution

### 2026-12-30T15:44:27Z · @conductor

Built; all stencil scenarios pass; the last two (replace a pattern, turn from 3 to 0) in pq6 on a quieter computer.
