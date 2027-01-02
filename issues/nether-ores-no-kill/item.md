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
- key:nether-ores-no-kill
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Exploding-ore scenarios that do not need /kill

Correct the exploding-ore scenarios that depended on `/kill` stopping an armed ore. On this Horizon `/kill` and `/tp` do nothing to a mod's non-living entity (issue horizon-kill-general), so ores armed by one break blow the patch up during the next steps.

The full plan, scenario by scenario with its odds, is in target/fleet/progress/nether-ores-live-triage.md (the last part, from the previous test-smith): carry it out. In short: one break per cluster, clusters out of each other's blast, instead of killing between breaks; selectors limited to the scenario's own patch (`x,y,z,dx,dy,dz`), as stale armed ores from other patches are found otherwise; targets placed first and ores filled round them with `keep`, as `/setblock` or `/fill` over an ore arms its neighbours. Use the proven 7-block cluster spacing of "ores mined in survival blow up others [b]" (it passed live) rather than 6. Also give armed_ore "keeps its fuse and block through a chunk reload [b]" the frozen reload of "goes on with its fuse after a chunk reload", which passed live.

No chance or count is loosened. `{"command": "tick rate 20"}` stays the first step of each scenario that has it. Write the edits with one script for the repeated shapes, file by file, and save after each file: the previous agent ran out of budget with one big edit.

Done: the four files parse, make contract-check passes, and the report gives per scenario what changed and the odds of a false failure. Do not build or start the game: the conductor reruns them.

Size: ~120k tokens.
Covers: armed_ore, exploding_ores, nether_quartz_override, override_ores
Read first: spec 2.1 Exploding ores
Java: EntityArmedOre#onUpdate
Files: planning/mods/rusty_nether_ores.contract/exploding_ores.json, planning/mods/rusty_nether_ores.contract/nether_quartz_override.json, planning/mods/rusty_nether_ores.contract/override_ores.json, planning/mods/rusty_nether_ores.contract/armed_ore.json

## Comments

### 2026-12-28T01:37:43Z · @test-smith

[test-smith] done: 19 exploding-ore scenarios no longer depend on /kill stopping an armed ore; contract-check, cargo test and the e2e dry run pass; not run in the game.
Files: planning/mods/rusty_nether_ores.contract/exploding_ores.json, planning/mods/rusty_nether_ores.contract/nether_quartz_override.json, planning/mods/rusty_nether_ores.contract/override_ores.json, planning/mods/rusty_nether_ores.contract/armed_ore.json
STATUS: done
TESTS: 0 added, 19 scenarios corrected; cargo test passes
E2E: dry-run pass; no scenario was run in the game
UNTESTED: nothing new
Odds use 0.925 per neighbouring ore, from the earlier plan.
8 clusters 7 apart (area [58,5]), 2.5e-5: exploding_ores '8 ores mined in a wall..[b]'; nether_quartz_override '8 nether quartz ores mined..[b]', 'nether quartz ore around mined coal ores..[b]'; override_ores 'tagged blocks mined..[b]'.
10 clusters 7 apart (area [72,5]), 1.8e-6: exploding_ores '10 ores mined among 17 others..'; nether_quartz_override 'mining quartz ore arms..', 'quartz ore around a mined nether coal ore..'; override_ores 'a block of the tag arms..'. The row of 72 is wider than the proven 58 and is new live. Difficulty is now peaceful, as in the proven one.
8 clusters 3x3x3, 9e-8: exploding_ores '8 ores removed by a command among 26 others..'.
Mined block placed first, coal filled round it with keep, boxed selectors, no chance involved: nether_quartz_override 'mining quartz ore with Silk Touch arms none'; override_ores 'a block outside the tag..'.
Boxed selectors only: exploding_ores '10 ores mined with Silk Touch arm none' (no chance), 'ores blown up by TNT arm some' (chance not computed); armed_ore scenarios 0-4 (arming none: 9e-14).
armed_ore 'keeps its fuse and block through a chunk reload [b]': frozen reload copied from the scenario that passed live. Beyond the plan: its 8 single removals became one fill of the 5x3x3 inside, so all fuses start together and none is over before the chunk unloads; arming none 3e-20.
The odds cover chance only, not harness or engine faults. The other [b] scenarios still use expect_entity armed_ore ==0 within radius 16 or 64, outside this plan: a stale armed ore of a near patch can still fail them.

## Resolution

### 2026-12-28T01:37:43Z · @conductor

19 exploding-ore scenarios no longer depend on /kill stopping an armed ore; contract-check, cargo test and the e2e dry run pass; not run in the game.
