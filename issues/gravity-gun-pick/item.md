---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:entities-pick-up
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts', '@gravity-gun-contracts-2', '@gravity-gun-gun', '@gravity-gun-block', '@gravity-gun-find', '@gravity-gun-block-2']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Pick up a block or an entity, and fuel

gun.rs: block_passes(host, level, pos) (hardness and lists, also for the distance pull), can_take_block (that, mobGriefing for a zombie, and the shape), pay(host, holder, launch) (fuel, through rules: minecraft:glowstone_dust, or customFuelId with customFuel 1), and try_grab(host, living): target within 4 blocks, nothing hit puts a player on held.rs's pulling list, else take and hold it, with the sound gravrust_gun:pickup (0.3, 1). Fuel is taken last. Failure is silent. Done: builds; block_passes is public for the pull; the pick_up and fuel scenarios pass once the keys (the `other` part) call try_grab.

Size: ~130k tokens.
Covers: pick_up, fuel
Read first: spec Which blocks the gun takes, Picking up, Fuel counting
Java: EntityHelper#tryGrab
Files: mods/gravrust_gun/hooks/src/gun.rs

## Comments

### 2026-12-28T17:57:53Z · @hook-engineer

[hook-engineer] done: gun.rs has block_passes, can_take_block, pay and try_grab; it builds, but nothing calls try_grab yet, so no pick_up or fuel scenario has been played.
Files: mods/gravrust_gun/hooks/src/gun.rs
STATUS: done
HOOKS: none registered here; functions for the keys, the pull and the launch to call:
- block_passes(host, level, pos) (public, for the distance pull): hardness, grabBlockListIDs with the whitelist, #gravrust_gun:cannot_grab
- can_take_block (private): that, mob_griefing for a holder that is not a player, and the shape
- pay(host, holder, launch) -> bool (public): all or nothing from main slots 0-35; free for mobs, creative, keep_inventory and fuel off
- try_grab(host, living) -> bool (public): call it only while nothing is held; true when something is now held
GAPS: none
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; make hooks-cargo clippy -D warnings pass; make hooks-cargo test 29 passed (before a formatting-only change; clippy was run again after it)
NOT TESTED: the game was not started. The only new unit test is for reading a block state's properties; the host calls (tags, fuel slots, sound) are only compiled.
CHOICES:
- For a block the fuel is worked out first and taken after take_block succeeded, so a failed take costs nothing. If the slot write is then refused, the block is still held and a warning is logged.
- Beyond the Java: aiming at a fellow rider of the holder's own mount does nothing. The Java would hold that mount; it had one rider per mount, so it could not come up.
- mobGriefing is read as the game rule minecraft:mob_griefing; other mods' entity_mob_griefing listeners are not asked.
- lib.rs still has allow(dead_code), so the compiler does not report that try_grab, pay and block_passes have no caller.

## Resolution

### 2026-12-28T17:57:53Z · @conductor

gun.rs has block_passes, can_take_block, pay and try_grab; it builds, but nothing calls try_grab yet, so no pick_up or fuel scenario has been played.
