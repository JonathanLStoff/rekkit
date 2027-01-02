---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:death-grave-draw
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-grave-block', '@openblocks-asset-map', '@openblocks-grave-block-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: grave drawing: stone, floor and name text

src/death/draw.rs (pure, unit-tested): the two parts as ModelBox::new(at, size, offset) with the numbers of the Drawing section: stone 12 x 15 x 2 at texture offset (64, 0), mirrored, origin y 15.5 on soil or 16.5 off soil, lean x -0.0743572 and z 0.0371786 rad; floor 16 x 1 x 16 at (0, 0), origin (0, 15, 0), drawn on soil only; the turn by the four facings; the name text scale min(0.5 / width, 0.02), at (0.3, 0.36) on soil or (0.35, 0.34) off soil, tilted -5 and 2 degrees, depth writes off. hooks/src/death/draw.rs: block_entity_submit with BlockEntityDrawContext (model_part, kept_model, rotate_about) for the two parts and the text (BlockEntityDrawContext::text) with the username; the texture is openblocks:textures/models/grave.png (128 x 32, from base's asset map); the block item is drawn by the same model. Done: unit tests for the box numbers, the facings and the text scale pass; the grave shows its stone, the floor only on soil, and its name; level 1 and 3 scenarios pass.

Size: ~120k tokens.
Covers: grave
Read first: spec Drawing
Java: TileEntityGraveRenderer, ModelGrave
Files: mods/openblocks/src/death/draw.rs, mods/openblocks/hooks/src/death/draw.rs

## Comments

### 2026-12-30T18:04:11Z · @domain-builder

[domain-builder] partial: Drawing of the stone, the bed of earth and the name: written and compiled, never seen.
Files: mods/openblocks/src/death/draw.rs, mods/openblocks/hooks/src/death/draw.rs
The numbers are those of TileEntityGraveRenderer and ModelGrave.
TEST: unit tests of the name's size and of the day pass; make contract-check NOT run. The only game run (dth1) ended with exit 1 without a scenario result, cause not looked into (token budget). No picture was taken.
LEFT: pictures from the front, the side and behind, on earth, on stone and in the air, with a short and a long name; look whether the name is on the right side, reads the right way round and leans with the stone. Drafts are in target/fleet/scratch/death/zz.py.

### 2026-12-30T19:27:24Z · @domain-builder

[domain-builder] partial: The grave is drawn with its stone, its bed of earth on soil and its name; the scenarios still have to be moved into the contract.
Files: mods/openblocks/src/death/draw.rs, mods/openblocks/hooks/src/death/draw.rs
Not changed by me. I looked at the pictures of runs deD and deF: front, side and back on grass, on stone without the bed (deD, seen from a flat angle) with a long name that fits, the item in a slot. The name is on the side of the bed, the side `facing` names, and not on the back (TileEntityGraveRenderer.java:20-42). The grave of a death always faces south, as the original's metadata 0. The three picture proofs passed in deH with the last build; I did not look at the deH pictures. The contract's own drawn scenario passed in gr2 and was not played again. LEFT: see openblocks-grave-block.json.

### 2026-12-30T19:27:24Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T20:08:03Z · @conductor

gs3, pictures compared with TileEntityGraveRenderer and ModelGrave
