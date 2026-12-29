---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: soul-shards
labels:
- ticket
- step:8
- mod:oxidized_shards
- role:test-smith
closed: 2026-12-29
closed_by: conductor
---

# Two slime scenarios: reach, and one set to count and kill

Follow-up of `oxidized-shards-races`, played in four games on the build native-050b304-880085e60f3b. The six cage scenarios pass in all four. Two slime scenarios in `planning/mods/oxidized_shards.contract/cage_mark.json` do not yet:

1. "a cage-made slime gives no soul, a small one it splits into gives one": 3 of 4 fail at the second attack, "out of reach or hidden". The small slime now stands still (NoAI works, it even inherits it), 3.0 blocks from the player and half a block high, just out of the 3-block reach (`tmp/qa/trace_lgv1.jsonl`, rows 102-107 of the scenario; the look step hits the stone behind it). Put it one block nearer: the last `tp @e[tag=ss_small,limit=1]` to 2 blocks from the player instead of 3. The big slime's hit works; leave it.
2. "small slimes of cage-made ones give souls [b]": 1 of 4 fails, 26 souls for 25 counted. The mod is right: 26 slimes were killed (26 "Applied" lines). Between the commands the slimes in range went 24, 25, 26 (`tmp/qa/trace_lgv4.jsonl`, rows 51-54). Tag them once (`tag @e[type=minecraft:slime,distance=..40] add <name>`), then count and kill only the tagged ones, so both see the same set. Keep `$before - $after == $small`.

Only this contract file. Do not run `make e2e-gen` and leave `mods/oxidized_shards/tests/e2e_actions.json` as it is (its uncommitted drafts wait for a person). `make agent-gate MOD=oxidized_shards` passes. The conductor plays them.

## Comments

### 2026-12-29T11:40:15Z · @test-smith

[test-smith] done: Both slime scenarios changed in cage_mark.json: the small slime stands 2 blocks from the player, and one tagged set is counted and killed. Not yet played in a game.
Files: planning/mods/oxidized_shards.contract/cage_mark.json
STATUS: done
TESTS: 0 added (2 scenarios changed); cargo test 66 passed, 0 failed
E2E: dry-run pass; make agent-gate MOD=oxidized_shards passes
UNTESTED: neither changed scenario has been played in a game; the conductor plays them.

1. 'a cage-made slime gives no soul, a small one it splits into gives one': the last tp of ss_small goes to z 0 instead of z 1; the player is at z -2, so 2 blocks away. The big slime's hit is unchanged.
2. 'small slimes of cage-made ones give souls [b]': after the 40 tick wait, the slimes within 40 blocks are tagged ss_counted (expects 'Added tag'). The NoAI merge, the NoAI check, the count and the second damage command all select only tag=ss_counted. $before - $after == $small is unchanged.

The brief's check list includes make e2e-gen, but the ticket forbids it, so it was not run and I did not edit tests/e2e_actions.json.

## Resolution

### 2026-12-29T11:40:15Z · @conductor

Both slime scenarios changed in cage_mark.json: the small slime stands 2 blocks from the player, and one tagged set is counted and killed. Not yet played in a game.
