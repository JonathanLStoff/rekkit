---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: advanced-machines-3-2
---

# hooks: eu_machine::joins should let an add-on say when it asks for energy

Advanced Rustchines asks only while energy <= capacity - max_in (TileEntityBaseMachine#demandsEnergy); joins always answers capacity - energy. Wanted: joins_with(r, kind, takes, explodes, demand: fn(&Buffer) -> i32). Workaround planned: a local EuTile in the mod.
