---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-modes-colours-mixing
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary: modes, uses, colours and crayon mixing (pure)

Pure Rust with unit tests: modes.rs holds the eight modes (cost, shape, inverted), the next mode (mod 8, wrap), the placement check (uses > 0 and uses >= cost), the uses after placing (creative keeps; survival subtracts and clamps at 0), and the float arithmetic that gives 10 block, 20 panel or half, 13 stairs, 6 inverted block, 10 inverted panel or half, 8 inverted stairs placements. colours.rs holds the 16 colours (rgb as the table) and crayon colour. mixing.rs holds the 3x3 check (every non-empty slot a crayon; uses < 1 not counted; at least 2 counted), the average colour (integer per channel), uses = count * 0.9, and the remainder uses - 1 (None at 0). Bad data (Uses, Mode, Color) clamps or refuses, never panics. Done: unit tests pass for every mode, the uses sums, the mixing table and the clamps.

Size: ~60k tokens.
Covers: imaginary_modes
Read first: spec imaginary_item
Java: ItemImaginary#PlacementMode, CrayonMixingRecipe
Files: mods/openblocks/src/imaginary/modes.rs, mods/openblocks/src/imaginary/colours.rs, mods/openblocks/src/imaginary/mixing.rs

## Comments

### 2026-12-30T12:07:36Z · @domain-builder

[domain-builder] done: Modes, uses, the 16 colours and crayon mixing as pure rules, all tested.
Files: mods/openblocks/src/imaginary/modes.rs, mods/openblocks/src/imaginary/colours.rs, mods/openblocks/src/imaginary/mixing.rs
TEST: cargo test (imaginary: all pass), cargo clippy --all-targets clean. Every mode's row, the round of eight, the uses sums (10, 20, 20, 13, 6, 10, 10, 8), creative, bad Mode and Uses (not a number, infinite, negative), mixing and its remainder are tested. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:36Z · @conductor

Modes, uses, the 16 colours and crayon mixing as pure rules, all tested.
