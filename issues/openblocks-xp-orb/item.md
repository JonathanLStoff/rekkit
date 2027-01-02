---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:xp-orb
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-filledbucket-tank', '@openblocks-filledbucket-tank-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: xp_orb_no_fly: the XP orb that does not follow players

The orb's tick is the vanilla physics without the player search: base entity update (fire, water), gravity 0.03 per tick, in lava it rises at vy 0.2 with random sideways speed and "random.fizz"; air drag 0.98; ground drag slipperiness x 0.98 on the horizontal axes; on the ground vy x -0.9 (bounce). It never sets a follow target (xp_orb_targeting: following set to none). Despawn at 6000 ticks; tracking 64 blocks, every tick, velocity sent. Same value, bounds and pickup as the vanilla orb. Done: the orb's scenarios pass at their levels.

Size: ~50k tokens.
Covers: xp_orb_no_fly
Read first: spec XP orb that does not fly (entity `xp_orb_no_fly`)
Java: EntityXPOrbNoFly, EntityXPOrbNoFly#func_70071_h_
Files: mods/openblocks/src/xp/xp_orb_no_fly.rs, mods/openblocks/hooks/src/xp/xp_orb_no_fly.rs

## Comments

### 2026-12-30T06:11:20Z · @domain-builder

[domain-builder] done: The orb that does not fly to players works and is drawn: it falls, lies still, burns in lava, is taken by a player who touches it, and keeps its worth through a save.
Files: mods/openblocks/src/xp/xp_orb_no_fly.rs, mods/openblocks/src/xp/liquid_xp.rs, mods/openblocks/hooks/src/xp/xp_orb_no_fly.rs, mods/openblocks/hooks/src/xp/xp_orb_look.rs, mods/openblocks/hooks/src/xp/mod.rs, mods/openblocks/hooks/src/lib.rs
STATUS: done
FILES: see files
TEST: cargo test (xp) 14 passed, clippy clean. Played: the contract's 4 scenarios 0 of 4 as written, because the engine refuses /summon of a declared entity without a UUID and drops NBT it does not know; the same 4 with corrected steps 4 of 4, plus the worth 700 kept through a chunk reload, and the display gone with its orb. Picture looked at: values 1, 50 and 2477 give the small, middle and large green to yellow orb of the vanilla sheet, as RenderXPOrb.
HOW: xp_orb_no_fly::spawn(host, level, at, value) in hooks/src/xp/xp_orb_no_fly.rs is what the XP shower calls (marked allow(dead_code) until then). The engine draws no declared entity on a client, so an empty, unsaved minecraft:item_display follows each orb and render_non_living_pre draws the orb in its place; its turn carries the picture's number, since a display's custom name is not sent.
DEFERRED: the orb does not fly into the player's body when taken (no call plays the take animation for a declared entity).
FOR A PERSON: the pickup and lava sounds, the pulse of the colour in motion.
SHARED FILES: none.
CORE-NEEDS: none

### 2026-12-30T06:42:48Z · @domain-builder

[domain-builder] done: The orb that does not fly to players works and is drawn; what is left is the contract's steps, which cannot pass as written, and the flight into the player when taken.
Files: mods/openblocks/src/xp/xp_orb_no_fly.rs, mods/openblocks/hooks/src/xp/xp_orb_no_fly.rs, mods/openblocks/hooks/src/xp/xp_orb_look.rs, mods/openblocks/hooks/src/xp/mod.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial, only because the token budget guard asks for it: the code is finished.
WRITTEN TWICE: a first copy (status done, same follow_ups) was no longer in the inbox. If it was collected, drop the follow_ups of this one.
TEST: unit tests and clippy pass. The contract's 4 scenarios: 0 of 4 as written, 4 of 4 with the corrected steps in the first follow_up. Also played: the worth 700 is kept through a chunk reload, and the display goes with its orb. Picture looked at: values 1, 50 and 2477 show the small, middle and large orb of the vanilla sheet.
HOW: xp_orb_no_fly::spawn(host, level, at, value) is what the XP shower calls (allow(dead_code) until then). The engine draws no declared entity on a client, so an empty, unsaved minecraft:item_display follows each orb and render_non_living_pre draws the orb in its place; its turn carries the picture's number.
DEFERRED: the flight into the player's body when taken.
FOR A PERSON: the pickup and lava sounds, the pulse of the colour in motion.
SHARED FILES: none.
CORE-NEEDS: none

### 2026-12-30T06:42:50Z · @conductor

Report filed, status not changed to done: issuectl close openblocks-xp-orb: Error: validation: issue openblocks-xp-orb already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-30T06:11:21Z · @conductor

The orb that does not fly to players works and is drawn: it falls, lies still, burns in lava, is taken by a player who touches it, and keeps its worth through a save.
