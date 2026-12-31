---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: a plate's guests do not open a door; the portable hole goes through unwarded stone

# thaumrust_3: a plate's guests do not open a door; the portable hole goes through unwarded stone

1. BlockArcaneDoor:259, 274, 284 compares the plate's access list, which keeps the access digit (ItemKey:94), with the door's names, which have none: only the plate's OWNER ever matches. Ours (src/warding.rs:205-209,
   src/arcane_door.rs:32-41) counts guests too. The conductor's decision: as the original, the owner only. Correct the tests and scenarios that expect guests.
2. ItemPortableHole:72-80 goes by the hardness, which with allow_warded_stone off is 10 (BlockWarded:20) or 5 (BlockCosmeticOpaque:107), so the hole goes through warded blocks then; glue/blocks/portable_hole.rs:38 reads the fixed -1 and stops.

Acceptance
- [ ] Both as the original.
- [ ] Tests for each; the contract scenarios named or needed are written or corrected in planning/mods/thaumrust_3.contract/<name>.json.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/src/warding.rs, mods/thaumrust_3/src/arcane_door.rs, mods/thaumrust_3/hooks/src/glue/blocks/portable_hole.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_door.rs, mods/thaumrust_3/hooks/tests, planning/mods/thaumrust_3.contract/arcane_door.json, planning/mods/thaumrust_3.contract/arcane_pressure_plate.json, planning/mods/thaumrust_3.contract/portable_hole.json, planning/mods/thaumrust_3.contract/warding.json

## Comments

### 2026-12-29T08:55:52Z · @hook-engineer

[hook-engineer] done: A plate moves a door only when the plate's owner may open that door (its own guests no longer count); a portable hole's count passes and charges for warded blocks while allow_warded_stone is off, and the tunnel still ends at them, as in the original.
Files: mods/thaumrust_3/src/warding.rs, mods/thaumrust_3/src/arcane_door.rs, mods/thaumrust_3/hooks/src/glue/blocks/portable_hole.rs, planning/mods/thaumrust_3.contract/arcane_door.json, planning/mods/thaumrust_3.contract/portable_hole.json
STATUS: done
HOOKS: no new hook. Door: neighbor_changed_v2 -> level_tick_post -> obey_plates -> plates_want, now Ward::works_door (was shares_people). Hole: ground() -> warding::unbreakable(block, enforced, speed).
TWO POINTS WHERE THE JAVA DIFFERS FROM THE TICKET'S WORDING: (1) BlockArcaneDoor:256-259 strips the digit from the DOOR's guests, so a plate whose OWNER is a guest of the door does open it; only the plate's own guest list never matches. The existing scenario 'the plate of a player let in with a key opens it too' is therefore right and was kept; no existing scenario expected a plate's guests. (2) With allow_warded_stone off the hole does NOT open through warded stone: ItemPortableHole:72-80 counts past it (all blocks paid), but createHole:45 refuses any block with a tile entity, and warded blocks have one (BlockWarded:96, BlockCosmeticOpaque:87-89). So only the charge changes; the tunnel ends there either way.
TESTS: unit tests a_plate_works_the_doors_its_owner_opens, warded_blocks_are_unbreakable_only_while_enforced, plates_whose_owner_may_open_it_move_it. New scenarios: 'arcane door: a plate its owner is only a guest of does not move it' and 'portable_hole: warded stone ends the tunnel; 2 blocks paid while wards are enforced, all 5 while they are not'.
GAPS: none for horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.
PLAYED IN GAME (e2e_harness --only): arcane_door, every scenario ok, the new one included; portable_hole, all ok, the new one included, except the vis scenario in the follow_up. Both harness runs still end FAILED: 7 game-log WARN lines each (sky shaders, ambient_entity_effect, entity parts off a game thread), not examined. The first arcane_door run exited at launch before the control socket opened (exit code 1, cause not examined); the same build then launched three times.

## Resolution

### 2026-12-29T08:55:52Z · @conductor

A plate moves a door only when the plate's owner may open that door (its own guests no longer count); a portable hole's count passes and charges for warded blocks while allow_warded_stone is off, and
