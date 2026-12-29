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

# Three live scenarios race with the player's pickup and a slime's hop

Three live scenarios fail now and then, each on a race of its own, not on the mod (traces: `tmp/qa/trace_lg2.jsonl`, `trace_lg6.jsonl`, `trace_lg8.jsonl`, `trace_lgr1.jsonl`, `trace_lgr3.jsonl`). Make each decide the same thing without the race; keep every check and its strictness.

1. `planning/mods/oxidized_shards.contract/soul_cage.json`, "a filled soul cage gives its shard to a pickaxe, a hand, a creative player and an explosion". The player stands 1.5 blocks from the cage when it breaks. If the 5 waits run long the drop's pickup delay (10 ticks) is over before the player is moved off, they pick the shard up, and the count on the ground is 0. It hit $hand, $pick and $creative in different runs. The player must not be able to pick it up: e.g. freeze the ticks (or have them stand out of pickup range but in reach) before the break, or count ground plus inventory together.
2. Same file, "a filled cage mined at each tier gives itself and a shard with the tier's first souls, the surplus lost [b]". The other way round: the player must collect cage and shard, and in one run took only the cage while two entities stayed on the ground (not looked at which; the shard is the likely one). Do not depend on where a drop bounces: pull the items to the player (`tp @e[type=item,...] @s`) or count ground plus inventory.
3. `planning/mods/oxidized_shards.contract/cage_mark.json`, "a cage-made slime gives no soul, a small one it splits into gives one". A small slime hops out of reach in the 20 ticks between aiming and hitting ("out of reach or hidden"). Slowness does not stop a slime's hop. Hold it still (`data merge entity ... {NoAI:1b}` for the hit, if the split and the kill still count as they should) or hit it with ticks frozen.

Look for the same pattern in the other scenarios of these two files and fix those too. Files: only the contract files. `make agent-gate MOD=oxidized_shards` passes (it lints the scenarios). The conductor runs them in the game.

## Comments

### 2026-12-29T11:29:12Z · @test-smith

[test-smith] done: The three racing scenarios, and five more with the same patterns, no longer depend on a drop's bounce, the pickup delay or a slime's hop; every check is kept. Offline checks pass; not played in the game yet.
Files: planning/mods/oxidized_shards.contract/soul_cage.json, planning/mods/oxidized_shards.contract/cage_mark.json, mods/oxidized_shards/tests/e2e_actions.json
STATUS: done. TESTS: 0 added, 8 scenarios changed; cargo test 66 passed, 0 failed. E2E: dry-run pass; agent-gate pass (both rerun on the final contract files). NOT PLAYED LIVE.

CAUSE of 1 (trace_lgr1 rows 184-189): the `break` step itself teleports the player to 1.5 blocks from the cage, whatever tp came before, and moves them away only after its own wait. So a tp before a `break` step cannot help.

soul_cage.json, counted on the ground ('an empty soul cage drops only itself...', 'a filled soul cage gives its shard to a pickaxe...'): the break is sent as ctl [break x y z], from tp [6,1,10]: 3.5 blocks from the cage's face, in reach. By vanilla drop speeds (my calculation, not measured) a drop cannot come into pickup range there. It expects block_before = oxidized_shards:soul_cage in the reply; expect_block air is kept.

soul_cage.json, collected by the player (the four [b] scenarios: empty cage, each tier, hand/setblock/creative, wither skeleton/zombie villager): after each tp [1,1,1] all items within 40 blocks are pulled to the player, and area is [7,7,5] instead of [5,5,5], because the old floor ended 1.5 blocks east of the cage's middle. The '==0' checks are a little stricter, as a wrong drop is now pulled in too.

cage_mark.json, 'a cage-made slime gives no soul...': the cage slime and the small one get NoAI before the last tp and the hit, and a step checks that NoAI is set. The merge's reply is not checked: a small slime may inherit NoAI, and vanilla then answers with an error. 'small slimes of cage-made ones give souls [b]': the slimes get NoAI before they are counted and killed by two separate commands.

Left alone: the pig and zombie scenarios (slowness 255 stops walking, they do not hop, the wild ones already have NoAI); the setblock-destroy and explosion scenarios (the player is outside a closed room).

WATCH in the live run: (a) `data merge entity` with NoAI is new in these files and no trace shows it working in Horizon; if it does not, the NoAI check fails by name. (b) the direct ctl break from 3.5 blocks, by hand, with a pickaxe and in creative. Run the 8 changed scenarios several times: one pass does not prove a race is gone.

LEFT IN THE TREE: `make e2e-gen`, which the brief orders, added 61 draft interactions, 2 trigger items (blank_soul_shard, vile_sword) and a `drafted` record to mods/oxidized_shards/tests/e2e_actions.json. They are not part of this ticket and I have not reviewed them. I compared the file with HEAD: nothing else differs. I tried `git restore` on it; that needed an approval I could not get, so it is still changed. Drop it with `git restore mods/oxidized_shards/tests/e2e_actions.json` unless you want the drafts.
The version also went from 0.1.19 to 0.1.20 in Cargo.toml, both Cargo.lock files and content/horizon-mod.toml while I worked. I did not edit these; I do not know which command or session did.

UNTESTED: nothing new; no spec item lost its scenario.

## Resolution

### 2026-12-29T11:29:12Z · @conductor

The three racing scenarios, and five more with the same patterns, no longer depend on a drop's bounce, the pickup delay or a slime's hop; every check is kept. Offline checks pass; not played in the ga
