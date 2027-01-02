---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:items-test-gravity-gun
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contract for gravrust_gun (contract)

Write planning/mods/gravrust_gun.contract/gravrust_gun.json from the Java and the outline: name "GravRust Gun", no extra tooltip line, sprite gravigun/items.png#0, max_stack 1, durability null, and a level 2 scenario for every attribute of gravrust_gun in the outline. Scenarios for the clicks: with the gun held, attacking a block leaves it, using a chest opens no screen, attacking a mob leaves its health. A block more than 4 blocks away must stay put; a mob 8 blocks away comes in. Done: the file parses, every attribute is in some scenario's covers, and make contract-check lists only missing work of builders for it.

Size: ~70k tokens.
Covers: gravrust_gun
Read first: spec Gun items, Gun recipes, Held gun stops normal clicks, 2.4 Pick up, 2.5 Pull from a distance, 2.7 Launch
Java: ItemGraviGun:7-52, CommonProxy#initModPart
Files: planning/mods/gravrust_gun.contract/gravrust_gun.json

## Comments

### 2026-12-28T15:50:43Z · @test-smith

[test-smith] done: Contract for gravrust_gun written: 14 level 2 scenarios cover all 10 attributes. The e2e dry-run fails until the item is built, and no scenario has been played yet.
Files: planning/mods/gravrust_gun.contract/gravrust_gun.json
STATUS: done
TESTS: 14 contract scenarios added, none played (the item does not exist in the port). cargo test: pass (1 existing test). contract-check: the only line left for gravrust_gun is 'in the contract, not in the port' (content-author); the other 12 are supercharged_gravity_gun's.
E2E: dry-run FAIL: data/gravrust_gun/horizon/creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item of the mod yet. e2e-gen added nothing.
UNTESTED: every attribute has a scenario, but some parts are judged only by a person looking at the photo, following the scenario's text: no extra tooltip line, 3D model rather than flat sprite in the hand, flat sprite in the inventory and on the ground. Those photo checks only prove that something is drawn. The arm pose is checked by pixels in the left arm's region [0.44,0.54,0.48,0.67], which I calculated from the camera geometry and did not measure: correct it at the first drawn run if it misses the arm. Not covered here: the off hand, no arm swing, fuel, sounds.
Controls: the attack, use, durability and crafting scenarios repeat the same action without the gun (or without the glowstone), to show the check can fail. Photo names: gravity_gun_*. Another writer's block_look.json in the same folder was read for the format of the mouse and photo steps; no contract_b folder was opened.

## Resolution

### 2026-12-28T15:50:43Z · @conductor

Contract for gravrust_gun written: 14 level 2 scenarios cover all 10 attributes. The e2e dry-run fails until the item is built, and no scenario has been played yet.
