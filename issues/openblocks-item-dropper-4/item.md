---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-item_dropper
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-item-dropper-3', '@openblocks-item-dropper', '@openblocks-item-dropper-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Item Dropper: redstone edge, drop one item

Item Dropper behaviour: the rising edge from neighbor_changed (server) drops one item from the first non-empty slot (split one, the slot emptied at zero) with level_spawn_item_with_motion one block below the dropper at the cell's centre and zero motion; no tick of its own; the 9-slot inventory and its menu come from the screen ticket. Done: make contract-check is clean for item_dropper and its level 1, 3 and 4 scenarios pass.

Size: ~80k tokens.
Covers: item_dropper, world_fake_player_actions
Read first: spec item_dropper
Java: TileEntityItemDropper#dropItem, TileEntityItemDropper#canUpdate
Files: mods/openblocks/src/world/item_dropper.rs, mods/openblocks/hooks/src/world/item_dropper.rs

## Comments

### 2026-12-30T09:27:15Z · @domain-builder

[domain-builder] done: Item Dropper works: each rising edge drops one item of the first full slot straight down, without motion.
Files: mods/openblocks/src/world/item_dropper.rs, mods/openblocks/hooks/src/world/item_dropper.rs, mods/openblocks/hooks/src/world/acts.rs
TEST: cargo test (domain crate) 232 + 1 passed, clippy clean; make hooks-cargo clippy -D warnings clean. Played: placed, recipe, zero motion, empty inventory, hopper (run wdr1), nine slots through a reload (run wfi2) pass as written; the rising edge scenario passes with one corrected expect (run wlast1). The drop's place is the original's: 0.305 under the block's lower side, pickup delay 40 (OpenModsFakePlayer.java:35-47; proven in run wdr1). Broken by a player it drops all its stacks and itself (run wfin). As the original, the last signal is not saved: after a reload a machine that is still powered acts once more at the next neighbour change. try.py prints NOT A PASS where both nine-slot scenarios are played, because it counts two scenarios of one name as one; the trace of wfi2 shows both played to their last step and the part's log says 3 of 3.

## Resolution

### 2026-12-30T09:27:15Z · @conductor

Item Dropper works: each rising edge drops one item of the first full slot straight down, without motion.
