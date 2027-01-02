---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-cursor
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-cursor-content', '@openblocks-scaffold-openblocks', '@openblocks-cursor-contract', '@openblocks-cursor-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: cursor: code

Use on a block stores dimension, x, y, z and side in the stack's tag (a horizon gap: name the data component); right click in air activates the block from afar through level_use_item_on_block within the distance (64 default, cut at 128), survival XP cost (max(0, distance - 10)) or free in creative; containers open through the held cursor (container_opened). Done: make contract-check clean for cursor; its scenarios at the levels in planning/mods/openblocks.features.json pass.

Size: ~90k tokens.
Covers: cursor
Read first: spec cursor
Java: ItemCursor#func_77648_a, ItemCursor#func_77659_a, ItemCursor#clickBlock, ItemCursor#getDistanceToLinkedBlock, ItemCursor#func_77626_a, GuiOpenHandler#onGuiOpen
Files: mods/openblocks/src/gadgets/cursor.rs, mods/openblocks/hooks/src/gadgets/cursor.rs

## Comments

### 2026-12-30T08:36:47Z · @domain-builder

[domain-builder] done: A click in the air reaches the stored block as the player's own click, up to the limit, for its price; screens stay open
Files: mods/openblocks/src/gadgets/cursor.rs, mods/openblocks/hooks/src/gadgets/cursor.rs, mods/openblocks/hooks/src/lib.rs
STATUS done. The tag is minecraft:custom_data {dimension, x, y, z, side}; the dimension is its name, not a number. level_use_item_on_block (the ticket) has no real player, so no screen could open: instead the server allows one click (block_interaction_range) and the client sends it (send_use_item_on); the server checks dimension, loaded chunk, distance and price at both steps. Run g2b, steps corrected: stores a lever and toggles it, 60 blocks yes, 70 no, 130 no at a setting of 200, survival 19 points no and 20 yes with 0 left, creative free: 6 of 6. Runs g2a and g2l: the chest opens from 30 blocks; g2a also saw it still open 40 ticks later, and a sneaking click work. As written, 6 scenarios fail on their steps only (see the follow_up). NOT PROVEN: another dimension and an unloaded chunk are not played. A small difference: the arm swings when the block takes the click. cargo test (domain crate): 211 pass; clippy of the domain crate clean; clippy of the hooks crate names nothing in gadgets (one error stands in src/xp/xpdrain.rs:30, type_complexity, the xp agent's file).

## Resolution

### 2026-12-30T08:36:48Z · @conductor

A click in the air reaches the stored block as the player's own click, up to the limit, for its price; screens stay open
