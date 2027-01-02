---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-glue-facade
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-facades-which', '@buildcraft-pipe-wire', '@buildcraft-glue-pipe']
closed: 2026-12-24
---

# buildrust: Glue: facades on pipe faces

Engine glue for facades: use on a pipe face adds the facade and consumes one item unless creative, sneak-use removes it and returns the item, render as a full plate or four edge plates on a connected face, collision widened to the plate. Namespace check first. Done: contract-check OWNER=hook-engineer clean for pipe_facade; its level 3 scenarios for place and remove pass.

Size: ~90k tokens.
Covers: pipe_facade
Read first: spec 6.2 Items, 2.2 Pipe Network Mechanics
Java: PipeWorldRenderer:129-203
Files: mods/buildrust/hooks/src/glue/pipe_facade.rs

## Comments

### 2026-12-24T23:33:46Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
