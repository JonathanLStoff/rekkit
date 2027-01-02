---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: held_model.rs is not rustfmt-clean

make hooks-cargo MOD=gravity_gun CMD="fmt --check" wants the array in the test other_properties_are_left_alone on several lines. It was so before this ticket.

## Resolution

### 2026-12-28T19:44:38Z · @conductor

Same as gravity-gun-held-3: formatted.

### 2026-12-28T23:46:47Z · @conductor

held_model.rs is rustfmt-clean; the gate checks it. (The later partial reports filed here were about held things between levels, tracked in gravity-gun-held-2.)

## Comments

### 2026-12-28T23:34:02Z · @hook-engineer

[hook-engineer] partial: A held block now goes to another level as a copy with a handover, and is brought along when its holder is teleported far within a level. Unit tests and gates pass; not played.
Files: mods/gravrust_gun/hooks/src/crossing.rs, mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/hooks/src/held.rs, mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/lib.rs, mods/gravrust_gun/hooks/src/travel.rs
STATUS: partial (not built into a game, not played)
CAUSES: two different ones, both read from engine code, neither reproduced.
(1) Reload scenario, fairly sure: the chest is still HELD when the harness teleports the player 4000 blocks away. EntityRef::teleport_to on a declared entity does nothing and returns true. Our hold tick then set the whole way (4000) as its velocity. displace refuses more than 64 blocks, so once let go it hung, slowing down, and then flew off at up to 64 blocks a tick. No line of ours is on that path. Save and load of attachments looks right in the code (write_attachments / read_attachments, before the row exists), and in part_ggc5 the block was still counted after a reload.
(2) Trip, likely but not proven: teleport_to_level moves the row whole and at once (not from saved data, no queue) but leaves its id in the source level's persist.uuids; prune_entity_attachments, run every tick of a level, then drops BLOCK_STATE and our state. Our tick should then have logged a WARN 'its block no longer exists', which was not in the log. That is unexplained.
HOOKS: level_tick_post -> crossing.rs: copy in the target level, found again there a tick later, then the old one discarded in the source; neither moves or lands meanwhile. hold -> flying_block::bring: replaces a held block more than 10.5 blocks from the hold point by one at the holder's feet, same tick. held::move_to_hold_point sets no velocity for anything further off than that.
LOGGING: the log facade is connected by the code (the package pins the game's own log version, the game's logger takes any target), but no line of any mod was found in the logs I searched, so not proven live. The game drops everything below INFO: my earlier debug lines could never show. Branches of the trip and removals are INFO, losses WARN, instead of the debug asked for. A normal landing is still debug, so it does not show. If a trip shows no '... leaves for ...' line at INFO, the facade is not connected and console_log is needed.
RISKS: for a tick or so both copies exist; a crash or save then can store both. An unconfirmed copy is marked and removes itself on load, but a crash after the confirmation and before the old one is removed can leave two.
GAPS: the horizon follow_ups.
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate pass; clippy -D warnings pass; 98 unit tests pass (bookkeeping only, no engine calls). The version went to 0.1.11 while the checks ran, not by hand.

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._
