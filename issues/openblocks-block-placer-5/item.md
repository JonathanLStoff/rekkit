---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-block_placer-gui
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-block-placer-4']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Block Placer: 9-slot screen

The Block Placer screen: 176 x 167, title openblocks.gui.blockplacer, the 9 inventory slots in a 3 x 3 grid at (62, 18) with an 18-pixel step, the player's inventory at (8, 85) and the hotbar at (8, 143), slots that accept any stack (the container's RestrictedSlot rule), shift-click moves between the two halves through base's menu rules. Done: make contract-check is clean for block_placer and its level 2 scenarios pass.

Size: ~90k tokens.
Covers: block_placer
Read first: spec block_placer, For base
Java: GuiBlockPlacer, ContainerBlockPlacer
Files: mods/openblocks/src/world/block_placer_screen.rs, mods/openblocks/hooks/src/world/block_placer_screen.rs

## Comments

### 2026-12-30T09:27:09Z · @domain-builder

[domain-builder] done: Block Placer screen: 176 x 167, nine slots, drawn from the library sheet.
Files: mods/openblocks/src/world/block_placer_screen.rs, mods/openblocks/hooks/src/world/block_placer_screen.rs
TEST: cargo test (domain crate) 232 + 1 passed, clippy clean; make hooks-cargo clippy -D warnings clean. Played with corrected steps (runs wky1, wlast2): the same as the item dropper's. Picture with two stacks in it looked at (run wsc1).

## Resolution

### 2026-12-30T09:27:09Z · @conductor

Block Placer screen: 176 x 167, nine slots, drawn from the library sheet.
