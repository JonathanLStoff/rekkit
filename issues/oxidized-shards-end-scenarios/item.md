---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-7
labels:
- ticket
- step:7
- mod:oxidized_shards
- role:test-smith
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: scenarios for the open End and the entity cap

Scenarios the parity recheck found missing. Spec: "Soul cage spawn rules", "Soul cage block entity" (entity cap).

1. cage_spawning.json: a tier 3 enderman cage on end stone in the End, under the open sky (no roof, no walls), makes endermen. In the End as the scenarios of cage_filling.json get there.
2. cage_spawning.json: the entity cap: 200 living mobs with the cage mark (see cage_mark.json for how a scenario marks one; NoAI, small) outside the crowd box and within 128 blocks of a tier 3 cage: it makes none; after they are gone it makes some. Many summons are slow: one command that summons many, or /execute, is better than 200 steps.

Files: planning/mods/oxidized_shards.contract/cage_spawning.json
Done when: make contract-check MOD=oxidized_shards VERBOSE=1 is clean and without notes, and py -3 scripts/qa/lint_scenarios.py oxidized_shards prints 0. Playing them is step 8, that does not make this ticket partial.

## Comments

### 2026-12-28T20:14:10Z · @test-smith

[test-smith] done: Two scenarios added to cage_spawning.json: a tier 3 enderman cage under the open End sky, and the 200-mob entity cap. contract-check and lint are clean; neither scenario has been played. The e2e dry run fails on a chrono dependency this ticket did not touch.
Files: planning/mods/oxidized_shards.contract/cage_spawning.json, mods/oxidized_shards/tests/e2e_actions.json
STATUS: done
TESTS: 2 scenarios added, not played (step 8). cargo test: 64 passed, 0 failed. contract-check VERBOSE=1: clean, no notes. lint_scenarios: 0.
E2E: dry-run FAIL: mods/oxidized_shards/hooks/Cargo.toml line 20 depends on chrono, which the packaging check refuses (follow_up). The dry run stops there, so it checked nothing of the new scenarios.
END: 'a tier 3 enderman cage on end stone in the End spawns under the open sky'. Clears the air above an end stone platform, asserts that the cage is the topmost block of its column, then expects 1 to 4 endermen in the first wave and 1 to 4 in the next, 100 ticks later. The cage stands on one end stone block above the platform, so that all three spawn heights are free.
CAP: 'a cage makes none while 200 cage-made mobs are within 128 blocks, and goes on when they are gone'. The mark is an attachment and cage_mark.json gets it from real cages only, so nothing is summoned: a tier 5 silverfish cage makes the mobs, and each lot is moved to a second room 8 up, outside the crowd box. 25 lots could be 300 mobs; it expects 200 to 205 stored. Then a tier 3 cage makes 0 in 211 ticks, and 1 to 4 once they are gone. The mobs are not NoAI (a closed room holds them; max_entity_cramming is 0 during the scenario and is set back to 24). About 2500 ticks, some 2 to 3 minutes.
GENERATED: make e2e-gen, which the brief asks for, added 51 stage_3_interactions marked draft and 1 custom_recipe_types entry to mods/oxidized_shards/tests/e2e_actions.json. They come from other contract files, are NOT checked, and are still in the working tree: git checkout of that file needed an approval I did not have. Review them or restore the file before committing.
UNTESTED: the exact 128-block edge of the cap, and that unmarked mobs do not count for it: not in the ticket.

## Resolution

### 2026-12-28T20:14:10Z · @conductor

Two scenarios added to cage_spawning.json: a tier 3 enderman cage under the open End sky, and the 200-mob entity cap. contract-check and lint are clean; neither scenario has been played. The e2e dry r
