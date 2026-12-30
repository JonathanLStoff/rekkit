---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: 37 content-author contract-check problems remain

make contract-check MOD=thaumrust_3 OWNER=content-author fails: cross-model plants and nitor reported as drawing nothing on each face (possibly the checker), four blocks with a vanilla or unknown model (arcane_alembic, crucible, infernal_furnace, infusion_altar), the jar_of_essentia icon, the Node Magnet multiblock 'build' and a sounds scenario with no expect step.

## Resolution

### 2026-12-28T20:23:53Z · @conductor

Settled: contract-check and check-mods COMPLETE=1 pass; the harness and scenario faults named here are fixed.
