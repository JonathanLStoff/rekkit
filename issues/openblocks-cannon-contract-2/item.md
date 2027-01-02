---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:world-cannon-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Cannon: contract (writer B)

Write planning/mods/openblocks.contract_b/cannon.json (scenarios only) from the spec and the Java, independently of writer A: every attribute of cannon gets a scenario at its level. Include no shot without a stack (the timer keeps going), the recoil over 12 ticks, the NaN reset of pitch and yaw, and the whole-stack shot. Done: make contract-check is clean for cannon.

Size: ~60k tokens.
Covers: cannon
Read first: spec cannon
Files: planning/mods/openblocks.contract_b/cannon.json

## Comments

### 2026-12-30T01:04:42Z · @test-smith

[test-smith] done: cannon contract (writer B) written: 10 scenarios from the Java (func_145845_h tick, fireStack, setTarget, calcMotionFromAngles) and the spec: no-stack timer, default aim landing about 50 blocks south, default state, whole stack every 20 ticks with redstone, pointer messages, pointed aim landing about 9 to 10 blocks south, refusal beyond 128 blocks, aim line only while holding the pointer, placement on top, crafting recipe. check_b reports only the untested attributes listed below.
Files: planning/mods/openblocks.contract_b/cannon.json
Untested attributes (no step can measure them): (1) 'no collision box ... selection bounds 0.3..0.6 x 0.0..0.7 x 0.3..0.7' (L3): a player walking through is not a step; the outline box belongs in the block's shape field (writer A's file). (2) 'the speed is clamped to 0..6.0 ... pitch to -90..90, yaw to -360..360; NaN resets as the tick does' (L3): the clamp needs a target 128 blocks straight below (no such height in a patch), and a NaN cannot be made by any step; the Java's own NaN reset is in func_145845_h. (3) 'model and aim line ... recoil over 12 ticks ... 200 points' (L5): client-side render values (ticksSinceLastFire is client only); no step reads them. The aim line's visibility is only checked by a photo difference (region top 60 percent). (4) Sound and smoke of the fire (in the L4 fire line): a person listens; the scenario covers the fire itself. (5) Pitch and yaw easing: setTarget jumps current pitch and yaw to the target at once, so easing is only seen in the speed (1/20 a tick), which the pointed-aim scenario waits 200 ticks for. Harness assumptions to confirm: 'tick freeze' not used here; look [yaw, pitch] with yaw 0 facing south; pointer use on a block 130 blocks away (the refusal scenario) needs the harness to reach it, else it fails for a harness reason; the photo region format; expect_container with ==0 and ==16; the crafter recipe uses the crafter layout of steps.md. The pointed-aim expectation (lands 9 to 10 blocks south, radius 9 to 12 from the player) is worked from the Java: at lob scale 20 the item passes the target at about 1.5 blocks high and lands on the floor just past the block at z about 9.8. Decisions 1 to 18 in groups.md checked: none changes this entity, except that the refusal and the clamp are the port's anti-crash guards (decision 2 of the bug policy).

## Resolution

### 2026-12-30T01:04:43Z · @conductor

cannon contract (writer B) written: 10 scenarios from the Java (func_145845_h tick, fireStack, setTarget, calcMotionFromAngles) and the spec: no-stack timer, default aim landing about 50 blocks south,
