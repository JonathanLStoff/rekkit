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

# openblocks: corrected scenario: view normal

WHAT IT EXPECTS NEEDS GLASSES: without them a pencil block is solid but not seen (view solid_only), as TileEntityImaginary.is says for a player without glasses. Pencil glasses are put on first. Passed in img5. Paste: {"name": "the pencil places a block in the block state of mode 0 (shape block, view normal) [b]", "level": 1, "covers": ["registered with TileEntityImaginary and block item imaginary, TESR only (no block model), not opaque, hardness 0.3, cloth sound, place sound openblocks:crayon.place"], "steps": [{"equip": "openblocks:pencil_glasses", "slot": "head"}, {"hold": "openblocks:imaginary[custom_data={Uses:10.0f,Mode:0b}]"}, {"use": "openblocks:imaginary[custom_data={Uses:10.0f,Mode:0b}]", "on": [0, -1, 0]}, {"wait": 2}, {"expect_block": [0, 0, 0, "shape[^a-z]+block"]}, {"expect_block": [0, 0, 0, "view[^a-z]+normal"]}]}

## Resolution

### 2026-12-30T12:20:42Z · @conductor

Pencil glasses are put on first (TileEntityImaginary.is); passes in im1/im2.
