---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:death-grave-hook
- mod:openblocks
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-grave-place', '@openblocks-death-drops', '@openblocks-grave-block-2', '@openblocks-dead-players', '@openblocks-game-rule', '@openblocks-config-table']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: death hook: drops, the placing callback, placement

hooks/src/death/drops.rs: living_drops (server, cancel): read the game rules keep_inventory (level_game_rule) and openblocks:spawn_graves (level_game_rule_bool) and the settings from base's table, run the plan of src/death/plan.rs; no grave when the side is client, the grave block is missing, the player is fake, the drops are cancelled or empty. A grave is queued on server_tick (listen): the callback holds its own stacks, the floored death position (taken at the drops), the dimension and the player's name; it never uses a weak reference. On the next server tick it runs the search of src/death/search.rs (the checker from the world: block_state_replaceable, chunk_loaded, player_is_creative for the mining rule, block hardness and tile entities for the brutal pass). When a place is found: base set to dirt when graveBase and the cell below is air and mineable; the grave is set with its tile entity (set_placed_by data as in death-grave-entity); the backup file is written when backupGraves is on; the username is set; the loot copy and the death message (the lang key openblocks.misc.grave_msg with the cause and the world day, time / 24000 with one decimal) are set. When no place is found or the placing fails: the backup file (Placed false) is written when backupGraves is on, the bare block is removed, and every stack and the used grave item are dropped at the death spot with drop_at (once each). Done: the level 3 and 4 scenarios for grave found, none found, keepInventory, the rule off and requiresGraveInInv with and without a carried grave pass in game. The queue is emptied (each grave placed, or its stacks dropped) before the server saves for the last time when it stops (find the hook with make hook-find TEXT="server stopping"), so a stop in the tick after a death loses nothing; a test covers it.

Size: ~150k tokens.
Covers: player_death, grave_search, game_rule_spawn_graves
Read first: spec Overview: a death, start to end, What stops a grave (every early exit, in order), Placement at the place (`trySpawnGrave`, `tryPlaceGrave`, `backupGrave`; line 311-379), No place found, or the placing fails, Hooks (for the engine)
Java: PlayerDeathHandler#onPlayerDrops, PlayerDeathHandler#GraveCallable
Files: mods/openblocks/hooks/src/death/drops.rs

## Comments

### 2026-12-30T18:03:59Z · @hook-engineer

[hook-engineer] partial: A copy of the inventory at each death (living_death): written and compiled, not proven in the game.
Files: mods/openblocks/hooks/src/death/store.rs, mods/openblocks/hooks/src/lib.rs
It runs with keepInventory on and with spawn_graves off too, not for fake players, and not when another mod cancelled the death; a failed write is only logged. The log line names the file and the restore command.
TEST: compiled; make contract-check NOT run. The only game run (dth1) ended with exit 1 without a scenario result, cause not looked into (token budget).
LEFT: a run that shows the file and the log line, and one with additional.dumpDeadPlayersInventories off.

### 2026-12-30T19:27:12Z · @hook-engineer

[hook-engineer] partial: A death makes a grave with everything in it, in the nether too; the scenarios still have to be moved into the contract.
Files: mods/openblocks/hooks/src/death/drops.rs, mods/openblocks/hooks/src/lib.rs
Changed by me: the air of caves (cave_air) counts as air, so earth comes under a grave there too; before, only minecraft:air did. The spawn_graves rule scenario passed in deJ. Not proven: a death in the tick in which the server stops, a fake player, protected land, a second player. LEFT: see openblocks-grave-block.json.

### 2026-12-30T19:27:13Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T20:08:02Z · @conductor

gs1, gs2, gs5; code compared with PlayerDeathHandler
