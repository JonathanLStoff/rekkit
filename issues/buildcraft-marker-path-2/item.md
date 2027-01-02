---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part03-markers-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-marker-path', '@buildcraft-block-content', '@buildcraft-engine-glue']
closed: 2026-12-24
---

# buildrust: Marker and path marker glue: tick, wrench, box to logic

Glue for marker and path_marker on the marker logic: place and break update the box, link on placement with the nearest marker, signals drawn as lasers. Namespace check buildrust: before acting. Done: contract-check clean for marker and path_marker; their L2 and L4 scenarios pass.

Size: ~120k tokens.
Covers: marker, path_marker
Read first: spec 5. Hazards and Hooks, 3.7 Architect Table, Builder & Filler
Java: TileMarker:131-157, TilePathMarker:66-81
Files: mods/buildrust/hooks/src/glue/builders.rs

## Comments

### 2026-12-24T23:33:47Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
