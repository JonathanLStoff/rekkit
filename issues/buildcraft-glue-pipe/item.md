---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-glue-pipes
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-pipe-connection', '@buildcraft-pipe-wire']
closed: 2026-12-24
---

# buildrust: Glue: pipe block placement, shape, wrench and equipment

Engine glue for the pipe block: place and break, shape and collision from the connect and shape rules, the wrench cycling (via the item pipe kinds), sneak with empty hand stripping gate and wires, drop of the pipe item and its gate and wires. Every hook checks its own namespace (buildrust:) before acting. Done: contract-check OWNER=hook-engineer clean for pipe; its level 1 and level 3 scenarios for place and connect pass.

Size: ~130k tokens.
Covers: pipe
Read first: spec 5. Hazards and Hooks, 8. Recreation Implementation Notes
Java: BlockGenericPipe:315-427, TileGenericPipe:120-160
Files: mods/buildrust/hooks/src/glue/pipes.rs
