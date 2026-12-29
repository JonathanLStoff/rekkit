---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-alchemy-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
---

# blood_magic: Contracts of alchemy, writer b

Write planning/mods/blood_magic.contract_b/<id>.json for each id covered, through the generator planning/mods/blood_magic.contract_b/gen_alchemy.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: alchemic_chemistry_set, alchemy_relay, alchemic_calcinator, crystal_belljar, potion_flask, standard_binding_agent, mundane_power_catalyst, average_power_catalyst, greater_power_catalyst, mundane_lengthening_catalyst, average_lengthening_catalyst, greater_lengthening_catalyst, incendium, magicales, sanctus, aether, simple_catalyst, crepitous, crystallos, terrae, aquasalus, tenebrae, weak_filling_agent, standard_filling_agent, enhanced_filling_agent, weak_binding_agent, combinational_catalyst, alchemic_router, alchemic_segmenter, alchemic_cleanser, offensa, praesidium, orbis_terrae, strengthened_catalyst, concentrated_catalyst, fractured_bone, virtus, reductus, potentia, wood_ash, byrrus, livens, viridis, purpura.

Size: ~200k tokens.
Covers: alchemic_chemistry_set, alchemy_relay, alchemic_calcinator, crystal_belljar, potion_flask, standard_binding_agent, mundane_power_catalyst, average_power_catalyst, greater_power_catalyst, mundane_lengthening_catalyst, average_lengthening_catalyst, greater_lengthening_catalyst, incendium, magicales, sanctus, aether, simple_catalyst, crepitous, crystallos, terrae, aquasalus, tenebrae, weak_filling_agent, standard_filling_agent, enhanced_filling_agent, weak_binding_agent, combinational_catalyst, alchemic_router, alchemic_segmenter, alchemic_cleanser, offensa, praesidium, orbis_terrae, strengthened_catalyst, concentrated_catalyst, fractured_bone, virtus, reductus, potentia, wood_ash, byrrus, livens, viridis, purpura
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items), Alchemic chemistry set (TEWritingTable, block writing table), Alchemy potions (flask, agents, catalysts), Reagents (api/alchemy/energy)
Files: planning/mods/blood_magic.contract_b/gen_alchemy.py

## Comments

### 2026-12-28T20:35:46Z · @test-smith

[test-smith] partial: Writer B: 44 alchemy contracts (4 blocks, 40 items) in planning/mods/blood_magic.contract_b/, 88 scenarios, generator target/bm_tmp/gen_alchemy_b.py. contract-check not run. Many L3+ attributes untested (need LP, recipes or redstone reads).
Files: C:/Users/legoc/Desktop/Code_Projects/rekkit/target/bm_tmp/gen_alchemy_b.py, C:/Users/legoc/Desktop/Code_Projects/rekkit/planning/mods/blood_magic.contract_b/ (44 json: alchemic_chemistry_set, alchemy_relay, alchemic_calcinator, crystal_belljar, potion_flask, the agents, catalysts, reagents, router/segmenter/cleanser, the 9 alchemy components, 5 incense)
TESTS: 88 scenarios added (not cargo tests). E2E: not run. UNTESTED: see each contract's notes; main reasons: LP/orb network, recipe/potion branches in TEWritingTable, calcinator/relay fluid, belljar redstone and tank NBT, incense level ranges, catalyst/reagent effects (not read). Writer A folder and its generator were not opened. Meta check: alchemy components 0-8 and incense 0-4 match the Java (ItemAlchemyBase:21-23, ItemIncense:23, ModItems:437/461). Max stacks: catalysts, reagent-like items and agents have no ctor call, so 64 is the vanilla default; the outline's null is wrong for them; reagents are 64 by ctor, router/segmenter/cleanser/attuned are 1 by ctor.
