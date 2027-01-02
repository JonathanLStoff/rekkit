---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:crane-control-clicks
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-player-magnet-3', '@openblocks-crane-control-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Crane control: clicks, lengthening, picking up and letting go

The control's hand clicks. src/crane/control.rs: the direction (shift control: sneaking at the click extends; off: every click flips it), the swing debounce (a swing within 5 ticks of the last accepted one is ignored), the pick order (entities first when canMagnetPickEntities, else a block when canMagnetPickBlocks), the pick box (grown 0.25 in x and z, one block lower), the pick cell floor(x), floor(y - 0.5), floor(z), the release refused for a block whose cell is not air. hooks/src/crane/control.rs: the held right click starts a use of 72000 ticks and, on the server each held tick with the backpack worn, moves the length by 0.1 (crane-smooth-move); the left click toggles the magnet on both sides (server does the pick); a left click on an entity does nothing; the item cannot harvest blocks; the icon choice (down, up, locked, detected) on the client. Picks and drops work only while the backpack is worn. Done: cargo test for the direction, the debounce and the pick order; levels 3 and 4 of craneControl and crane_magnet_pick_drop pass; contract-check clean for crane_control.

Size: ~150k tokens.
Covers: crane_control, crane_magnet_pick_drop
Read first: spec craneControl (item), Controls (the click table), Pick up and drop (`EntityMagnet.toggleMagnet`, `func_77659_a` is not used for it)
Java: ItemCraneControl#onItemRightClick, ItemCraneControl#onEntitySwing, EntityMagnet#toggleMagnet, EntityMagnet#detectEntityTargets
Files: mods/openblocks/src/crane/control.rs, mods/openblocks/hooks/src/crane/control.rs

## Comments

### 2026-12-31T01:15:58Z · @domain-builder-pro

[domain-builder-pro] partial: The control's two buttons and its pictures are written; not played yet
Files: mods/openblocks/src/crane/control.rs, mods/openblocks/hooks/src/crane/control.rs, mods/openblocks/hooks/src/lib.rs
INTERIM. TEST: unit tests of the crane domain modules pass (cargo test crane: 18 passed, before two small later edits of magnet.rs and backpack.rs); clippy with -D warnings is clean for the domain and the hooks crate. NOT PROVEN IN THE GAME: the first native build is still waiting for the lock and no scenario has been played. Trial scenarios are in planning/mods/openblocks.contract/zz_crane.json, none seen passing yet.

### 2026-12-31T02:00:03Z · @domain-builder-pro

[domain-builder-pro] partial: Left click (take, let go, 5 tick debounce) works in the game. Holding the right button did NOT move the line in any build played; the fix is written, linted and unit tested but never built or played
Files: mods/openblocks/src/crane/control.rs, mods/openblocks/hooks/src/crane/control.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial. TEST: cargo test crane 18 passed; clippy -D warnings clean for domain and hooks, both on the present source. The present control.rs and magnet.rs are in NO build: build 5 (the last allowed) was refused by the token budget. FOUND: in builds 1-4 the line never moved. The log of build 4 (run crq) showed on_use_tick arriving on the server with entity=None, because the engine names nobody for the acting player; the handler skipped every tick. Now it falls back to host.acting_player(). PASSED: run cr4: left click on a sheep does not hit it; picks nothing without the backpack; right click with no backpack makes no magnet; click over nothing, adventure mode, pick setting off. Run cr6: dd fix 'left click picks a pig up ...' (debounce; at tick rate 10, since a wait 2 lasts more than 5 ticks at the harness's 60 ticks a second). Run cr7: icon idle, detected, locked (the locked picture was looked at). NOT PROVEN, all need build 5: dd fix 'press while sneaking ...', dd fix 'with boringMode off ...', dd fix 'crane line lengthens to 10.0 ...', dd 'the control works from the left hand ...', dd fix 'icon is down while extending ...'. FALSE PASS: the contract's 'icon is down while extending and up while retracting' passed in cr7 only because sneaking moves the view; both its pictures show the idle icon. The second frame of manipulator_down and _up is the idle picture (they blink), so one photo proves nothing; the dd fix version takes three photos, which a person must look at. UNSTABLE: dd fix 'breaks stone by hand ...' passed in cr5 and failed in cr6 because the player takes the cobblestone up at once; rewritten to count the inventory, not played since. NEXT AGENT: run native_build.sh openblocks, then try.py openblocks cr8 'dd fix crane control press|dd fix crane control icon|dd fix crane line|dd the control works from|dd both items|crane control icon is idle' --drawn, then the undrawn rest again.

### 2026-12-31T02:00:03Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T02:02:18Z · @conductor

Committed; compared with ItemCraneControl; crx1, crx4, crx6, crx8, crx10 passed.
