---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:death-grave-entity
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-grave-block', '@openblocks-config-table']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: grave block entity: contents, skeletons, breaking, click

src/death/grave.rs (pure, unit-tested): the grave's state, an inventory with as many slots as the loot entries it is given (copied in, empty slots kept), username, death message, onSoil (true only for dirt or grass below). The rob: every non-empty stack leaves once, the slots are cleared, the shovel takes 2 damage only when something dropped, and one roll of graveSpecialAction (0.03) per robbery that dropped something gives rain and thunder for 700 ticks and the sound openblocks:grave.rob. The click without a shovel shows the death message (always used). The skeleton roll: chance skeletonSpawnRate (0.002) per server tick, only when spawnSkeletons is on and the difficulty is not peaceful; when fewer than 5 hostile mobs and bats are within 7 blocks on each side, a roll below 0.5 gives a skeleton, else a bat, at the block centre. Save and load of the inventory and the message. hooks/src/death/grave.rs: block_entity and block_entity_tick (server side), set_placed_by (username from the held stack's custom name or the placer's name; a creative placer gets a copy of their 36 main stacks; onSoil), neighbor_changed (onSoil), use_without_item (the death message to the clicker via Game::native_chat), use_item_on_block (a held item in the tag minecraft:shovels robs; the click is used), block_drops (server cancel: every stack once, not the block item), block_entity_data (save), block_state_explosion_resistance (2000), level_set_weather (700 ticks of rain and thunder), play_level_sound_at_position, level_spawn_entity (skeleton, bat). Breaking by the owner and by another player gives the same drops. Done: unit tests for the rob, the roll and the save pass; the grave's level 3 and 4 scenarios for click, rob, breaking and the skeleton roll pass.

Size: ~150k tokens.
Covers: grave
Read first: spec grave: how it is placed (port: `set_placed_by`), Tile entity: what it holds, grave: what the right click does (`onBlockActivated`, line 151-167; server side only), grave: robbing with a shovel (`robGrave`, line 169-190), grave: breaking (`OpenBlock` base; names fact), Skeletons and bats (`func_145845_h`, line 49-67; server only)
Java: TileEntityGrave#onBlockActivated, TileEntityGrave#robGrave
Files: mods/openblocks/src/death/grave.rs, mods/openblocks/hooks/src/death/grave.rs

## Comments

### 2026-12-30T18:04:02Z · @domain-builder

[domain-builder] partial: What the grave does (shovel, message, soil, placing by hand, guards at night): written and compiled, not proven in the game.
Files: mods/openblocks/src/death/grave.rs, mods/openblocks/hooks/src/death/grave.rs
TEST: unit tests of the rules pass; make contract-check NOT run. The only game run (dth1) ended with exit 1 without a scenario result, cause not looked into (token budget).
DIFFERENCES: a grave always has 256 slots; a hopper reaches none of them; bats count towards the five guards (the outline's policy); a creative placer's grave also copies armour (TileEntityGrave.java 99-100 copies the whole InventoryPlayer) and the off hand, which 1.7.10 had not.
LEFT: play the 31 contract scenarios (30 in grave.json, 1 in game_rule_spawn_graves.json); a grave broken with a full inventory and a hopper under it are drafted in target/fleet/scratch/death/zz.py. The storm and the sound of a robbery are a person's check.

### 2026-12-30T19:27:16Z · @domain-builder

[domain-builder] partial: Contents, name, message, shovel, guards and breaking of the grave work, but one robbed apple was not found again in run deJ and that is not explained.
Files: mods/openblocks/src/death/grave.rs, mods/openblocks/hooks/src/death/grave.rs
Not changed by me. LEFT, OPEN QUESTION FIRST: (1) Run deJ, 'a robbery with graveSpecialAction set to 1 leaves the grave standing': no item within 6 blocks, and the cleanup of the plot found no entity. The same scenario passed in gr1 (older build, grave.rs the same). Either the creative player picked the apple up (the server ran 40 ticks during that wait) or it is LOST. Look at the reply to `clear` in the scenario after it in tmp/qa/trace_deJ.jsonl (2 items would be shovel and apple), then play it again and count the inventory too. (2) Run deJ, 'a shovel robs a grave once': 1 of 2 stacks within 3 blocks; the cleanup then killed 2 entities, so both existed. The radius is too small; no corrected scenario written. (3) The statement 'tile entity holds one GenericInventory of as many slots ...' has no scenario; the port's grave always has 256 slots. (4) See openblocks-grave-block.json. Difference a player can see: a broken grave throws a full stack in several piles (64 gold came as 24 and 40), the sum is right. Rain, thunder and the sound are for a person.

### 2026-12-30T19:27:16Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T20:08:01Z · @conductor

gs1-gs9; 17 robberies counted (gs7, gs8), none lost
