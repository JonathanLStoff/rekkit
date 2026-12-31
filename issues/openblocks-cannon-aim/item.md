---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-cannon
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-cannon-block', '@openblocks-item-projectile-3', '@openblocks-pointer-behaviour', '@openblocks-cannon-contract', '@openblocks-cannon-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Cannon: aim, fire, recoil state

Cannon behaviour: the synced targets and their easing each server tick (pitch 1/20, speed 1/20, yaw 3 degrees a tick), the NaN resets; the every-20-ticks shot of the first neighbour's whole stack (ItemDistribution order, all six sides); fireStack spawns entity_item_projectile at the centre with pickup delay 20 and the motion from pitch, yaw and speed, and plays openblocks:cannon.activate; trigger sends the smoke particles to the client and resets the recoil timer; setTarget with the lob scale clamp 20..75 and the trajectory; the clamps (speed 0..6.0, pitch -90..90, yaw -360..360) and the 128-block refusal. Pointing answers onPointingStart and onPointingEnd from base's pointer. Done: make contract-check is clean for cannon and its level 1, 3, 4 and 5 scenarios pass.

Size: ~150k tokens.
Covers: cannon
Read first: spec cannon
Java: TileEntityCannon#func_145845_h, TileEntityCannon#setTarget, TileEntityCannon#fireStack, TileEntityCannon#trigger, TileEntityCannonLogic#calculateTrajectory
Files: mods/openblocks/src/world/cannon.rs, mods/openblocks/hooks/src/world/cannon.rs

## Comments

### 2026-12-30T10:22:09Z · @domain-builder

[domain-builder] done: The cannon aims, turns, shoots a whole stack every 20 ticks and takes its target from the pointer.
Files: mods/openblocks/src/world/cannon.rs, mods/openblocks/hooks/src/world/cannon.rs, mods/openblocks/hooks/src/base/pointer.rs, mods/openblocks/hooks/src/lib.rs
PLAYED: of the 15 cannon scenarios 10 pass as written (runs wc1, wc2), the other 4 of cannon.json pass corrected (wf1, wf2), the fifth is the projectile's pickup delay (its report). Pointer: of its 3 cannon scenarios 2 pass as written, the third corrected (wf2).
AS THE ORIGINAL: only the target is saved; a loaded cannon stands at 45 degrees again and turns to its target. The new target counts at once for the server's pitch and yaw, a client turns there by 3 degrees a tick. Neighbours in the order down, up, north, south, west, east.
GUARDS: speed 0 to 6, pitch and yaw clamped, a target over 128 blocks away changes nothing (the message still comes). Where a shot cannot start the stack drops beside the cannon.
The clients hear of a shot by its time in the update tag (no payload): recoil and 20 puffs of smoke (4 large) there. For a person: openblocks:cannon.activate at 0.2.

## Resolution

### 2026-12-30T10:22:09Z · @conductor

The cannon aims, turns, shoots a whole stack every 20 ticks and takes its target from the pointer.
