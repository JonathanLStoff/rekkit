---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:items-test-b-features
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contracts for recipes, held_gun and both held models (contract_b)

Write the four feature contracts in planning/mods/gravrust_gun.contract_b/ from the Java and the outline, with a level 2 scenario for every attribute of each. recipes: both shaped recipes give one gun, the glowstone block the normal one, the nether star the supercharged one. held_gun: digging, hitting, block use and entity use do nothing with a gun in the main hand and work again with another item; the hand rises on a slot change and equip plays once it is up. gun_model_simple: drawn in hand with forceCustomModel 1. gun_model_fancy: drawn with its glow by default and with forceCustomModel 2. Done: the files parse and every attribute is in some scenario's covers.

Size: ~130k tokens.
Covers: recipes, held_gun, gun_model_simple, gun_model_fancy
Read first: spec Gun recipes, Held gun stops normal clicks, Gun raise and equip sound, Gun arm pose, Held gun model choice, Held gun model files
Java: TickHandlerClient#preRenderTick, ItemRenderGraviGun#renderItem
Files: planning/mods/gravrust_gun.contract_b/recipes.json, planning/mods/gravrust_gun.contract_b/held_gun.json, planning/mods/gravrust_gun.contract_b/gun_model_simple.json, planning/mods/gravrust_gun.contract_b/gun_model_fancy.json

## Comments

### 2026-12-28T16:26:02Z · @test-smith

[test-smith] done: Four feature contracts written in contract_b (29 level 2 scenarios); they parse and every outlined attribute is covered. No scenario has been played: the mod has no code yet, and the e2e dry run stops on the scaffold's creative tab.
Files: planning/mods/gravrust_gun.contract_b/recipes.json, planning/mods/gravrust_gun.contract_b/held_gun.json, planning/mods/gravrust_gun.contract_b/gun_model_simple.json, planning/mods/gravrust_gun.contract_b/gun_model_fancy.json
STATUS: done
TESTS: 29 scenarios added (recipes 4, held_gun 12, gun_model_simple 4, gun_model_fancy 9), none played. cargo test passes (1 existing test, none added). contract-check OWNER=test-smith passes, but it may read only the merged contract, so do not take it as a check of these files. e2e-gen: nothing new.
E2E: dry-run FAIL, before it reaches any scenario: data/gravrust_gun/horizon/creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item yet. Not caused by these files. Run it again once the items exist.
SKIPPED FOR NOW: the 4 simple and 6 of the 9 fancy scenarios change settings with `ctl config` and carry with: harness_config_step, as settings.json does, so they are skipped until the harness has that step. gun_model_simple therefore has no scenario that can run today; gun_model_fancy has 3 (both guns drawn by default, glow in a dark room for each gun).
UNTESTED:
- equip sound: no step known to read a played sound. The raise scenarios list the attribute in covers but show only the hand going down, up, staying up, and changing at once in its own slot.
- server side of the held gun's stops: every click goes through the real mouse, so the client stops it first.
- no arm swing and no cracks: expect_photo is only known to show that two photos differ, not that they are equal.
- that the default model equals forceCustomModel 2: same reason. Shown: each differs from the simple model and from the flat sprite.
- third person on a player: a player's arms sway, which could pass any comparison, so an armor stand holds the gun instead.
- recipes has no attributes in the outline, so its covers lists are empty.
TO CHECK ON FIRST PLAY: see the photo checks fail once, above all the dark room glow (it must fail with the glow layer missing; the comparison threshold is unknown to me), and the timing of the raise scenarios, which run at tick rate 2.
INDEPENDENCE: I did not open planning/mods/gravrust_gun.contract/, but the brief printed the names of writer A's 23 scenarios for these features, so I saw those before writing. I read scenarios of my own folder (gravrust_gun, settings, sounds) for step style. Some crafting and held gun checks overlap with the gun item files there.

## Resolution

### 2026-12-28T16:26:02Z · @conductor

Four feature contracts written in contract_b (29 level 2 scenarios); they parse and every outlined attribute is covered. No scenario has been played: the mod has no code yet, and the e2e dry run stops
