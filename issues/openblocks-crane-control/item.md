---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:crane-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: crane_control, crane_backpack: contract (writer A)

Write one contract file per name from the Java: the control's stack size 1, creative tab, sprite manipulator_idle, its shaped recipe (rows ili / grg / iri), the held right click (press starts a use, sneaking at the click extends in shift control), the left click toggle and the debounce of 5 ticks; the backpack's chest-only armour, shapeless recipe of eight ingredients, its armour texture and the worn model. A scenario per attribute of planning/mods/openblocks.features.json at its level. Done: the files exist and make contract-check passes for each name.

Size: ~70k tokens.
Covers: crane_control, crane_backpack
Read first: spec craneControl (item), craneBackpack (item)
Java: ItemCraneControl#onItemRightClick, ItemCraneBackpack#getArmorModel
Files: planning/mods/openblocks.contract/crane_control.json, planning/mods/openblocks.contract/crane_backpack.json

## Comments

### 2026-12-30T01:56:01Z · @test-smith

[test-smith] done: Contract files for crane_control (11 scenarios) and crane_backpack (11 scenarios) written; make contract-check shows only 'missing ... in the contract, not in the port' for both.
Files: planning/mods/openblocks.contract/crane_control.json, planning/mods/openblocks.contract/crane_backpack.json
Result: TESTS not applicable (writer A, contract only). E2E not run (no code). Check: make contract-check MOD=openblocks VERBOSE=1, grep openblocks:crane_control: and openblocks:crane_backpack: shows only 'missing, in the contract, not in the port'. I did not open or search planning/mods/openblocks.contract_b/. Java read: ItemCraneControl (onEntitySwing, hasClicked, func_77659_a, onUsingTick, func_77626_a, onLeftClickEntity), CraneRegistry (ensureMagnetExists, getCraneMagnetDistance, getData, Data.updateLength), ItemCraneBackpack (getArmorModel, isValidArmor, onArmorTick, isPointInBlock). No func_ name was looked up in planning/mods/openblocks.names.md. Textures checked in the jar: items/manipulator_idle.png, items/crane_backpack.png, models/crane.png. UNTESTED crane_control: (1) canHarvestBlock false: only a weak check (stone in survival is not broken by 2 s of hits); a break-speed comparison with bare hand is not measurable by a step. (2) boringMode false (every click flips the direction): not tested, since a held number repeats the click every 4 ticks and flips each time, and a single click has no measurable movement; needs a harness step for one click. (3) icon: only manipulator_detected is photo-tested; down, up and locked are not separately measured. (4) the press starting a use of 72000 ticks: only the observable part (movement only while held) is tested, at level 2. (5) the magnet is the holder's own: not tested with two players. (6) stack size 1 is tested through two stacks in the inventory; the creative tab is not measured by any step. UNTESTED crane_backpack: (1) chest-only: the equip into chest is tested; a refusal in other slots has no step that shows it. (2) the armour texture file, the arm following the head yaw and the crouch: the worn photo diff covers the model as a whole. (3) iron armour 6, toughness 0, durability 240 are vanilla values not in the jar (not checked); the wear test checks one point of wear from a hit of 4. ASSUMPTIONS to confirm: (a) the magnet entity id is openblocks:magnet (openblocks-player-magnet must use the same id); (b) a left click is the key attack, down then up: planning/mods/openblocks.steps.md names no left-click step; (c) a number in use_item holds the crane's right click: the steps say numbers are for eating only; the crane is safe because with sneak held each repeated click reads the same sneak state; (d) a command step with a save name, and expect_value with $names; (e) settings crane.doCraneCollisionCheck: the Java says it is not on-line modifiable, so the harness must apply it before the world starts or that scenario tests nothing; (f) beam and line are openblocks:beam and openblocks:line (one id each, base.md); (g) expect_block takes [x,y,z,regex] with a '[' in the regex.

## Resolution

### 2026-12-30T01:56:01Z · @conductor

Contract files for crane_control (11 scenarios) and crane_backpack (11 scenarios) written; make contract-check shows only 'missing ... in the contract, not in the port' for both.
