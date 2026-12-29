---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-village-buildings
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-contracts-15', '@blood-magic-contracts-16', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
---

# blood_magic: Demon village buildings and the schematic saver

Schematics are BuildingSchematic (name, door, tier, type, a BlockSet list, buildAll). DemonBuilding types: house 0, portal 1. House and portal placement uses the tier cost list (1500 per tier) and the building grid delay 25. Every block placed goes through may_change and the build is budgeted per tick. schematic_saver is not in the grep list: find its class by java-outline; if it is a developer-only block, the contract says so. Done: make contract-check clean for both ids; the level 3 and 4 scenarios pass.

Size: ~160k tokens.
Covers: demon_buildings, schematic_saver
Read first: spec Demon village and portal (common/demonVillage), Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Java: BuildingSchematic, DemonBuilding, BlockSet
Files: mods/blood_magic/src/demon/building.rs
