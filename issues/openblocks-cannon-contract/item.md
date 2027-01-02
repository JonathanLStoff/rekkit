---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:world-cannon-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Cannon: contract (writer A)

Write planning/mods/openblocks.contract/cannon.json (scenarios only) from the spec and the Java: every attribute of cannon gets a scenario at its level. Include placement only on a solid top, no collision, the every-20-ticks shot from the first neighbour stack, the pointing with the pointer item (start and end messages), the lob scale clamp 20..75, the speed cap of 6.0 blocks a tick, and the 128-block refusal. Done: make contract-check is clean for cannon.

Size: ~60k tokens.
Covers: cannon
Read first: spec cannon
Files: planning/mods/openblocks.contract/cannon.json

## Comments

### 2026-12-30T01:02:59Z · @test-smith

[test-smith] done: planning/mods/openblocks.contract/cannon.json written from BlockCannon, TileEntityCannon (tick, findStack, fireStack, setTarget, onPointingStart/End, calculateTrajectory), MetaPointer#onItemRightClick and the lang messages: 9 scenarios, 10 of 14 attributes covered; contract-check flags only 'in the contract, not in the port' plus 4 attributes that no step can measure.
Files: planning/mods/openblocks.contract/cannon.json
Scenarios: top placement and side refusal (L1), walk-through with no collision (L3), a shot of the whole first stack with redstone (L4: 16 cobblestone gone, 8 dirt left, an item entity appears), no shot without redstone (L4), empty neighbour gives no item (L3), pointer sneak-interact gives 'Selected cannon for targeting' and 'Pointed cannon at 0, 1, 2' (L3), model drawn after reload_chunk (L5, photo), recipe in the crafter (L1). NOT testable by any step, named for the report: (1) state: pitch 45 / yaw 0 / speed 1.4 and the 1/20 easing: the currentPitch/currentSpeed fields are not written to NBT, and no step reads them; the aim values from setTarget (lob scale, pitch, yaw, speed) are the same kind of value, so the lob clamp 20..75 is checked only by the message, not the number. (2) render range 32 and the aim line drawn only while holding the pointer: the held item changes the first-person hand, so a photo cannot isolate the line. (3) speed clamp 0..6.0 and the pitch/yaw clamps: not reachable: the pointer ray is 10 blocks (MetaPointer.java:31), and the largest speed it can ask for is about 1.6 (scale 75), so the clamp is an anti-crash guard only. (4) the 128-block refusal: not reachable by the pointer for the same reason. Also not checked: the sound openblocks:cannon.activate and the smoke (no step), the pickup delay 20 and the projectile's motion (the projectile flies for seconds; no step times it). The recoil keyframes: no step times a frame. Writer B folder not opened.

## Resolution

### 2026-12-30T01:02:59Z · @conductor

planning/mods/openblocks.contract/cannon.json written from BlockCannon, TileEntityCannon (tick, findStack, fireStack, setTarget, onPointingStart/End, calculateTrajectory), MetaPointer#onItemRightClick
