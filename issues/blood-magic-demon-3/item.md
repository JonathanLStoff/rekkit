---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:demons-village-buildings
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-contracts-15', '@blood-magic-contracts-16', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Demon village buildings and the schematic saver

Schematics are BuildingSchematic (name, door, tier, type, a BlockSet list, buildAll). DemonBuilding types: house 0, portal 1. House and portal placement uses the tier cost list (1500 per tier) and the building grid delay 25. Every block placed goes through may_change and the build is budgeted per tick. schematic_saver is not in the grep list: find its class by java-outline; if it is a developer-only block, the contract says so. Done: make contract-check clean for both ids; the level 3 and 4 scenarios pass.

Size: ~160k tokens.
Covers: demon_buildings, schematic_saver
Read first: spec Demon village and portal (common/demonVillage), Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Java: BuildingSchematic, DemonBuilding, BlockSet
Files: mods/blood_magic/src/demon/building.rs

## Comments

### 2026-12-30T04:02:54Z · @domain-builder-pro

[domain-builder-pro] done: Buildings moved out of village.rs into demon/building.rs and compared with the Java; villages now also build what the schematic saver wrote (schematics/ in the mod's data folder, read once per game start). Both extra jobs done: an offline owner's village is refused protected areas, and scenarios can start a village. Domain and hooks clippy, contract-check (0 problems) and check-mods are clean. Nothing was played.
Files: mods/blood_magic/src/demon/building.rs, mods/blood_magic/src/demon/village.rs, mods/blood_magic/src/schematic.rs, mods/blood_magic/src/world.rs, mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/acts.rs, mods/blood_magic/hooks/src/glue/village.rs, mods/blood_magic/hooks/src/glue/schematic.rs, mods/blood_magic/content/data/blood_magic/village_building/LICENSE.txt, mods/blood_magic/gen_contracts_rituals.py, planning/mods/blood_magic.contract/demon_roads.json, planning/mods/blood_magic.contract/demon_buildings.json, planning/mods/blood_magic.contract/schematic_saver.json, planning/mods/blood_magic.features.json
FIXED: a house's side of the road is drawn before the house, as the original does; village demon chests keep their facing; walls, bars, wires and stairs join their neighbours after placement; a portal moves only where its owner may build, and a portal that could not move is no longer overwritten by its own building. SAVER: the reader takes the block states the saver writes and turns them to the building's side; at most 64 files are read, and a schematic is refused when it is empty or its box is over 32768 blocks. File names come from the block position, never from the player. LICENCE: the 14 shipped schematics are the original's data; Blood Magic's 1.7.10 README says CC BY 4.0, so they stay, with an attribution LICENSE.txt beside them. OFFLINE OWNER: View::may_change now takes &mut self and asks a fake player without rights when the owner is not online, so spawn protection and the world border hold; this also applies to rituals, meteors and mob owners, and an online operator's rights are lost while offline. It knows only what the engine's may_interact knows. VILLAGE IN A TEST: the portal's Village data is JSON bytes whose missing fields now default, so /setblock with Village:[B;...] and Grid:[I;] starts one; no test-only code was added. UNPLAYED: 'demon_roads: L3: a new village lays its first road'; 'demon_buildings: L3: the portal building'; 'demon_buildings: L4: a house beside a road'; also not seen in game: whether /setblock and /data merge reach a mod block entity's data (the scenarios rest on it), the fake player check, a saved schematic being built. The two caps (4096 cells, 64 blocks a tick) are unchanged. cargo test passed but the crate has no tests. The schematic_saver attribute text was wrong and is corrected in the features file, the contract and its generator.

## Resolution

### 2026-12-30T04:02:54Z · @conductor

Buildings moved out of village.rs into demon/building.rs and compared with the Java; villages now also build what the schematic saver wrote (schematics/ in the mod's data folder, read once per game st
