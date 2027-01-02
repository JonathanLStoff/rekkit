---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:items-test-features
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contracts for recipes, held_gun and both held models (contract)

Write the four feature contracts in planning/mods/gravrust_gun.contract/ from the Java and the outline, with a level 2 scenario for every attribute of each. recipes: both shaped recipes give one gun, the glowstone block the normal one, the nether star the supercharged one. held_gun: digging, hitting, block use and entity use do nothing with a gun in the main hand and work again with another item; the hand rises on a slot change and equip plays once it is up. gun_model_simple: drawn in hand with forceCustomModel 1. gun_model_fancy: drawn with its glow by default and with forceCustomModel 2. Done: the files parse and every attribute is in some scenario's covers.

Size: ~130k tokens.
Covers: recipes, held_gun, gun_model_simple, gun_model_fancy
Read first: spec Gun recipes, Held gun stops normal clicks, Gun raise and equip sound, Gun arm pose, Held gun model choice, Held gun model files
Java: TickHandlerClient#preRenderTick, ItemRenderGraviGun#renderItem
Files: planning/mods/gravrust_gun.contract/recipes.json, planning/mods/gravrust_gun.contract/held_gun.json, planning/mods/gravrust_gun.contract/gun_model_simple.json, planning/mods/gravrust_gun.contract/gun_model_fancy.json

## Comments

### 2026-12-28T16:20:32Z · @test-smith

[test-smith] done: Four feature contracts written (23 level 2 scenarios); they parse and every outlined attribute is covered. None has been played: the mod's items do not exist yet, and the model scenarios need the harness to apply a scenario's settings.
Files: planning/mods/gravrust_gun.contract/recipes.json, planning/mods/gravrust_gun.contract/held_gun.json, planning/mods/gravrust_gun.contract/gun_model_simple.json, planning/mods/gravrust_gun.contract/gun_model_fancy.json
STATUS: done
TESTS: 23 scenarios added (recipes 2, held_gun 15, gun_model_simple 3, gun_model_fancy 3), not played. cargo test passes (no tests of ours in it). contract_check reports nothing for the four features; e2e_harness.scenario_steps expands all 23.
E2E: dry-run FAIL, before it reaches the scenarios: creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item of the mod yet. e2e-gen added nothing.
UNTESTED: (1) the server's own refusal of a click (left_click_block, attack_entity, on_item_use_first, use_item, entity_interact): every harness click goes through the client, which already stops it, so the scenarios prove the result, not each side; the attribute is still listed in covers. (2) the equip sound: horizon-ctl is not known to report sounds; the scenario plays the moments and says what a person should hear. (3) the rise itself: photo_held_rise_*_moving.png is for a person, only the end position is checked. (4) Fast graphics: no such preset in Horizon (spec), only forceCustomModel is tested. (5) grips and gauges in third person: photos for a person.
Photo thresholds (min_changed, max_changed, regions) are estimates, never calibrated on a real picture: if one fails on a right-looking picture, send it back here.
The model scenarios use "settings": {"client.forceCustomModel": n}, as fuel.json does. They compare pictures between scenarios, so play each model file's scenarios together and in order. With the settings ignored they fail, they do not pass falsely. recipes has no attributes in the outline; its scenarios cover the ticket's sentence. contract_b was not seen.

## Resolution

### 2026-12-28T16:20:32Z · @conductor

Four feature contracts written (23 level 2 scenarios); they parse and every outlined attribute is covered. None has been played: the mod's items do not exist yet, and the model scenarios need the harn
