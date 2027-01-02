---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-pull
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts-5', '@gravity-gun-contracts-6', '@gravity-gun-contracts-9', '@gravity-gun-contracts-10', '@gravity-gun-attack', '@gravity-gun-gun-3', '@gravity-gun-settings-2', '@gravity-gun-block', '@gravity-gun-find', '@gravity-gun-block-2', '@gravity-gun-pick']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Pull entities and blocks from a distance

pull.rs: each tick after holding, for each player on held.rs's pulling list: target within 10 or 15 blocks, an entity pulled or held, a block torn out by the supercharged gun. Use targeting::look_target and can_grab, gun::block_passes, flying_block::take_block and set_age, and the fuel functions; write none of them again. Done: builds; a unit test for the added velocity with both guns; the pull and grab_blacklist_tag scenarios pass, near pick up included (those the harness cannot set up are named in the notes).

Size: ~140k tokens.
Covers: pull, grab_blacklist_tag
Read first: spec Pulling, 2.5 Pull from a distance, Which blocks the gun takes, Blocks other mods forbid
Java: TickHandlerServer:221-361
Files: mods/gravrust_gun/hooks/src/pull.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T18:47:01Z · @hook-engineer

[hook-engineer] done: The guns pull entities from 10 or 15 blocks, and the supercharged one tears blocks out. Code, unit tests, check-mods and agent-gate pass; the pull and grab_blacklist_tag scenarios have not been played in the game yet (the conductor's run).
Files: mods/gravrust_gun/hooks/src/pull.rs, mods/gravrust_gun/hooks/src/lib.rs, mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/gun.rs, mods/gravrust_gun/hooks/src/held_model.rs
STATUS: done
HOOKS: server_tick (end of tick) -> hold::after_holding -> pull::tick: for each player on the pulling list, pulls the entity in sight, holds it within 4 blocks, or tears out a block (supercharged only). No new hook.
OTHER FILES: gun.rs has a new can_pay (checks fuel, takes none) and PICK_UP_SOUND is pub; hold.rs calls pull::tick, and find and distance are pub; held_model.rs is only reformatted, because agent-gate failed on its formatting from before this ticket.
BEHAVIOUR: a player no longer in the world goes off the list, as one without a gun does. For a torn out block fuel must be there first and is taken, on ticks that divide by 10, only once the block is out.
TESTS: 4 unit tests in pull.rs: velocity added by both guns, the way to the player, the fuel tick.
SCENARIOS: none of the 18 were run, as this role does not start the game. So 'the scenarios pass' in the ticket is still open, and I cannot say whether the harness can set all of them up. Play pull and grab_blacklist_tag, and the pulling ones in settings, keys_and_packets and gravrust_gun.
GAPS: none
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass

## Resolution

### 2026-12-28T18:47:02Z · @conductor

The guns pull entities from 10 or 15 blocks, and the supercharged one tears blocks out. Code, unit tests, check-mods and agent-gate pass; the pull and grab_blacklist_tag scenarios have not been played
