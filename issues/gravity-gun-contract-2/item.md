---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:blocks-test-b-look
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contract for block_look (contract_b)

Write planning/mods/gravrust_gun.contract_b/block_look.json for the feature block_look, level 4, both attributes in some scenario's covers. No scenario step compares pictures, so test what can be read: the renderer returns an error when it cannot draw a block, the game logs it, and any error in the log fails the session. For stone, a chest facing east, a spawner and a top slab: set the block, take it with gravrust_gun:gravrust_gun in hand and the use key (steps `hold`, `look`, `key`, planning/harness.md, Scenario steps), wait 10 ticks with the entity in view, check that one gravrust_gun:block entity exists, take a screenshot with a `ctl` step, let go, and check the same block with the same state is back. /kill and /tp do nothing to this entity, so wait for it to land. Say in each scenario's text what its screenshot must show: the block's own texture and model, upright, not a cube of something else. Done: make contract-check has nothing about block_look's scenarios.

Size: ~60k tokens.
Covers: block_look
Read first: spec Block in flight look
Java: RenderBlock#renderBlock
Files: planning/mods/gravrust_gun.contract_b/block_look.json

## Comments

### 2026-12-28T15:48:23Z · @test-smith

[test-smith] done: block_look contract (contract_b) written: 4 level-4 scenarios (stone, chest facing east, spawner, top slab) covering both attributes. Not played live: the gun is not built yet.
Files: planning/mods/gravrust_gun.contract_b/block_look.json
STATUS: done
TESTS: 4 scenarios added, none played (no port yet); cargo test passes (1 existing test)
E2E: dry-run FAIL, not from this file: creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item of the mod yet. e2e-gen: nothing new.
CONTRACT-CHECK: the plain command does not appear to read contract_b, so I also ran contract_check.py --contract on a scratch copy holding only features.json and this file: 24 problems, all about the two gun items' uncovered attributes, none about block_look.
UNTESTED: how the block looks (texture, model, full size, centred, upright) is not asserted by any step; a person or the parity-critic must look at the 4 screenshots against each scenario's text. An unchanged block of the same kind stands on the ground in each picture to compare with.
CHOICES: (1) The ticket says to press use with the `key` step; horizon-ctl's help lists only keyboard keys for it, so the scenarios press the right mouse button with ctl `mouse right click`. (2) The screenshot is taken from a view-only camera (ctl `camera pose`) to the north-east and above, so the chest's east side shows; the player does not move. (3) The player is put at an exact spot, so by 2.6's hold point (3.5 from the eyes, pitch -10) the block lands in [0,0,2].
TO CONFIRM ON THE FIRST LIVE RUN: that {x}.0 in a ctl command works at the patch's coordinates; that the ctl screenshot path target/e2e-report/gravity_gun_look_*.png resolves from the repo root and the folder exists; that 60 ticks is enough to land.
INDEPENDENCE: I did not open gravrust_gun.contract, but the brief printed the names of its 5 block_look scenarios, so I saw those titles.

## Resolution

### 2026-12-28T15:48:23Z · @conductor

block_look contract (contract_b) written: 4 level-4 scenarios (stone, chest facing east, spawner, top slab) covering both attributes. Not played live: the gun is not built yet.
