---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores-8
labels:
- mod:rusty_nether_ores
- role:test-smith
- step:8
- ticket
- key:nether-ores-stone-plays
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Hellfish scenarios on obsidian, and with stone

The original hellfish also behaves as a silverfish does with stone (spec "Hellfish calling and hiding", corrected today; EntityHellfish.java:31-34 calls the silverfish's own turn first): idle, it hides in stone it can infest, and hurt, it calls silverfish out of infested blocks. The hook is being changed (nether-ores-stone). Two things follow for the scenarios.

1. `planning/mods/rusty_nether_ores.contract/hellfish_swarm.json`: "it does not hide in stone or call silverfish" and "does not hide in stone, nor call silverfish out of infested stone [b]" assert the wrong thing. Turn them round: one shows an idle hellfish hiding in stone (the stone becomes `minecraft:infested_stone`, the hellfish is gone, no netherrack near), one a hurt hellfish calling silverfish out of infested stone. Attribute text: "like a silverfish it also hides in stone and calls silverfish out of infested blocks", in `for` and in the file's attribute list. Vanilla's rates: the merge goal tries 1 in 10 each time it is asked with no path, one random side of 6; so give it stone on several sides (a closed stone cell) and enough ticks. Both need `mobGriefing` on for stone to change.
2. The harness's patch floor is stone, so an idle hellfish without NoAI can now vanish into it (about 1 in 60 to 120 per tick) and spoil a scenario. In `hellfish.json`, `hellfish_swarm.json`, `hellfish_netherrack.json` and `hellfish_worldgen.json`, in every scenario where a hellfish with a mind has to be there later, first replace the floor it can reach, and any stone walls or ledges, by `minecraft:obsidian`. A creative player is no target. Leave the ones with NoAI, and those that must show no hellfish at all (check that one gone into the floor could not hide a wrong result there: count `infested_stone` or use obsidian). "replaced by stone" keeps its stone but is read a few ticks later: make sure of that too.

`{"command": "tick rate 20"}` stays first where it is. No chance or count is loosened. Say in the report the odds that a scenario still fails by chance. Do not play the game: a suite is running; `make contract-check` and `make e2e-mod MOD=rusty_nether_ores DRY_RUN=1` are the checks. Edit with a script, keeping each file's format.

## Resolution

### 2026-12-28T01:53:08Z · @conductor

17 scenarios changed; contract-check and the dry run pass. Played live on the next build.

## Comments

### 2026-12-28T01:53:10Z · @test-smith

[test-smith] done: The two scenarios that denied stone are turned round (idle: hides in stone; hurt: calls silverfish out of infested stone); 15 other hellfish scenarios now stand on or in obsidian. File checks pass; nothing was played.
Files: planning/mods/rusty_nether_ores.contract/hellfish.json, planning/mods/rusty_nether_ores.contract/hellfish_swarm.json, planning/mods/rusty_nether_ores.contract/hellfish_netherrack.json, planning/mods/rusty_nether_ores.contract/hellfish_worldgen.json
STATUS: done. TESTS: 0 Rust tests added; cargo test passes but the crate has 0 tests. 2 scenarios rewritten, 15 moved to obsidian. E2E: dry run pass, contract-check pass, e2e-gen adds nothing. NOT PLAYED.

REWRITTEN (hellfish_swarm): 'idle, it hides in the stone around it': a one-block hole in a 3x3x3 stone cube, 400 ticks at 20/s; 1 infested stone, 25 stone, no hellfish, no hellfish netherrack. 'hurt, it calls silverfish out of infested stone, 20 ticks later [b]': 12 infested stones on obsidian; all 12 and no silverfish 6 ticks after the hit, fewer than 12 at 32 ticks, silverfish == blocks opened, the hellfish still there. Both set mob_griefing true; they need the hook of nether-ores-stone and fail without it. The slowness steps are kept.

OBSIDIAN: swarm: both 'calls two', both mobGriefing off, 'does not call from more than 10', 'idle ... under it [b]' (floor strip and walls). hellfish: rolled attributes and chunk reload (4 hellfish with a mind, now in a closed obsidian trench), both bite scenarios. netherrack: mined, Silk Touch, replaced by air or stone, replaced by stone [b] (the stone stands in an obsidian shell, so the hellfish cannot get beside it). worldgen: 'a new Nether chunk ...' frees its hellfish with obsidian, not stone. UNCHANGED: the NoAI ones; 'hides in the netherrack beside it' (a closed netherrack room); blown up and the [b] ones already on obsidian; 'drops nothing' (asserts no hellfish count); the other worldgen ones (no stone within reach when they count).

ODDS OF A CHANCE FAILURE (worked out from the rates in the ticket and spec, not measured): hiding in stone on the obsidian ones: 0 while the hellfish stays on the obsidian. Idle in stone: 1 in 10 per tick when it has no path, all 6 sides stone, so 0.9^400, about 5e-19; if it has a path three quarters of the time, about 4e-5. Hurt: the first infested block found always opens, so no dice in the counts; what is left is timing, about 11 ticks of slack after the call. Idle in netherrack (unchanged): 1 in 18 or better per free tick; at half its time free, about 1e-5 (400 ticks) and 4e-8 (600).

UNTESTED: the 10/5 block reach of the silverfish call, and infested stone with mobGriefing off (vanilla's own goal, not in our Java). contract_b was not opened.

### 2026-12-28T01:53:10Z · @conductor

Report filed, status not changed to done: issuectl close nether-ores-stone-plays: Error: validation: issue nether-ores-stone-plays already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).
