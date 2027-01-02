---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-dimensions
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@gravity-gun-contracts-9', '@gravity-gun-contracts-10', '@gravity-gun-zombies', '@gravity-gun-holding', '@gravity-gun-draw', '@gravity-gun-block-2']
closed: 2026-12-29
closed_by: conductor
---

# gravrust_gun: Held things through dimensions, logout, stop

travel.rs: entity_travel_to_dimension sets a travelling holder's pair aside, player_changed_dimension brings the held thing over and holds it again or lets it go with the drop sound, player_logged_out lets go and ends a pull, server_stopping clears every list. hold.rs: skip a pair set aside. flying_block.rs: move a block in flight to another level, all or nothing. Done: builds; the dimension_and_logout scenarios pass; no path leaves two copies or none of a carried chest.

Size: ~150k tokens.
Covers: dimension_and_logout
Read first: spec Other dimensions, leaving, stopping, Block in flight on Horizon, 2.15 Changing dimension, leaving, stopping
Java: ConnectionHandler#onPlayerChangedDimension
Files: mods/gravrust_gun/hooks/src/travel.rs, mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T19:20:15Z · @hook-engineer

[hook-engineer] done: Held things follow a player to another level, are let go on logout, and every list is cleared when the server stops. Builds, clippy and the gate pass; the 7 in-game scenarios have NOT been played (the conductor runs the game).
Files: mods/gravrust_gun/hooks/src/travel.rs, mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/hooks/src/lib.rs
HOOKS: entity_travel_to_dimension -> gives a travelling player's pair up to 100 ticks in which being apart does not let go (not for an End gateway, a cancelled travel or a non-player); player_changed_dimension -> brings the held thing to the hold point in the new level and keeps it held, else lets go with the drop sound; player_logged_out -> lets go and ends a pull; server_stopping -> clears every list; server_tick (hold.rs) -> asks travel::stays_held before letting go. flying_block::move_to_level spawns the new block entity with the same state and data, checks it is in the world, then discards the old one; on any failure the old one stays as it was. The hold point's chunk is loaded first (level_load_chunk, blocks the tick). While set aside, a pair still in one level is held as usual, so a travel another mod cancels does not freeze it; in that case letting go by itself (gun put away, holder dead) can come up to 100 ticks late. If the thing's old chunk is already unloaded on arrival it is not found: it stays saved there and is let go with the sound. A held thing that is a player arrives a tick later, so that pair gets another 100 ticks. CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; hooks clippy -D warnings clean; 76 hook unit tests pass (4 new, on the waiting only: the moves between levels need the game). GAPS: none that blocks this. TO PLAY: the 7 dimension_and_logout scenarios (L2, L5, and their B variants).

### 2026-12-28T21:41:02Z · @subagent

[subagent] partial: The held thing could not be found once its holder had changed level, because the engine only finds entities in the level in place; pairs are now held and sent on from their own level's tick. Not played yet.
Files: mods/gravrust_gun/hooks/src/travel.rs, mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: partial until played
CAUSE (from the engine's code, not seen in a running game; very sure of 1 and 2):
1. LevelRef::entity_by_uuid answers None for any level but the one in place (native_entity_refs.rs level_entity_by_uuid). player_changed_dimension runs with the Nether in place, so find(chest) was None, bring() gave up and the pair was let go.
2. ServerTickEnd runs with the first ticking level in place, the Overworld when it ticks (levels.rs tick_server_body). A holder in the Nether was not found there, so the pair would have been let go even after a good arrival.
RULED OUT: both hooks are told for a command teleport, travel first; move_to_level was never reached (its warning would have been logged); the ticket is not the cause.
HOOKS: level_tick_post -> holds each pair in the tick of the thing's level, sends the thing after a holder who is elsewhere. entity_travel_to_dimension -> starts the trip, holds the chunk left with a runtime-only ticket. player_changed_dimension -> only notes the arrival. server_tick -> time limits, lets go of things found in no level for 2 ticks.
The flying block now moves by entity_teleport_to_level (the engine's code moves a general entity whole, id, UUID and attachments); move_to_level is gone.
A held player who dies during the trip is let go at that tick.
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; hooks tests 88 pass
The version is 0.1.10 in 4 manifest/lock files: not edited by hand, changed while the checks ran.

### 2026-12-29T04:32:06Z · @conductor

Correction to the closing comment: the live scenarios change level by command only (/execute in ... tp). No trip through a real Nether portal has been played yet; a hand-driven one is queued with the next build, and its result will be noted here.

### 2026-12-29T04:46:15Z · @conductor

Played by hand in the live game: a holder walking through a real Nether portal and back takes a held chest (with contents) and a held pig along, both ways. A pig that alone touches the portal stays held, and goes through once let go.

### 2026-12-29T06:01:24Z · @hook-engineer

[hook-engineer] blocked: The engine's /execute in <level> run tp does not move a declared entity at all, though it says it did: the held chest never left. No hook is asked, so the mod cannot mend it. No code changed.
STATUS: blocked on the engine. No file changed. Status is not 'done', as asked, because the expected behaviour is not there.
CAUSE (read in the engine at 241c96ae1f, fits hand6.log, not traced live): the command never moves the block, so neither the 10.5 bring nor the note of the common level takes it back.
1 '/execute in minecraft:the_nether run' puts the Nether in place (administration/commands/execute.rs with_source, enter_command_level).
2 /tp then calls teleport_general_tree_across (entities/general.rs:1134), which takes self.dim, the level in place, for the entity's own level. That is the Nether, the same as the destination, so it answers false: nothing to do. Other kinds are looked up in the level that holds them (in_target_level), which is why the pig goes.
3 /tp falls back to a move within the level, and place_teleport_in_level does nothing for Target::General (administration/commands/mod.rs:1734). The feedback says 'Teleported' all the same.
hand6.log fits: the same UUID, at the hold point, still held. A copy brought back would have a new UUID.
WHY NOT IN THE MOD: the teleport_command hook is skipped here, because teleport_command_target needs target_position, which finds a declared entity only in the level in place. entity_travel_to_dimension is not asked either. Only reading the text of commands (player_command, console_command, command_block_command) is left: neither small nor safe.
FALLING BLOCK sent the same way: not moved either; it goes on falling and lands in its own level with its contents. So 'given back' never ran in this test, which is why it was not seen. It is for a teleport that does move the entity, and is still unproven live.
CORRECTION: my earlier report said this command moves the row and loses the attachments. For this form that was wrong.
HOOKS: none changed.
GAPS: the horizon follow_up.
CHECK: not run again, no code changed; agent-gate, check-mods and 107 unit tests passed on this code before.
BY HAND, a form that by reading does move the block and so tests the mod's part: from a player in the Overworld, with a marker in a loaded Nether chunk (/execute in minecraft:the_nether run summon minecraft:marker 3.5 102 5.5 {Tags:["goal"]}), hold the chest and run, without 'execute in': /tp @e[type=gravrust_gun:block,limit=1] @e[tag=goal,limit=1]. Expect: let go without a sound, a chest with 5 diamonds in the Nether, no gravrust_gun:block left, and in the log 'was taken to another level', and 'given back: true' if the engine dropped the attachments. The same with a falling block.

### 2026-12-29T06:15:55Z · @hook-engineer

[hook-engineer] partial: A block in flight is never discarded because its data cannot be read, and what it carries is kept in memory too, for the engine drops its attachments after a teleport to another level. The mod's log lines now go to the game's log. Not played yet.
Files: mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/hooks/src/block_look.rs, mods/gravrust_gun/hooks/src/lib.rs, mods/gravrust_gun/hooks/src/logging.rs
STATUS: partial (not played).
FAULT 1, what is read in the engine: general.rs:1292 lists a declared entity's id in its level's persist.uuids. teleport_general_tree_across moves the row but leaves that entry, and at the old level's next tick prune_entity_attachments (modding/mod_api_host.rs:88) finds the id listed and not alive there, and drops its attachments, which are kept by id for all levels. That fits hand9: whole right after the command, lost at the first tick. The old tick() then had two branches that discard on unreadable data. NOT established: why the give-back from memory did not save it (it looked up by UUID only, and dropped the block if writing the attachments back failed); the log lines will now tell.
FIX flying_block.rs: what a block carries is kept in memory too, found by UUID or else by entity id, and used as it is when the attachments are empty, unreadable or cannot be written; flight age likewise. Nothing is discarded on unreadable data any more: it stays where it is, one warning, and after 6000 ticks a second warning, removal, and its contents thrown out if known. land() discards the entity first and no longer needs to read the attachments; if the discard fails it does not land. A stop between the teleport and the new level's first tick can still lose it.
SAME PATTERN elsewhere: crossing start, bring and the display now use the memory copy too. The other discards (replaced, stray copy, below -500) need data that was read. None other found.
FAULT 2: our dll holds its own compiled copy of the log crate (its text names launcher/cargo/registry/.../log-0.4.35), so the game's logger is never set for it and every line is dropped. No other mod in this repo does it differently. FIX logging.rs: our copy gets a logger that keeps the lines (500 at most) and the server writes them with Messages::console_log, as '[gravrust_gun] ...', at the end of each server tick phase and when stopping. By reading that reaches latest.log and c.log. Lines from before a world is open, bad settings values included, appear once it runs. A window on another machine's server writes none of its own.
HOOKS: general_entity_tick, server_tick, server_stopping, register.
CHECK: agent-gate pass, check-mods pass, 111 unit tests pass (4 new). Version files changed by the checks, not by hand.
BY HAND: 1) hand9 again: held chest, /tp to the marker, step tick by tick: the block stays, then falls, a chest with 5 diamonds in the Nether, no item, no gravrust_gun:block. Also with a falling one. 2) latest.log: '[gravrust_gun] first gravrust_gun:block: entity ... is shown by ...', after the tp 'had lost what it carries: given back', 'was taken to another level'. If the block waits, the warning 'carries nothing that can be read: it waits there' says so. 3) A bad settings value and grabBlockListIDs = "nope": both warnings after the world opens. 4) An ordinary drop, throw and portal crossing of a full chest as before.

### 2026-12-29T06:15:56Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-29T06:36:06Z · @hook-engineer

[hook-engineer] partial: 'given back' is logged once per block, and no other line of ours that I found can repeat each tick. Not played yet.
Files: mods/gravrust_gun/hooks/src/logging.rs, mods/gravrust_gun/hooks/src/lib.rs, mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/hooks/src/crossing.rs, mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/block_look.rs
STATUS: partial, needs a run in a new build.
HOOKS: logging::first_time(what, which): a line said once per thing until the server stops. Used for: given back; could not be brought; could not be removed though replaced; not let in; does not land yet. The 'removed' lines and the portal line now come only after the block is really gone. The 'display may stay behind' line is said once per game.
BEHAVIOUR: unchanged, only when lines are logged.
GAPS: none.
CHECK: 113 unit tests pass; agent-gate pass; check-mods pass (v0.1.18, version bump made by the checks).
BY HAND: repeat the marker teleport, 'given back' must appear once per block. Settings: config/gravrust_gun-common.toml and config/gravrust_gun-client.toml in the game folder; the engine rereads a file about a second after its text changes, not on /reload.

### 2026-12-29T06:36:06Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-29T06:52:43Z · @hook-engineer

[hook-engineer] partial: A block on its way to another level can no longer be taken or sent twice, an unreadable replaced.txt is kept, and a held unknown block keeps its count. The per-tick reading of what a block carries is left as it was. Not played yet.
Files: mods/gravrust_gun/hooks/src/crossing.rs, mods/gravrust_gun/hooks/src/travel.rs, mods/gravrust_gun/hooks/src/targeting.rs, mods/gravrust_gun/hooks/src/gun.rs, mods/gravrust_gun/hooks/src/replaced.rs, mods/gravrust_gun/hooks/src/flying_block.rs
STATUS: partial, not played.
HOOKS: 1. crossing::start refuses a block that is crossing::frozen; a crossing of the same block that has not begun gives way to the new one. targeting::can_grab, entity_to_hold (mounts) and try_launch leave frozen ones alone. 2. replaced: a failed read is remembered; at the stop the file is read again and merged, or left untouched with one error line; damaged bytes no longer make it unreadable. 4. bring carries the unknown-block count over.
LEFT: 3. The age is in the same attachment as the block entity's data and is written each tick, so the data is copied anyway. Avoiding it means moving age, stopped and copy out of the attachment and rewriting the recovery path that was just proved live: not small.
GAPS: no log call for the client host, see the follow_up.
CHECK: 115 unit tests pass; agent-gate pass; check-mods pass (v0.1.19, version bump made by the checks).
BY HAND: hold a chest through a portal and back; launch and drop right after arriving; if possible a second player grabs the block left behind.

### 2026-12-29T06:52:43Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T19:20:15Z · @conductor

Held things follow a player to another level, are let go on logout, and every list is cleared when the server stops. Builds, clippy and the gate pass; the 7 in-game scenarios have NOT been played (the

### 2026-12-29T04:31:12Z · @conductor

Held things follow their holder between levels, on portals and /tp, once each way with their contents; let go on logout (suite ggd, both dimension scenarios with a chest and with a pig).

### 2026-12-29T06:45:23Z · @conductor

Proved live on build 7f5210bf7ef3: a held chest sent to the Nether by /tp lands with its 5 diamonds (4 of 4); the mod's lines reach latest.log; all eight kinds of bad settings value are warned of (hand10, build 26071c0253fa).

### 2026-12-29T08:06:26Z · @conductor

Proved live: chest to the Nether by /tp (4 of 4), crossings with chest and pig, logouts 0, 2 and 4 ticks into a crossing, standing on a held block (builds 437cca7302a9 and 91526063bd19).

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._

## Reopen Notes — 2026-12-29

_Add rationale for reopening here._

## Reopen Notes — 2026-12-29

_Add rationale for reopening here._
