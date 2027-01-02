---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-item_dropper-gui
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-item-dropper-4']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Item Dropper: 9-slot screen

The Item Dropper screen: 176 x 167, title openblocks.gui.itemdropper, the same slot layout as the Block Placer screen (3 x 3 at (62, 18), player inventory at (8, 85), hotbar at (8, 143)). Done: make contract-check is clean for item_dropper and its level 2 scenarios pass.

Size: ~90k tokens.
Covers: item_dropper
Read first: spec item_dropper, For base
Java: GuiItemDropper, ContainerItemDropper
Files: mods/openblocks/src/world/item_dropper_screen.rs, mods/openblocks/hooks/src/world/item_dropper_screen.rs

## Comments

### 2026-12-30T09:27:18Z · @domain-builder

[domain-builder] done: Item Dropper screen: 176 x 167, nine slots, drawn from the library sheet.
Files: mods/openblocks/src/world/item_dropper_screen.rs, mods/openblocks/hooks/src/world/item_dropper_screen.rs
TEST: cargo test (domain crate) 232 + 1 passed, clippy clean; make hooks-cargo clippy -D warnings clean. Played with corrected steps (runs wky1, wlast2): opens, slots at (62,18) to (98,54), inventory (8,85), hotbar (8,143), shift-click moves a stack in, a sneaking player opens nothing (OpenBlock.java:349). Picture looked at: title in the middle, Inventory at 73.

## Resolution

### 2026-12-30T09:27:18Z · @conductor

Item Dropper screen: 176 x 167, nine slots, drawn from the library sheet.
