---
created: 2026-12-28
updated: 2026-12-28
type: task
status: needs-info
priority: normal
epic: blood-magic-2
labels:
- key:contracts-armour-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
---

# blood_magic: Contracts of armour, writer b

Write planning/mods/blood_magic.contract_b/<id>.json for each id covered, through the generator planning/mods/blood_magic.contract_b/gen_armour.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: filled_socket, soul_armour_forge, empty_socket, glyph_of_the_adept_enchanter, glyph_of_arcane_potential, stability_glyph, bound_helmet, bound_plate, bound_leggings, bound_boots, water_omega_helmet, water_omega_plate, water_omega_leggings, water_omega_boots, earth_omega_helmet, earth_omega_plate, earth_omega_leggings, earth_omega_boots, wind_omega_helmet, wind_omega_plate, wind_omega_leggings, wind_omega_boots, fire_omega_helmet, fire_omega_plate, fire_omega_leggings, fire_omega_boots, armour_inhibitor.

Size: ~200k tokens.
Covers: filled_socket, soul_armour_forge, empty_socket, glyph_of_the_adept_enchanter, glyph_of_arcane_potential, stability_glyph, bound_helmet, bound_plate, bound_leggings, bound_boots, water_omega_helmet, water_omega_plate, water_omega_leggings, water_omega_boots, earth_omega_helmet, earth_omega_plate, earth_omega_leggings, earth_omega_boots, wind_omega_helmet, wind_omega_plate, wind_omega_leggings, wind_omega_boots, fire_omega_helmet, fire_omega_plate, fire_omega_leggings, fire_omega_boots, armour_inhibitor
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Soul armour forge (ArmourForge), Omega armour (OmegaArmour, OmegaParadigm, OmegaRegistry, OmegaStructureHandler), Gap fill: omega structure check and glyphs
Files: planning/mods/blood_magic.contract_b/gen_armour.py

## Comments

### 2026-12-28T21:50:14Z · @test-smith

[test-smith] blocked: Not started. The orchestrator session ran make fleet-task for this ticket only to look at the brief; no contract file was written and nothing was checked.
No attempt was made at the ticket itself, so this should not count as a failed try: leave it open and give it to a test-smith. Seen while reading: the brief is cut at 12,000 tokens before its contract format section, which stopped the workers of blood-magic-contracts-17 and -19. Tell the worker to read `make contract-check SCHEMA=1` and the mod-spec skill sections 'Outline file and contracts' and 'Test levels'.
