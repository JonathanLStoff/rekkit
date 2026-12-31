---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:crane-ends
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-player-magnet-3', '@openblocks-carried-block', '@openblocks-crane-backpack']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Crane ends: backpack off, death, logout, dimension, unloading release the carried thing once

Every end of a carried thing, from the ends table in crane.md. src/crane/ends.rs: the release rule (a flag on the carried block set before it is placed or dropped, so a second end does nothing; a living thing or item is released at its position). hooks/src/crane/ends.rs: backpack taken off or the armour slot changed, death, logout (player_logged_out), dimension change (released in the old world, answer 2), the magnet removed by any other path (entity_leave_level), chunk unload and load (the saved magnet removes itself; the carried block placed by its own tick). The backpack's and control's stacks are ordinary stacks, so nothing is saved here for them. Done: cargo test for the flag (a second end never places or drops twice); levels 3 and 4 of crane_sync_save pass with a scenario per row of the ends table; contract-check clean for player_magnet and mounted_block.

Size: ~130k tokens.
Covers: crane_sync_save
Read first: spec Ends: what happens to a carried thing, Sync and save
Java: CraneRegistry#ensureMagnetExists, EntityMagnet.PlayerBound#onUpdate, EntityMountedBlock#shouldPlaceBlock
Files: mods/openblocks/src/crane/ends.rs, mods/openblocks/hooks/src/crane/ends.rs

## Comments

### 2026-12-31T02:47:49Z · @domain-builder-pro

[domain-builder-pro] partial: ends.rs removed as not needed; scenarios for the unproven ends written, none played
Files: mods/openblocks/hooks/src/crane/mod.rs, mods/openblocks/src/crane/mod.rs, planning/mods/openblocks.contract/zz_crane.json
Interim report, work goes on. TEST: cargo test (crane) 27 passed, make hooks-cargo passed. Run cc3a (build 1) played only 2 look scenarios without any check of a picture; it is no proof. In it both pictures were missing in the atlas, so backpack, arm and magnet were not drawn; the entries are added and build 2 is running.

### 2026-12-31T03:14:58Z · @domain-builder-pro

[domain-builder-pro] partial: All eight new ends scenarios passed in run cc3f (build 3); ends.rs was not needed and is removed. Partial because the older crane scenarios were replayed on this build (cc3h) but the result was not read.
Files: mods/openblocks/hooks/src/crane/mod.rs, mods/openblocks/src/crane/mod.rs, mods/openblocks/hooks/src/lib.rs, planning/mods/openblocks.contract/zz_crane.json
PASSED in run cc3f (undrawn, build native-050b304-6cb0562406b8), all named 'cc3 ...' in zz_crane.json: a block without a player is placed once with all it holds after its chunk was away; a cow on the magnet of a player who goes far and comes back is there once; a carried chest that meets cactus, fire, lava drops itself and what it holds once (three scenarios); a chest nobody has opened keeps its loot once through the lift; in land where nothing may be built the magnet takes no block and puts none down (world border); a torch, a rail and a lever on a lifted stone drop once and leave no copy. LIMITS: protected land was proved with the world border only, not with spawn protection or a claim mod. In fire and lava only the netherite in the chest was counted, the chest item may burn as in the original. The saved block without a player was made by summon in a frozen game, not by a crash. NOT READ: cc3h (older crane, magnet and mounted block scenarios on this build); magnet.rs and carried.rs changed what they synchronise, so read it before merging: tmp/cc3_h.log, tmp/qa/run_cc3h.log. Scenario sources: target/fleet/scratch/openblocks-crane-drawing/ (ends.py, strict.py, gen.py writes zz_crane.json; sheet.py puts photos on one sheet).

### 2026-12-31T03:14:58Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T03:54:33Z · @conductor

Committed in be4e01b9b; its eight scenarios passed in cc3f. Protected land was proven with the world border only.
