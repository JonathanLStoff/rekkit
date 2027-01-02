---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-launch-kick
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts-5', '@gravity-gun-contracts-6', '@gravity-gun-attack']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: The gun kicks up on launch

kick.rs, client only: the attack press with a gun sets the kick to 10 degrees, reached within one tick; client_tick_post halves it; render_hand turns the main hand's pose by the angle between the last two ticks at the frame's partial tick, only when a gun is in it. Done: builds; a unit test for 10, 5, 2.5 and the frames between; screenshots show the muzzle up right after a launch and level a second later.

Size: ~60k tokens.
Covers: launch_kick
Read first: spec Launch kick
Files: mods/gravrust_gun/hooks/src/kick.rs, mods/gravrust_gun/hooks/src/keys.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T18:30:25Z · @hook-engineer

[hook-engineer] partial: The gun's kick is written and unit-tested (10, 5, 2.5 degrees and the frames between); the ticket's screenshots are still to be taken in the game, which this role does not start.
Files: mods/gravrust_gun/hooks/src/kick.rs, mods/gravrust_gun/hooks/src/keys.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: code done; screenshots open.
HOOKS: key_mapping_pre -> an attack press with a gun starts the kick, before the server is told; client_tick_post -> halves it (not while paused, reset with no player); render_hand -> turns the main hand's pose up about the eye at the frame's partial tick, only with a gun in it, after held_pose's offset, which is turned with it.
CHOICE: a press adds 10 degrees to what is left of an earlier kick instead of setting it to 10, because the spec says worldTick takes 100 from the arm pitch. From rest it is the ticket's 10. I read the spec for this, not the Java.
DIRECTION: the engine's hand_pose_matrix (read in the main checkout's horizon, as this worktree has none) turns about the view's origin, and a positive pitch raises the front. Not seen in the game.
NOT RUN: the 4 launch_kick contract scenarios. A person must look at their screenshots: ggb_kick_n_2_kick.png must show the muzzle higher than ggb_kick_n_1_rest.png, and ggb_kick_n_3_settled.png the same as at rest; likewise for the supercharged gun.
GAPS: none.
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; make hooks-cargo MOD=gravrust_gun 55 tests pass; clippy -D warnings result in the final message.

## Resolution

### 2026-12-28T18:30:55Z · @conductor

Code done and unit tested; the 4 launch_kick scenarios and their screenshots are played in step 8.
