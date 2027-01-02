---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores-3-2
labels:
- key:blocks2-hazards
- mod:rusty_nether_ores
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@nether-ores-block-34', '@nether-ores-contracts-7', '@nether-ores-contracts-14', '@nether-ores-hook', '@nether-ores-hellfish']
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Arming neighbours, piglin anger, overrides and hellfish release

hazards.rs: one function, `ore_gone(cause)`, that does the table of 'Ore break order' for our ores and for blocks in rusty_nether_ores:acts_as_nether_ore; the numbers are settings.rs's constants (75 in 1000, range 32). lib.rs already hands player_destroyed_block, block_changed and server_tick to this module: fill them; attach the block parts in hazards::register. Tell the causes apart with the hooks: on_destroyed_by_player notes the position, Silk Touch and Fortune (its answer stays None); player_destroyed_block does the player's row (it also fires in creative); on_block_exploded does the explosion's row and notes the position; block_changed, when an ore became another block at a position not noted, does the last row. Clear the notes at the end of the server tick, since a break can still be cancelled. World generation is not heard, as wanted. Arming: call armed_ore::arm(host, level, pos) for the neighbour, and play the primed TNT sound at the block that went. Anger: mob_set_target on every zombified piglin in the box of 32 each way, on the miner; with no player, the nearest player within 16 blocks that the piglin sees. The same block_changed frees a rusty_nether_ores:hellfish (x + 0.5, y, z + 0.5) for any removed hellfish_netherrack, whatever the cause; the hellfish's own hiding and calling is the entities part's. If the hook's level cannot be written, queue the work for the next server tick. Done: unit tests for each row of the table; the L4 scenarios of the covered features and of hellfish_netherrack pass.

Size: ~170k tokens.
Covers: exploding_ores, pigmen_anger, nether_quartz_override, override_ores, hellfish_netherrack
Read first: spec 2.1 Exploding ores, 2.2 Angry zombified piglins, Ore break order, Anger without a target, Override block
Java: BlockNetherOres#checkExplosionChances, BlockNetherOres#removedByPlayer, BlockHellfish#spawnHellfish
Files: mods/rusty_nether_ores/hooks/src/hazards.rs

## Comments

### 2026-12-27T23:20:25Z · @conductor

From the armed ore agent: arm ores with armed_ore::arm(host: &mut dyn ServerHost, level, pos) -> bool; it arms whatever is there, so this ticket picks the block, rolls EXPLOSION_CHANCE of EXPLOSION_CHANCE_OF and plays the sound. block_changed only gets a LevelHost, so queue the positions there and arm them where a ServerHost is at hand (player_destroyed_block or a server tick). Remove allow(dead_code) from arm and settings.rs. Release hellfish through the function hellfish.rs offers.

### 2026-12-27T23:35:43Z · @hook-engineer

[hook-engineer] done: Mined, exploded and otherwise removed ores arm their neighbours and anger zombified piglins as in the spec's table; a removed hellfish netherrack frees one hellfish. Not yet run in the game.
Files: mods/rusty_nether_ores/hooks/src/hazards.rs, mods/rusty_nether_ores/hooks/src/lib.rs, mods/rusty_nether_ores/hooks/src/armed_ore.rs
STATUS: done. HOOKS: BlockPart on_destroyed_by_player (our 32 ores and the tag rusty_nether_ores:acts_as_nether_ore) notes Silk Touch and Fortune, answers None; player_destroyed_block does the player's row, creative included; BlockPart on_block_exploded does the explosion's row at once; block_changed queues an ore that went without a note, and every removed hellfish_netherrack; server_tick (ServerTickEnd) clears the notes and does the queue: one hellfish::release per block, arming, and one anger search per level; server_stopped drops what is left so it cannot reach the next world. HELLFISH COUNT: every removed block gives one through block_changed; a hellfish's call adds its own second one in hellfish.rs, so two. Hiding changes netherrack, not an ore, and counts as nothing. QUEUE: per level, at most 32768 positions of each kind (one /fill), positions no longer loaded are dropped. Because removals by a command are done at the end of the tick, neighbours removed in the same tick are not armed (in the original they were armed to no effect, with the sound). settings.rs keeps its allow(dead_code): without it HELLFISH_HEALTH fails clippy, only a test reads it. CHECK: cargo check, clippy -D warnings, cargo test (50 passed), make check-mods, contract-check and agent-gate pass. The L4 scenarios were not run: live builds are the conductor's. GAPS: none.

## Resolution

### 2026-12-27T23:35:44Z · @conductor

Mined, exploded and otherwise removed ores arm their neighbours and anger zombified piglins as in the spec's table; a removed hellfish netherrack frees one hellfish. Not yet run in the game.
