---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-glue-power
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-power-pipes', '@buildcraft-pipe-wire', '@buildcraft-glue-pipe']
closed: 2026-12-24
---

# buildrust: Glue: power pipes as MJ receivers and transmitters

Engine glue for power pipes: the MJ store per side through the rekkit_hooks MjReceiver trait (stored, capacity, min_in, max_in; receive), connection to machines and power receptors, the explosion at 10000 MJ on a side, the wood overheat leak. Namespace check first. Done: contract-check OWNER=hook-engineer clean for the three power pipes; their level 3 scenarios for storing and leaking pass.

Size: ~120k tokens.
Covers: pipe_power_wood, pipe_power_stone, pipe_power_gold
Read first: spec 2.1 Energy System, 2.2 Pipe Network Mechanics
Java: PipeTransportPower:187-203
Files: mods/buildrust/hooks/src/glue/pipe_power.rs

## Comments

### 2026-12-24T23:33:47Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
