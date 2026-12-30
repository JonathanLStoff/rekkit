---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-8
labels:
- ticket
- step:8
- mod:oxidized_shards
- role:test-smith
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: grindstone and purple photo expectations

Two more scenario mistakes from the drawn run (planning/mods/oxidized_shards.contract/soul_shard.json). The mod is right in both.

1. "two worn ones give nothing in a grindstone, where two iron swords combine": the scenario expects both shards in slots 600 and 601. The mod's can_grindstone_repair refusal keeps a shard out of the grindstone altogether (spec section 4.2), so slots 600, 601 and 650 stay empty and both shards stay with the player. Expect that. Look for the same expectation in "two do not combine in a grindstone (2)" and correct it if it is there.
2. "the damage bar differs at 1, 512 and 1024 souls ..." and "the damage bar at 1 and 512 souls ...": the photo check takes the shard's own purple for the magenta missing texture. Set "no_magenta": false in the photo checks whose region shows a shard, also in shard_tiers.json (hotbar or inventory slot in the region). Do not turn it off where no purple item is in the region.
3. In drawn scenarios that switch send_command_feedback off, make sure it is on again at the end (your own follow_up); the harness does not reset it.

Do not run make e2e-gen, do not start the game. Done when: make contract-check MOD=oxidized_shards VERBOSE=1 has no notes, py -3 scripts/qa/lint_scenarios.py oxidized_shards prints 0. The run in the game is the conductor's; that does not make this ticket partial.

## Comments

### 2026-12-29T01:00:10Z · @test-smith

[test-smith] done: Grindstone scenario now expects slots 600, 601 and 650 empty with both shards kept; the 51 photo checks whose region shows a shard have no_magenta false; every drawn scenario already turned command feedback back on. Not yet replayed in the game.
Files: planning/mods/oxidized_shards.contract/soul_shard.json, planning/mods/oxidized_shards.contract/shard_tiers.json
STATUS: done
TESTS: 0 added; cargo test 66 passed, 0 failed
E2E: dry-run pass (25643 steps); contract-check has no notes; lint_scenarios prints 0. make e2e-gen not run: the ticket forbids it, though the brief's generic list names it. tests/e2e_actions.json was not touched.
1. '[b] two worn ones give nothing in a grindstone' corrected. 'two do not combine in a grindstone (2)' only expects slot 650 empty and two shards at the end, which is right with the refusal, so it is unchanged.
2. no_magenta false on all 8 photo checks in soul_shard.json and all 43 in shard_tiers.json. Judged from the pixels of sample photos in target/e2e-report/part_d1, one or more per distinct region: the bar, hotbar and 0.35 tooltip regions plainly include the shard. The [b] tooltip regions (left edge 0.36, 12 checks) include only a one-pixel column of it (x=691, 20 pixels); I followed the ticket's rule there too. Whether that sliver would have tripped the check was not established. Moving that edge to 0.365 would leave the shard out and allow the magenta check back on.
3. No edit needed: checked by script in soul_shard, shard_tiers, soul_cage and soul_forge, every scenario that turns send_command_feedback off ends with it on. A scenario stopped by a failure midway would still leave it off.
The part_d1 photos show the mod's shard tooltip with blank Tier and Killed lines; commit 1b08a2f6 says it fixes that. The replay should confirm it.
UNTESTED: the corrected expectations have not been played in the game (the conductor's run).

## Resolution

### 2026-12-29T01:00:10Z · @conductor

Grindstone scenario now expects slots 600, 601 and 650 empty with both shards kept; the 51 photo checks whose region shows a shard have no_magenta false; every drawn scenario already turned command fe
