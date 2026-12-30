---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:blocks-test-look
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contract for block_look (contract)

Write planning/mods/gravrust_gun.contract/block_look.json for the feature block_look, level 4, both attributes in some scenario's covers. No scenario step compares pictures, so test what can be read: the renderer returns an error when it cannot draw a block, the game logs it, and any error in the log fails the session. For stone, a chest facing east, a spawner and a top slab: set the block, take it with gravrust_gun:gravrust_gun in hand and the use key (steps `hold`, `look`, `key`, planning/harness.md, Scenario steps), wait 10 ticks with the entity in view, check that one gravrust_gun:block entity exists, take a screenshot with a `ctl` step, let go, and check the same block with the same state is back. /kill and /tp do nothing to this entity, so wait for it to land. Say in each scenario's text what its screenshot must show: the block's own texture and model, upright, not a cube of something else. Done: make contract-check has nothing about block_look's scenarios.

Size: ~60k tokens.
Covers: block_look
Read first: spec Block in flight look
Java: RenderBlock#renderBlock
Files: planning/mods/gravrust_gun.contract/block_look.json

## Comments

### 2026-12-28T15:44:31Z · @test-smith

[test-smith] done: Wrote block_look.json: 5 level-4 scenarios covering both attributes; contract-check has nothing about block_look. Not played: the mod has no gun item yet, so the e2e dry-run stops before it reaches the scenarios.
Files: planning/mods/gravrust_gun.contract/block_look.json, mods/gravrust_gun/tests/e2e_actions.json
STATUS: done
TESTS: 5 scenarios added (stone, chest facing east, spawner, top slab, and the first three compared with each other); none played. cargo test passes, but it holds none of these scenarios.
E2E: dry-run FAIL, before any scenario is planned: 'data/gravrust_gun/horizon/creative_tab/gravrust_gun.json: gravrust_gun:gravrust_gun is not one of this mod's items or block items'. Rerun it once the item exists. contract-check still exits non-zero with 24 problems, all about the two gun items.
DIFFERENT FROM THE TICKET: (1) The ticket says no step compares pictures, but the harness has `photo` and `expect_photo` (used in other contracts, missing from harness.md's step table). I used them instead of a `ctl` screenshot: the middle of the view must change against a photo taken before the grab, the space under the top slab must not, and stone, chest and spawner must differ from each other. A headless run skips these photo checks. (2) The `key` step takes keyboard keys only, so the use button is `ctl mouse right down`, wait 2, `up` (horizon control.rs). (3) The block comes back in cell [0,0,2], not where it was taken from [0,0,1]: it is held 3.5 blocks from the eyes (spec 2.6). Its state is checked there.
TO CONFIRM ON THE FIRST LIVE RUN: written without playing them, so my choices could be wrong where the port is right: the pixel limits (min_changed 300 to 1000, max_changed 100) and photo regions, which assume the default field of view and a window of about 854x480; and the fractional `tp` [0,0,-1.5], which I expect to put the player at z -1.0 so the block lands in the middle of cell 2.
e2e_actions.json was written by make e2e-gen; its two trigger_items, the two guns, are right, and it has no draft marks.
UNTESTED: exact size (1.0) and exact centring are only judged from the screenshots, as each scenario's text says. Light at the entity is not tested. The shadow is deferred by the spec.

## Resolution

### 2026-12-28T15:44:31Z · @conductor

Wrote block_look.json: 5 level-4 scenarios covering both attributes; contract-check has nothing about block_look. Not played: the mod has no gun item yet, so the e2e dry-run stops before it reaches th
