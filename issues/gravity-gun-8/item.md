---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: gravity-gun
labels:
- mod:gravrust_gun
- step:8
- story
blocked_by: ['@gravity-gun-7']
closed: 2026-12-29
closed_by: conductor
---

# gravrust_gun: 8 Harness

## Description

## Resolution

### 2026-12-29T08:05:46Z · @conductor

Live, 2026-12-29. The suite was played in 12 parts, not as one make e2e-mod or make e2e-all-mods run (the latter is 224,000 steps, nearly all other mods'). Alone (build 26071c0253fa, runs ggm1 to 12): all 226 headless scenarios pass. With all 11 other mods loaded (build 91526063bd19, final code, runs ggz1 to 12): 224 of 226 pass; the other two ('a wall stops a held pig', a room too narrow; 'christmas B: on any day but', a spider not picked up in one run) pass after correction of the first and in the replays of the second. The missed pick-up is unexplained; 120 of 120 clicks worked in a separate test under load. Photo scenarios: all pass over runs ggh, ggi, ggn; the 27 nearest the last changes on build 26071c0253fa. 314 of 316 scenarios played; grabablePlayers 0 and 1 need a second player. Every run still exits as failed through log lines only a person may allow: Horizon's 'minecraft:ambient_entity_effect: no such vanilla particle' and 'Native entity parts asked off a game thread', and this mod's own two warnings in the scenario that sets bad settings on purpose; with all mods also rustpower_2's missing enchantments in in_enchanting_table.
