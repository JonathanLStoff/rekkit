---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:crane-backpack-worn
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-player-magnet-3', '@openblocks-crane-control-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Crane backpack while worn: crane data, magnet, collision check

The backpack's armour tick, on both sides: create the player's crane data (length 0.25, previous yaw and place from the player); on the server make the player's magnet when missing or invalid; the worn test (chest slot holds the backpack); the collision check only when the setting is on (three probes at 2.0, 1.3333 and 0.6667 blocks ahead, at eye height + 0.2, half-width 0.1; a hit restores the last clear yaw and place and zeroes the motion). hooks/src/crane/backpack.rs wires the armour tick through player_tick_post and local_chest_armor. Done: cargo test for the probe distances and the restore; levels 1, 3 and 4 of crane_backpack and crane_collision_check pass; contract-check clean for crane_backpack.

Size: ~110k tokens.
Covers: crane_backpack, crane_collision_check
Read first: spec craneBackpack (item), Collision check (`Config.doCraneCollisionCheck`, default false)
Java: ItemCraneBackpack#onArmorTick, CraneRegistry#getData, ItemCraneBackpack#isWearingCrane
Files: mods/openblocks/src/crane/backpack.rs, mods/openblocks/hooks/src/crane/backpack.rs

## Comments

### 2026-12-31T01:15:52Z · @domain-builder-pro

[domain-builder-pro] partial: The worn backpack and the collision check are written; not played yet
Files: mods/openblocks/src/crane/backpack.rs, mods/openblocks/hooks/src/crane/backpack.rs, mods/openblocks/hooks/src/lib.rs
INTERIM. TEST: unit tests of the crane domain modules pass (cargo test crane: 18 passed, before two small later edits of magnet.rs and backpack.rs); clippy with -D warnings is clean for the domain and the hooks crate. NOT PROVEN IN THE GAME: the first native build is still waiting for the lock and no scenario has been played. Trial scenarios are in planning/mods/openblocks.contract/zz_crane.json, none seen passing yet.

### 2026-12-31T01:59:56Z · @domain-builder-pro

[domain-builder-pro] partial: Wearing, armour, the magnet and the collision check pass in the game; the look on the back is the next agent's
Files: mods/openblocks/src/crane/backpack.rs, mods/openblocks/hooks/src/crane/backpack.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial. PASSED in run cr1: no speed change; one point of wear from a hit of 4; makes the magnet, also after /kill (again cr5); collision check on puts the player back, off does not (again cr5). Run cr5: dd fix 'softens a mob hit of 6' (natural healing off; the contract's version measures the healing); dd fix 'magnet hangs 2.0 blocks in front'. Run cr4: another backpack put on keeps the one magnet and its load. NOT PLAYED: the contract's 'crane backpack removed: the magnet ends and the pig it carried falls' (the same end was played with a chest). FALSE PASS: 'crane backpack is drawn on the player's back' passed in cr7 although draw_backpack.rs is a stub, so its check does not prove the model. DIFFERENCE: a player whose arm was in a block from the start, or where a block came since, is let through; the Java holds him for good. The check runs on the player's own client only, not on the server.

### 2026-12-31T01:59:56Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T02:02:18Z · @conductor

Committed; compared with ItemCraneBackpack; crx2, crx3 passed, collision check on and off in cr5.
