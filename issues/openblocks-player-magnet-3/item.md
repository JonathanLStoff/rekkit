---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:crane-magnet
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-magnet-follow', '@openblocks-carried-block', '@openblocks-crane-control-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Player magnet: bound to its player, follows, carries one rider

The magnet entity registered as entity id 708 (Player-Magnet, tracking 64, update 1, velocity on). src/crane/magnet.rs: the owner target (2.0 blocks ahead on yaw + 90, y at the head top minus the length, minus its own height) and the validity rule (owner alive, same world, backpack worn). hooks/src/crane/magnet.rs: created by the server's armour tick when missing or invalid, removed when invalid (its carried thing is released by the ends ticket, not here); size 0.5 x 0.5 grown to one rider; one rider, riding refused for sitting, dismount in water and use; spawn payload of the owner's entity id and isMagic false, bound on the client when the owner's entity loads; the follow through the smoother (crane-smooth-move) with entity_displace. Not saved: a loaded magnet removes itself on its first server tick. Done: cargo test for the target and the validity rule; contract-check clean for player_magnet; levels 1, 3 and 4 pass.

Size: ~150k tokens.
Covers: player_magnet
Read first: spec player_magnet (entity `EntityMagnet.PlayerBound`, id 708), Sync and save
Java: EntityMagnet.PlayerBound#onUpdate, EntityPlayerTarget#isValid, CraneRegistry#ensureMagnetExists
Files: mods/openblocks/src/crane/magnet.rs, mods/openblocks/hooks/src/crane/magnet.rs

## Comments

### 2026-12-31T01:16:17Z · @domain-builder-pro

[domain-builder-pro] partial: The player's magnet and what hangs on it are written; not played yet
Files: mods/openblocks/src/crane/magnet.rs, mods/openblocks/hooks/src/crane/magnet.rs, mods/openblocks/hooks/src/lib.rs
INTERIM. TEST: unit tests of the crane domain modules pass (cargo test crane: 18 passed, before two small later edits of magnet.rs and backpack.rs); clippy with -D warnings is clean for the domain and the hooks crate. NOT PROVEN IN THE GAME: the first native build is still waiting for the lock and no scenario has been played. Trial scenarios are in planning/mods/openblocks.contract/zz_crane.json, none seen passing yet.

### 2026-12-31T02:00:31Z · @domain-builder-pro

[domain-builder-pro] partial: The magnet appears, follows, carries and goes with its player in the game; the present source is a little newer than the last build played
Files: mods/openblocks/src/crane/magnet.rs, mods/openblocks/hooks/src/crane/magnet.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial, because magnet.rs was edited after build 3 (only the press of the right button) and not built since. PASSED in run cr1: exists only while worn; one after a relog; registered; an owner-less one removes itself. Run cr3 and cr5: hangs, follows, catches up. Run cr4: lifts a pig that moves with it; pig after a relog. Run cr5: carries one pig and lets it go; pig after the player's death. Run cr6: cow, boat, cart with a chest, villager, item. CHANGED EXPECTATIONS: a pig is lifted by 0.15, not 0.5 (EntityMagnet.java 78-117: the magnet's height grows by its rider); the magnet's place is read through a marker, as the engine shows no data of an entity it does not save. DIFFERENCES: the engine lets nothing ride an unsaved entity, so the load is put to the magnet at the end of each tick; a magnet ignores /kill (a command 1.7.10 did not have); a jump of more than 128 blocks makes a new magnet that brings the load. NOT PROVEN: a lifted player (also: he gets off by sneaking), what hangs on a magnet boarding something, two players. FOR THE DRAWING: magnet::SEEN on the entity has owner, load, over_something, extending, place now and a tick before.

### 2026-12-31T02:00:31Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T02:02:18Z · @conductor

Committed; compared with EntityMagnet; crx2 and crx3 passed. A lifted second player is only for a person.
