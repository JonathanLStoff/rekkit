---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-2
labels:
- key:contracts-armour-a
- mod:blood_magic
- role:test-smith
- step:2
- ticket
---

# blood_magic: Contracts of armour, writer a

Write planning/mods/blood_magic.contract/<id>.json for each id covered, through the generator mods/blood_magic/gen_contracts_armour.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: filled_socket, soul_armour_forge, empty_socket, glyph_of_the_adept_enchanter, glyph_of_arcane_potential, stability_glyph, bound_helmet, bound_plate, bound_leggings, bound_boots, water_omega_helmet, water_omega_plate, water_omega_leggings, water_omega_boots, earth_omega_helmet, earth_omega_plate, earth_omega_leggings, earth_omega_boots, wind_omega_helmet, wind_omega_plate, wind_omega_leggings, wind_omega_boots, fire_omega_helmet, fire_omega_plate, fire_omega_leggings, fire_omega_boots, armour_inhibitor.

Size: ~200k tokens.
Covers: filled_socket, soul_armour_forge, empty_socket, glyph_of_the_adept_enchanter, glyph_of_arcane_potential, stability_glyph, bound_helmet, bound_plate, bound_leggings, bound_boots, water_omega_helmet, water_omega_plate, water_omega_leggings, water_omega_boots, earth_omega_helmet, earth_omega_plate, earth_omega_leggings, earth_omega_boots, wind_omega_helmet, wind_omega_plate, wind_omega_leggings, wind_omega_boots, fire_omega_helmet, fire_omega_plate, fire_omega_leggings, fire_omega_boots, armour_inhibitor
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Soul armour forge (ArmourForge), Omega armour (OmegaArmour, OmegaParadigm, OmegaRegistry, OmegaStructureHandler), Gap fill: omega structure check and glyphs
Files: mods/blood_magic/gen_contracts_armour.py

## Comments

### 2026-12-28T21:05:27Z · @test-smith

[test-smith] partial: 27 armour contracts written by mods/blood_magic/gen_contracts_armour.py; 7 scenarios; 3 scenarios rejected as placeholders, and most attributes have no counted read.
Files: mods/blood_magic/gen_contracts_armour.py, planning/mods/blood_magic.contract/filled_socket.json, planning/mods/blood_magic.contract/soul_armour_forge.json, planning/mods/blood_magic.contract/empty_socket.json, planning/mods/blood_magic.contract/glyph_of_the_adept_enchanter.json, planning/mods/blood_magic.contract/glyph_of_arcane_potential.json, planning/mods/blood_magic.contract/stability_glyph.json, planning/mods/blood_magic.contract/armour_inhibitor.json, planning/mods/blood_magic.contract/bound_helmet.json, planning/mods/blood_magic.contract/bound_plate.json, planning/mods/blood_magic.contract/bound_leggings.json, planning/mods/blood_magic.contract/bound_boots.json, planning/mods/blood_magic.contract/water_omega_helmet.json, planning/mods/blood_magic.contract/water_omega_plate.json, planning/mods/blood_magic.contract/water_omega_leggings.json, planning/mods/blood_magic.contract/water_omega_boots.json, planning/mods/blood_magic.contract/earth_omega_helmet.json, planning/mods/blood_magic.contract/earth_omega_plate.json, planning/mods/blood_magic.contract/earth_omega_leggings.json, planning/mods/blood_magic.contract/earth_omega_boots.json, planning/mods/blood_magic.contract/wind_omega_helmet.json, planning/mods/blood_magic.contract/wind_omega_plate.json, planning/mods/blood_magic.contract/wind_omega_leggings.json, planning/mods/blood_magic.contract/wind_omega_boots.json, planning/mods/blood_magic.contract/fire_omega_helmet.json, planning/mods/blood_magic.contract/fire_omega_plate.json, planning/mods/blood_magic.contract/fire_omega_leggings.json, planning/mods/blood_magic.contract/fire_omega_boots.json
TESTS: 7 scenarios added (socket fill, forge empties sockets, forge missing socket, empty socket not counted, two glyph sprites, stability glyph sprite, inhibitor costs no LP). E2E: not run (contract-check only). UNTESTED: no scenario for any bound or omega piece (no equip step; durability and sprite are not read by a step; enchant cap, regen, drain and biome boosts need the omega conversion trigger, whose caller is not read); forge lightning bolt and upgrade-into-piece; anvil non-combination; glyph enchantability and stability (need the enchanting code and omega structure check); empty_socket opacity; inhibitor sprites. contract-check: soul_armour_forge 'forge empties the filled sockets' and 'forge does nothing when one plate socket is missing, and works once it is there', and empty_socket 'forge ignores a plate paradigm of empty sockets' rejected as placeholders because their only reads are expect_block on neighbour blocks, which the checker does not count. Contract-check ran 4 times (limit 3). Faces use AlchemicalWizardry names and fail the sprite-reference check (content author, asset map).
