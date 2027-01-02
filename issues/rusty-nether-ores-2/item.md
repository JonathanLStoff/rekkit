---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: nether-ores-3-2
labels:
- contract
- domain-builder
- mod:rusty_nether_ores
- step:3
closed: 2026-12-28
closed_by: conductor
---

# rusty_nether_ores: match the original: hellfish_swarm (domain-builder)

Differs from the original (live 10_scenario), for domain-builder:
- scenario 'with mobGriefing off a called block becomes netherrack [b]': $n >= 1 is false ($n=0)
- scenario 'with mobGriefing off a called block becomes netherrack [b]': $h == 1 + 2 * $n is false ($h=5, $n=0)

Recheck: make contract-check MOD=rusty_nether_ores

## Resolution

### 2026-12-28T07:49:34Z · @conductor

Fault in the scenario, not the port: 18 infested blocks left by 'does not call from more than 10 blocks away' stood 8 and 9 blocks away at the caller's height, so the call found them first. Reproduced by playing the two in order at 20 ticks/s (tmp/qa/pairA.log), fixed by clearing the caller's reach first; passes in order twice (pairD, pairE). The official run was not repeated after this fix, so fleet-contract will reopen this until the next official run.
