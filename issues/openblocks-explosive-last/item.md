---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:enchant-enchantments-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: explosive / last_stand / flim_flam: contract (writer A)

Write one contract file per name from the Java: explosive, last_stand and flim_flam (the three enchantments). Each: the enchantment's id from its config key (211, 212, 213; the port has no numeric id), max level, table weight 2, minimum and maximum enchantability per level, the supported items (armour for explosive and last stand, every item for flim flam), creative-list presence (books, no recipe for explosive and last stand), and a scenario per attribute of planning/mods/openblocks.parts/enchant.features.json for these three enchantments. Done: the files exist and make contract-check passes for each name.

Size: ~90k tokens.
Covers: explosive_enchantment, last_stand_enchantment, flim_flam_enchantment
Read first: spec Explosive enchantment (EnchantmentExplosive, ExplosiveEnchantmentsHandler), Last Stand enchantment (EnchantmentLastStand, LastStandEnchantmentsHandler), Flim Flam enchantment (EnchantmentFlimFlam, FlimFlamEnchantmentsHandler)
Java: EnchantmentExplosive, EnchantmentLastStand, EnchantmentFlimFlam
Files: planning/mods/openblocks.contract/explosive.json, planning/mods/openblocks.contract/last_stand.json, planning/mods/openblocks.contract/flim_flam.json

## Comments

### 2026-12-30T02:16:07Z · @test-smith

[test-smith] done: Writer A contract files for the enchantments explosive (18 scenarios), last_stand (10) and flim_flam (6); every attribute with a testable part has a scenario; chance-only and sound attributes are left out and named in notes.
Files: planning/mods/openblocks.contract/explosive.json, planning/mods/openblocks.contract/last_stand.json, planning/mods/openblocks.contract/flim_flam.json
TESTS: 34 scenarios added (explosive 18, last_stand 10, flim_flam 6); py -3 target/fleet/check_steps.py explosive last_stand flim_flam prints 34 scenarios checked, no errors. E2E: not run (test-writer mode, no game). CONTRACT-CHECK: make contract-check MOD=openblocks VERBOSE=1 prints no line for openblocks:explosive, last_stand or flim_flam (the checker lists only block and item contracts), so it names no problem for them; the contract file's fields (kind, enchant_id, max_level, weight, min_cost, max_cost, recipes, use) are my own shape since no enchantment contract existed to copy. Java checked: max levels 3/2/4 and enchantability (func_77321_a, func_77317_b) match the outline; ExplosiveEnchantmentsHandler onFall/onJump/onDamage/tryUseEnchantment/tryUseUpperArmor/createExplosionForEntity/JumpInfo.modifyVelocity; LastStandEnchantmentsHandler.onHurt; FlimFlamEnchantmentsHandler.onDamage. UNTESTED, with reason: (1) explosive table weight and min/max cost, the creative list and the table offers: no step reads enchantability or the random enchanting-table offers, so only max level is covered (by enchant command + inventory) and the book carrying the enchantment; (2) explosive L5 sound and particles: a person listens, named in the use text; (3) explosive exact multiplier and blast power numbers: the jump height is measured as a bound (> 3x or > 5x the bare jump) because drag changes the exact height, and blast damage to the wearer is not separated from fall damage; the sqrt cap (5.0 / 7.5 / 10.0) is not reached (needs a fall of 25+ blocks), so the cap is untested; (4) explosive destructive grief at level 3: not tested; (5) explosive attacks from arrow and player sources: only mob_attack steps are used; (6) flim_flam L3 diff, the d20 rolls and forceNext and the luck below -30: the luck is an extended property no step reads, and the dice are random with no setting; left untested; (7) flim_flam L4 pranks: random server ticks, no step; left untested; (8) flim_flam min/max cost and table weight: same as (1). Last stand uses minecraft:magic damage (ignores armour) so the health and XP numbers are exact; XP is set and read with experience set/query. Scenarios for the crafting recipes use the crafter over a chest, like the steps doc example; the output is read by data get block Items[0] at the chest.

## Resolution

### 2026-12-30T02:16:07Z · @conductor

Writer A contract files for the enchantments explosive (18 scenarios), last_stand (10) and flim_flam (6); every attribute with a testable part has a scenario; chance-only and sound attributes are left
