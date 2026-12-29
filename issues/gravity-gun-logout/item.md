---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- ticket
- mod:gravrust_gun
- step:2
- role:test-smith
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: logout scenarios use the relog step

planning/mods/gravrust_gun.contract/dimension_and_logout.json: two scenarios use the step {"relog": true} and two (logout B) use {"ctl": ["rejoin"]}, which horizon-ctl does not have. The harness is getting one step for this, {"relog": true}: leave the world to the title, open it again, wait until the player is in. Make all four scenarios use exactly that step, once each, keep the waits and reads after it, and remove one of two scenarios that prove the same thing in the same way. Change no other scenario. Files: planning/mods/gravrust_gun.contract/dimension_and_logout.json.

## Comments

### 2026-12-28T17:01:56Z · @test-smith

[test-smith] partial: Contract edit finished: the three remaining logout scenarios each use {"relog": true} once, and one duplicate is removed. The e2e dry run still fails, because the harness does not know the relog step yet, nor second_player in another contract file.
Files: planning/mods/gravrust_gun.contract/dimension_and_logout.json
STATUS: partial (the ticket's edit is done; the dry-run check cannot pass until the harness has the step)
TESTS: 0 added, 1 scenario removed (8 -> 7 in the file); cargo test passes (12 tests)
E2E: dry-run FAIL: scenario 'a chest held on leaving comes down once, with its diamonds': unknown step {"relog": true}. With relog temporarily replaced by a wait (since restored), the dry run got past that error and stopped at 'grabablePlayers 1: a player is lifted': unknown step {"second_player": "gg_other", "at": [4, 0, 3]}. It reports one error at a time, so later ones may be hidden. No scenario was played in game.
REMOVED: 'a pig held on leaving is free on coming back'. 'logout B: after leaving and joining again the pig no longer follows, and can be lifted again (5) [b]' does the same lift, leave, return, look up and height check, and also lifts the pig again. Lost with it: the height read before the look on return, and the tighter 0.1 height tolerance (logout B allows 0.6).
KEPT: both the chest and the stone scenario. They overlap (one block comes down once), but the chest one covers a tile entity and its items, the stone one a plain block, and the ticket asks to remove one scenario.
ALSO CHANGED in the two logout B scenarios: dropped "with": ["harness_rejoin_step"]. The harness reads 'with' as mods that must be present and skips the scenario otherwise, so they would never have run.
E2E-GEN: it added two draft stage_3_interactions (minecraft:item_frame and minecraft:painting on bedrock/stone) to mods/gravrust_gun/tests/e2e_actions.json. I put the file back to its committed content: they are vanilla items, outside this ticket. It will add them again on the next run.
OTHER FOLDER: a search for harness_rejoin_step over planning/ returned three matching lines from gravrust_gun.contract_b/dimension_and_logout.json (the tag twice and the held-stone scenario name). I did not open that file and used nothing from it.
UNTESTED: none new; the logout behaviour itself is unproven until the relog step exists and the scenarios are played.

### 2026-12-28T17:01:58Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-28T17:04:10Z · @test-smith

[test-smith] done: The contract edit is complete (made by an earlier agent, verified by this one): the three remaining logout scenarios each use {"relog": true} once, one duplicate is removed. The e2e dry run still FAILS, because the harness does not know the relog step yet; no scenario was played.
Files: planning/mods/gravrust_gun.contract/dimension_and_logout.json
STATUS: done for the ticket's edit; the dry-run check cannot pass until the harness has the step.
THIS RUN: no new edit to the contract. Compared it with HEAD: one scenario removed, two changed, the other five and all other keys identical.
TESTS: 0 added, 1 scenario removed (8 -> 7); cargo test passes (12 tests).
E2E: dry-run FAIL: scenario 'a chest held on leaving comes down once, with its diamonds': unknown step {"relog": true}. It reports one error at a time, so later ones may be hidden; the earlier agent, with relog temporarily replaced by a wait, reported the next one as unknown step {"second_player": ...} in 'grabablePlayers 1: a player is lifted' (not re-checked in this run).
REMOVED: 'a pig held on leaving is free on coming back', covered by 'logout B: after leaving and joining again the pig no longer follows, and can be lifted again (5) [b]'. Per the earlier agent's report, lost with it: the height read before the look on return, and the tighter 0.1 height tolerance (logout B allows 0.6).
ALSO CHANGED in the two logout B scenarios: dropped "with": ["harness_rejoin_step"], which goes beyond the ticket's wording; the earlier agent reported that the harness reads 'with' as mods that must be present and would skip them.
E2E-GEN: ran; it added two draft stage_3_interactions (minecraft:item_frame and minecraft:painting on bedrock/stone) to mods/gravrust_gun/tests/e2e_actions.json. Reverted to the committed content: outside this ticket. It adds them again on each run.
OTHER FOLDER: not opened or searched in this run; the earlier agent reported seeing three matching lines of gravrust_gun.contract_b/dimension_and_logout.json in a search.
UNTESTED: the logout behaviour in game, until the relog step exists and the three scenarios are played.

### 2026-12-28T17:04:11Z · @conductor

Report filed, status not changed to done: issuectl close gravity-gun-logout: Error: validation: issue gravity-gun-logout already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T17:02:44Z · @conductor

The edit is done: three logout scenarios use the relog step once each. The dry run waits for the harness step itself (in progress).
