---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-village-roads
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Demon village roads and the grid

Road path from constructFullPath(clearance). canGoDown is true; tunnelling and bridges are off by default. Road grid delay 10 (roadCooldown), grid space limit 100 through GridSpaceHolder. The path is planned in acts; the block writes go through may_change and are budgeted per tick. Done: make contract-check clean for demon_roads; its level 3 and 4 scenarios pass.

Size: ~150k tokens.
Covers: demon_roads
Read first: spec Demon village and portal (common/demonVillage), Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Java: DemonVillagePath, DemonCrosspath, GridSpaceHolder
Files: mods/blood_magic/src/demon/road.rs
