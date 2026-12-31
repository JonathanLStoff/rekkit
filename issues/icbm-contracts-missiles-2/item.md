---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-2-scaffold
labels:
- key:contracts-missiles-b
- mod:icbm
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Contracts of missiles, writer b

Write planning/mods/icbm.contract_b/<id>.json for each id covered, through the generator planning/mods/icbm.contract_b/gen_missiles.py. Spec: planning/mods/icbm.parts/{missiles,blasts_basic,blasts_waves,blasts_big}.md and .features.json (each attribute there gets a scenario). Brief: target/fleet/prompts/icbm-contracts.md. Ids: fragment, light_beam, flying_block, condensed_missile, shrapnel_missile, incendiary_missile, chemical_missile, anvil_missile, repulsive_missile, attractive_missile, fragmentation_missile, contagious_missile, sonic_missile, breaching_missile, rejuvenation_missile, thermobaric_missile, nuclear_missile, emp_missile, exothermic_missile, endothermic_missile, anti_gravitational_missile, ender_missile, hypersonic_missile, antimatter_missile, red_matter_missile, anti_ballistic_missile, cluster_missile, nuclear_cluster_missile, homing_missile, missile_module, rocket_launcher, missile.

Size: ~200k tokens.
Covers: fragment, light_beam, flying_block, condensed_missile, shrapnel_missile, incendiary_missile, chemical_missile, anvil_missile, repulsive_missile, attractive_missile, fragmentation_missile, contagious_missile, sonic_missile, breaching_missile, rejuvenation_missile, thermobaric_missile, nuclear_missile, emp_missile, exothermic_missile, endothermic_missile, anti_gravitational_missile, ender_missile, hypersonic_missile, antimatter_missile, red_matter_missile, anti_ballistic_missile, cluster_missile, nuclear_cluster_missile, homing_missile, missile_module, rocket_launcher, missile
Files: planning/mods/icbm.contract_b/gen_missiles.py

## Comments

### 2026-12-28T08:34:43Z · @test-smith

[test-smith] partial: Writer b wrote 32 contract files for the missile group via planning/mods/icbm.contract_b/gen_missiles.py; all parse as JSON. Scenarios cover stack/give, hand-held launch, not-fired and entity summon; flight, detonation, recipes, meta and bans are untested.
Files: planning/mods/icbm.contract_b/gen_missiles.py, planning/mods/icbm.contract_b/<22 kind missiles>.json (condensed_missile .. red_matter_missile), planning/mods/icbm.contract_b/<4 specials>.json (anti_ballistic_missile, cluster_missile, nuclear_cluster_missile, homing_missile), planning/mods/icbm.contract_b/missile_module.json, planning/mods/icbm.contract_b/rocket_launcher.json, planning/mods/icbm.contract_b/missile.json, fragment.json, flying_block.json, light_beam.json
TESTS: 0 added by hand; 32 contract files generated, 2 scenarios for each kind missile and module, 1 for specials, launcher and entities, 0 for light_beam; 0 pass/fail (the port does not exist yet). E2E: not run, the generator writes contracts only and the ids have no content yet; make e2e-gen not run. Scenario counts: 22 kinds x 2, 4 specials x 1, module 2, launcher 1, fragment 1, flying_block 1, missile 1, light_beam 0. Entities use the tagged display selectors from the coordinator (minecraft:item_display,tag=icbm_missile, icbm_fragment; minecraft:block_display,tag=icbm_flying_block); no rustbm:missile entity type. Facts missing (left out, not guessed): rocket_launcher sprite and max_stack (outline says no icon index and gives no stack size); rocket_launcher max joules; the item NBT key for its energy (the launch scenario gives custom_data={energy:100000} as an assumption); light_beam has no L1 attribute and no sprite or tag in the outline beyond the brief selector. UNTESTED: L1 model drawing on every item (contract-check pixel compare, not a scenario); L3 flight and detonation of every kind and special (needs a flight-tracking step and a target built on terrain); L3 cluster and homing effects; L4 shapeless recipes (no craft step in the schema); L5 meta saving (the port uses one item id per kind, so the meta is not a separate test); L7 banned spots; L3 of fragment, flying_block and light_beam (lifetime, damage, landing). Lint: python scripts/qa/lint_scenarios.py rustbm lists each step item id as unknown, expected before the port exists; its mod-wide output also named other writer-group files (names only, I did not open the other folder). Writer b saw only its own folder.

### 2026-12-28T09:24:55Z · @test-smith

[test-smith] done: Both missile generators now read attribute lines from planning/mods/icbm.features.json at run time; covers name lines by exact text. Coverage is 27 of 285 lines (was 80 of 265 on the parts file), because the earlier covers claimed lines whose model, icon, recipe or saved-meta parts the steps never check; those are removed. Both generators run, lint has only expected give/hold lines for unregistered ids, contract-compare has no DIFFERS for the group.
Files: mods/icbm/gen_contracts_missiles.py, planning/mods/icbm.contract_b/gen_missiles.py, planning/mods/icbm.contract/<32 ids>.json, planning/mods/icbm.contract_b/<32 ids>.json
{"counts": "A and B: 32 files, 285 attribute lines, 27 covered, 28 scenarios.", "covered": ["22 kinds: 0..12 fired by the hand-held launcher (13 lines); 13..21 not fired (9 lines)", "4 specials: does not fire specials (4 lines)", "rocket_launcher: L5 energy in the item NBT, checked by a 5000 J fire and a 4999 J refusal (1 line, both scenarios)"], "steps_missing": ["no recipe step (craft or expect_recipe): the L4 recipe lines stay open; contract-check compares recipe files instead", "no drop or pick-up step: the kind saved with the stack (L5) cannot be tested", "no entity position read: flight per kind and the launcher's 100-block target and straight flight cannot be checked (expect_entity only counts within a radius of the player); if a radius-from-point form exists, the flight scenarios can be added", "no item NBT read: the launcher's joules after a launch (5000 J spent) and stack meta cannot be read; a ctl inventory regex on custom data would need the exact key format"], "left_open_with_reason": ["kind L1 model, icon, ItemID and creative tab: only the eye sees them", "kind L3 flight and explosion per kind: the kind's effect is a blast; blasts group tests it", "kind L7 and launcher protected spot, missile L6 chunk loading, banned spots: need a region ban or chunk config with no step", "launcher L4 no entity interaction, L6 no automation: no dispenser or entity step written yet", "missile entity lines: placement, hitbox, flight modes, detonation, tracker, saved fields: need position or NBT reads", "fragment, flying_block, light_beam: made only by blasts; a summon would test the game's display entity, so they are tested in the blast group", "missile_module: ingredient only, no use step needed beyond no-entity, not written"], "dropped_previous_claims": "Earlier covers named whole lines (model, icon, recipe, meta, stack) where the steps check only the give or the fire. Those are no longer claimed."}

## Resolution

### 2026-12-28T09:24:55Z · @conductor

Both missile generators now read attribute lines from planning/mods/icbm.features.json at run time; covers name lines by exact text. Coverage is 27 of 285 lines (was 80 of 265 on the parts file), beca
