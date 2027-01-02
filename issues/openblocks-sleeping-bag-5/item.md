---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:sleep-sleeping-bag-return
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-sleeping-bag-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sleeping_bag: getting out, spawn and position restore on waking

Build the return path of the sleeping_bag: the Slot tag back to the hotbar slot (0-8) with the chestplate swap, else the inventory, else dropped at the feet; on waking, the Spawn tag restored only when stored and the Position tag restored exactly, each tag removed. The bag never sets a spawn point. Done: contract-check clean for sleeping_bag's return and spawn scenarios; levels 1, 3 and 5 pass.

Size: ~90k tokens.
Covers: sleeping_bag, sleep_bag_spawn_position
Read first: spec sleeping_bag
Java: openblocks.common.item.ItemSleepingBag#tryReturnToSlot, openblocks.common.item.ItemSleepingBag#getOutOfSleepingBag, openblocks.common.item.ItemSleepingBag#storeOriginalSpawn, openblocks.common.item.ItemSleepingBag#restoreOriginalSpawn, openblocks.common.item.ItemSleepingBag#storeOriginalPosition, openblocks.common.item.ItemSleepingBag#restoreOriginalPosition
Files: mods/openblocks/src/sleep/sleeping_bag_return.rs, mods/openblocks/hooks/src/sleep/sleeping_bag_return.rs

## Comments

### 2026-12-30T19:00:41Z · @domain-builder

[domain-builder] partial: Waking puts the bag and the earlier chest armour back exactly once; played for the cases a run can do.
Files: mods/openblocks/src/sleep/sleeping_bag_return.rs, mods/openblocks/hooks/src/sleep/sleeping_bag_return.rs
STATUS: partial, stopped by the token budget. Played in run kks2, build native-050b304-f412f31c983e, all pass: a chestplate comes back once at day; death with keep_inventory while asleep (kk4: all back, no teleport to the old place); a full inventory with the bag's slot taken (kk5: nothing lost, the bag lies at the feet); a bag that breaks (kk6: awake, the chestplate stays in its slot); another dimension and the Nether (kk7); a block set where they sleep (kk8: not woken inside it). Drawn: Leave Bed wakes and gives all back (kk9), run kkd (build native-050b304-d40446148dc7, made by another agent from this worktree) and run kkd2 on the last build. NOT PROVEN: death asleep without keep_inventory; by the code, bag and armour are then ordinary drops and go to the grave. A relog in mid sleep: see openblocks-sleeping-bag-4.

### 2026-12-30T19:00:42Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T19:20:29Z · @conductor

getOutOfSleepingBag and tryReturnToSlot compared; armour back once in every case, passed in ks3, Leave Bed in ks2.
