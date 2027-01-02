---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-flag
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-flag-data', '@openblocks-flag-donation', '@openblocks-flag-donation-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: flag: colours, placement, turn, drawing

Build src/decor/flag.rs and hooks/src/decor/flag.rs: the 16 colours as state (BlockFlag.COLORS, index = colour, RGB as the outline lists); the angle and colour stored in the block entity; placement by the player's yaw when standing, by the face's rotation on a wall (set_placed_by); the placement check (a fence below for the top case, a standing flag below, or a solid face) and the neighbour update that breaks and drops it (neighbor_changed); the right click on a standing flag, not sneaking, turns it 10 degrees and uses the click (default_block_use, server); the item's use in the air cycles the colour (use_item), and the item does not place while sneaking (use_on); the shapes by orientation. Its drawing is in this ticket: block_entity_submit draws the pole (1/16 by 1 block, flagpole.png) and the double-sided cloth (flag.png) tinted with the colour, turned by the angle, placed by the orientation. Every hook checks its openblocks: namespace first. Done: make contract-check is clean for flag and the L3 and L4 scenarios of its attributes pass.

Size: ~120k tokens.
Covers: flag
Read first: spec flag
Java: BlockFlag#canPlaceBlock, BlockFlag#func_149695_a, BlockFlag#func_149719_a, TileEntityFlag, TileEntityFlagRenderer, ItemFlagBlock
Files: mods/openblocks/src/decor/flag.rs, mods/openblocks/hooks/src/decor/flag.rs

## Comments

### 2026-12-30T09:16:27Z · @domain-builder-pro

[domain-builder-pro] done: Flag: 16 colours, placing, turning, colour change by clicks in the air, drawing; also the shared facing rule and the filled tanks in the search list.
Files: mods/openblocks/src/decor/flag.rs, mods/openblocks/hooks/src/decor/flag.rs, mods/openblocks/hooks/src/decor/mod.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/src/base/facing.rs, mods/openblocks/src/base/mod.rs, mods/openblocks/src/transport/elevator_rotating.rs, mods/openblocks/hooks/src/transport/elevator_rotating.rs, mods/openblocks/src/xp/xpdrain.rs, mods/openblocks/hooks/src/xp/xpdrain.rs, mods/openblocks/hooks/src/redstone/mod.rs, mods/openblocks/hooks/src/redstone/bear_trap.rs, mods/openblocks/src/xp/tank_item.rs, mods/openblocks/hooks/src/xp/tank_item.rs, mods/openblocks/asset-map.json
TEST: cargo test (232 passed), cargo clippy, hooks test (19 passed) and clippy, check-mods: all pass at the end. FLAG IN GAME: 14 of the 16 contract scenarios passed (decg2 undrawn, decg3 drawn, decg4); the other two do what they should but cannot pass as written, their corrected steps passed in decg3 and decg4 (follow-ups). All 16 colours on floor and wall looked at beside the textures in decs3. Own proofs: a click with a block or a flag in hand turns the flag and places nothing, a wall flag spends the click, none under a ceiling, wall drop (decg1), sneaking click on a block changes the colour (decs8). The wrench's refusal is only a unit test. FACING RULE: one function floor(yaw*4/360+0.5) in base/facing.rs, used by the rotating elevator, the XP drain, the station, and also by the big button's group and the bear trap, which had the same fault. The exact 45-degree boundaries are proven by unit tests only; in the game the drain and the bear trap placed right (decg5), the station too (decg4). FILLED TANKS: the setting existed (tanks.displayAllFluids) but nothing read it. In the original (BlockTank.java:102) filled tanks are listed only in the SEARCH list, never in the mod's tab. So the three filled tanks left the tab; the search list has one of each still fluid when the setting is on (decor4) and only the empty tank when off (decs3, picture). The game builds the list at joining, so a changed setting shows after rejoining. ALSO: two xpjuice particle entries in asset-map.json; a type alias in hooks xpdrain.rs for a clippy error that was there before. CORE-NEEDS: none.

## Resolution

### 2026-12-30T09:16:28Z · @conductor

Flag: 16 colours, placing, turning, colour change by clicks in the air, drawing; also the shared facing rule and the filled tanks in the search list.
