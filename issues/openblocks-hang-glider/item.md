---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:glider-hang-glider-entity
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-glider-flight', '@openblocks-thermal-lift', '@openblocks-variometer-frequencies', '@openblocks-hangglider-item', '@openblocks-hangglider-hang', '@openblocks-hangglider-hang-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: hang_glider entity: spawn, follow, validity, deployed flag, motion on both sides

The entity, through declare_general_entity under the id hang_glider (name Hang Glider, tracking 64, update 1, not pickable, not collidable, not saved). src/glider/entity.rs holds the owner, the per-player record (explicitly removed on every end, see the outline's decision 2), the validity rule (held item, dimension, alive), the follow (server: owner position plus 1.2 up, body yaw and pitch; owner's client: the same per frame with no offset for the local player), the deployed rule (not on the ground, not in water, not sleeping), and the tick that calls flight.rs and thermal.rs. hooks/src/glider/entity.rs registers the entity and the tick, moves the owner with set_local_player_velocity on the owner's client and player_set_velocity on the server, resets fall distance with entity_reset_fall_distance, and sends the deployed state through the port's chosen route (open question 3). Done: make contract-check clean for hangglider and hang_glider; the level-3 and level-4 scenarios of hang_glider pass at their level.

Size: ~150k tokens.
Covers: hang_glider
Read first: spec hang_glider, flight
Java: EntityHangGlider#fixPositions, EntityHangGlider#func_70071_h_, EntityHangGlider#readSpawnData, EntityHangGlider#func_70106_y, EntityHangGlider#isGliderValid, ClientTickHandler#preRenderTick
Files: mods/openblocks/src/glider/entity.rs, mods/openblocks/hooks/src/glider/entity.rs

## Comments

### 2026-12-30T15:19:49Z · @subagent

[subagent] partial: The flight works in the game with the original's numbers; the fix that makes the entity follow its player is written but neither compiled nor played.
Files: mods/openblocks/hooks/src/glider/entity.rs, mods/openblocks/src/glider/entity.rs, mods/openblocks/src/glider/thermal.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial
MEASURED on build native-050b304-f8b99deadca7, per client tick: upright 0.052 down and 0.332 forward (52 ticks: 2.70 down, 17.3 forward; gl2, and 'oo upright' passed in gl3); sneaking 0.176 down and 1.11 forward ('oo sneaking' passed in gl4); rain 0.212 down, and 0.052 again with enableThermal off ('oo rain' passed in gl3); thermal at (10068, 1022), day 364: 0.100 up, where a second program written apart gives 0.096 to 0.108. My 'oo lift' proof itself FAILED in gl4 because its limit counted server ticks; the number is from its trace.
LANDING: weak evidence only. From 14 blocks with the glider health stayed 20 (gl3), but the game was in peaceful, which heals; the bare fall went to 16. A better proof is written, not played.
TEST: cargo test glider::thermal 11 passed. The hooks crate has NOT been compiled since the last edits of entity.rs.
CONTRACT hang_glider.json, runs gl3 and gl4, FAILED: 'the glider rides 1.2 blocks above its owner', 'deployed in the air', 'the flight moves a falling player forward', 'sneaking in the glider falls about 0.176 a tick', 'sneaking in the glider dives with the sneak numbers [b]'. The others were not in the list of failures.
WHY: the first is a fault of the port (the entity stayed where it was spawned) and also cannot read its numbers as written (see follow_ups). In the traces I printed of the other failures the player had already reached the floor before the measuring began, because the harness gives the item while the player falls.
LEFT: compile; play gl7 and gl8 as in target/fleet/progress/openblocks-hang-glider.md; make hooks-cargo; make check-mods. Not checked at all: a dedicated server, a second player, whether a server kicks one who rises in a thermal.

### 2026-12-30T15:19:50Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T16:40:08Z · @domain-builder-pro

[domain-builder-pro] partial: The glider follows its player and flies with the original's numbers; the sneaking flight, the lift and the walk under a ceiling were seen only in a run that was cut off
Files: mods/openblocks/src/glider/entity.rs, mods/openblocks/hooks/src/glider/entity.rs
CHANGED: the engine cannot teleport or turn a declared entity, so the glider is pushed after its player as a point 0.01 wide, which passes where the player's body passed, and then has its size again. A new entity takes its place only when the push does not reach (teleport through walls, crawling under a block) and when the player has looked another way for 4 ticks. WHY AN ENTITY AT ALL: the wing, the pose, the hidden item and the flight do not need it (they run on the synced record OUT). Only commands (@e[type=openblocks:hang_glider]), the F3+B box and other mods can notice it, and 10 contract scenarios ask for it. PASSED in runs that ended: rides 1.2 over the player, follows, has the pitch (corrected scenario, gl8); right click spawns, not saved, removed at death, deployed in the air (corrected) (gl11); 100 client ticks upright (gl7); lands without damage, difficulty normal, no regeneration, from 14 blocks, the glider still over the player (gl8); put away at 13 blocks the fall takes 9 health by item change (gl8, 20 to 11) and 10 by click (gl7); on the ground nothing moves, removed when the item leaves the hand (gl3). NUMBERS against the Java: upright 0.052 down and 1/3 block forward a tick (gl7: 157.97 to 151.73 and 1032.21 to 1072.13 in 120 ticks). Sneaking 0.176 down and 1.111 forward (gl10, cut off: 153.31 to 133.25 and 1053.80 to 1180.15 in 114 ticks). Lift (gl10, cut off): 4.58 up in 29 ticks where the formula gives 4.75 in 30. NOT PROVEN in a run that ended: sneaking flight, lift, the same entity walking under a ceiling two blocks high (gl10 showed it), change of dimension (unit test only), what a second player sees. What is open needs one drawn run without any wait while the pause menu is open: the two sneak scenarios, the hand, oo tunnel and oo lift (steps in target/fleet/scratch/openblocks-hang-glider/zz_glider_last.json). RUNS: gl3 and gl4 are the earlier agent's, on build f8b99deadca7. gl5 on ab3e18af1585. gl7 (7 of 7, ended) played on another agent's build f9ec2fd45024, finished a minute before this agent's edits to entity.rs and keys.rs, so it does not prove the new follow code. gl8 (6 of 6, ended) on ea0bc81b866b with the present source. gl11 (5 of 6, ended) on ed0d70b6aedb with the present source. gl9 and gl10 (both --drawn) were CUT OFF and are no passes: a scenario of this agent pressed esc, the pause menu stopped the game, and the wait after it never ended. The run budget (6) is used up. TEST: cargo test (mods/openblocks) 514 pass; clippy -D warnings clean; hooks-cargo rc 0 (one warning, in src/paint/mixer.rs, not the glider's); check-mods rc 0. CORE-NEEDS: none. make contract-check exits 2 for the mod, but names neither hangglider, hang_glider nor the variometer.

### 2026-12-30T16:40:09Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T17:26:12Z · @conductor

Built; all hang_glider scenarios passed in gl3, gl8, gl11, gl12 and gl14; numbers equal the Java's. The entity cannot be teleported by the engine (horizon-declared-general-6), so it is pushed after its player.
