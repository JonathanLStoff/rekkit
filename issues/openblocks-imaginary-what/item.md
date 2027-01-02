---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-targeting
- mod:openblocks
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@openblocks-imaginary-who', '@openblocks-imaginary-block-4', '@openblocks-imaginary-block-3', '@openblocks-imaginary-block', '@openblocks-imaginary-block-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary: what each client may target (client_set_block)

Do this first in the game (early test): place a plain pencil and a crayon of another colour with no glasses; with client_set_block put the solid_only or ghost variant in place for this client only, check that the crosshair and the collision follow it (targeting, not just the drawing). If targeting does not follow, switch the same places to player_show_block (server, sent again after chunk_sent) and write that down. Then: client_set_block for solid_only or ghost when the helmet does not select the block; client_reset_block when it does; re-evaluated on a glasses change, client_block_changed and a chunk load. The server refuses a click or a break on a block the player cannot select, with the same rule. Done: in the game the crosshair and collision follow the rule for each helmet in the table (level 4), and the server refuses an unselectable click.

Size: ~80k tokens.
Covers: imaginary_targeting
Read first: spec imaginary_targeting, imaginary_visibility_rule
Java: BlockImaginary#func_149633_g, BlockImaginary#func_149731_a
Files: mods/openblocks/hooks/src/imaginary/targeting.rs

## Comments

### 2026-12-30T12:07:50Z · @domain-builder

[domain-builder] done: Which block a player can select follows his glasses, by a state sent to his client alone; shown in the game.
Files: mods/openblocks/hooks/src/imaginary/targeting.rs, mods/openblocks/hooks/src/lib.rs
ANSWER to the opening question: yes, for one block two players can get different collision, targeting and drawing. PlayerRef::show_block sends one block update to one client, so his client truly holds another state and its crosshair, outline and collision follow; the server gets the matching boxes per player through set_collision_exclusions; the drawing asks the client's own helmet. client_set_block would not do: it changes the picture only. PROOF, run img2: with no glasses the crosshair passed through a blue crayon block to the stone behind it; with blue crayon glasses it hit openblocks:imaginary at 1.96 blocks, and the outline is in the picture. NOT PROVEN: two players at once in one world (one player with and without glasses was played; the states are kept per player). DIFFERS: after a click or a change beside such a block the engine sends the true state again; I resend the player's own within 3 ticks, so for that moment his client may see it wrongly. A block's data changed by a command is read again every 5 ticks, within 16 blocks. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:50Z · @conductor

Which block a player can select follows his glasses, by a state sent to his client alone; shown in the game.
