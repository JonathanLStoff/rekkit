---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-alchemy-a
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
---

# blood_magic: Contracts of alchemy, writer a

Write planning/mods/blood_magic.contract/<id>.json for each id covered, through the generator mods/blood_magic/gen_contracts_alchemy.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: alchemic_chemistry_set, alchemy_relay, alchemic_calcinator, crystal_belljar, potion_flask, standard_binding_agent, mundane_power_catalyst, average_power_catalyst, greater_power_catalyst, mundane_lengthening_catalyst, average_lengthening_catalyst, greater_lengthening_catalyst, incendium, magicales, sanctus, aether, simple_catalyst, crepitous, crystallos, terrae, aquasalus, tenebrae, weak_filling_agent, standard_filling_agent, enhanced_filling_agent, weak_binding_agent, combinational_catalyst, alchemic_router, alchemic_segmenter, alchemic_cleanser, offensa, praesidium, orbis_terrae, strengthened_catalyst, concentrated_catalyst, fractured_bone, virtus, reductus, potentia, wood_ash, byrrus, livens, viridis, purpura.

Size: ~200k tokens.
Covers: alchemic_chemistry_set, alchemy_relay, alchemic_calcinator, crystal_belljar, potion_flask, standard_binding_agent, mundane_power_catalyst, average_power_catalyst, greater_power_catalyst, mundane_lengthening_catalyst, average_lengthening_catalyst, greater_lengthening_catalyst, incendium, magicales, sanctus, aether, simple_catalyst, crepitous, crystallos, terrae, aquasalus, tenebrae, weak_filling_agent, standard_filling_agent, enhanced_filling_agent, weak_binding_agent, combinational_catalyst, alchemic_router, alchemic_segmenter, alchemic_cleanser, offensa, praesidium, orbis_terrae, strengthened_catalyst, concentrated_catalyst, fractured_bone, virtus, reductus, potentia, wood_ash, byrrus, livens, viridis, purpura
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Alchemic chemistry set (TEWritingTable, block writing table), Alchemy potions (flask, agents, catalysts), Reagents (api/alchemy/energy)
Files: mods/blood_magic/gen_contracts_alchemy.py

## Comments

### 2026-12-28T20:33:01Z · @test-smith

[test-smith] partial: 44 alchemy contracts written by writer A (46 scenarios); stack and drop scenarios still need the checker's pattern; sprite attributes untested.
Files: target/bm_tmp/gen_alchemy_a.py
TESTS: 46 scenarios added, checker not clean. E2E: not run. UNTESTED: sprite on every item and block (pixel compare, no step); crafting branches of the writing table (insert fills first free slot only); calcinator LP and buffer; belljar and relay tank fills; binding agent rolls; incense EnumIncense values and knife; reagent source for incendium. Doubtful readings: doesIncenseHaveUniqueTexture returns false so wood ash uses baseIncenseItem.png; binding failure blast position differs between outline (x,y+1,z) and spec (flask position, no block damage). Outline metas for base items and incense confirmed against Java. Writer B folder not read.
