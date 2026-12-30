---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-ritual_fx_one-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Contracts of ritual_fx_one, writer b

Write the scenarios of these features into planning/mods/blood_magic.contract_b/, through the generator planning/mods/blood_magic.contract_b/gen_ritual_fx_one.py: one file per ritual, <ritual id>.json with "for": ["master_ritual_stone"]. Their attributes stand on that block in planning/mods/blood_magic.features.json, each starting with the feature id: every one gets a scenario of its level whose "covers" repeats its text. A ritual scenario builds the real layout, gives the owner LP, activates it with the crystal, and checks the effect and the LP taken; it must fail when the ritual does nothing. Quirks of the original stay and are named (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 4 features. Ids: ritual_water, ritual_lava, ritual_green_grove, ritual_interdiction, ritual_containment, ritual_binding, ritual_unbinding, ritual_high_jump, ritual_magnetism, ritual_crusher, ritual_speed, ritual_animal_growth, ritual_suffering, ritual_regen, ritual_feathered_knife, ritual_feathered_earth, ritual_gaia, ritual_condor.

Size: ~200k tokens.
Covers: ritual_water, ritual_lava, ritual_green_grove, ritual_interdiction, ritual_containment, ritual_binding, ritual_unbinding, ritual_high_jump, ritual_magnetism, ritual_crusher, ritual_speed, ritual_animal_growth, ritual_suffering, ritual_regen, ritual_feathered_knife, ritual_feathered_earth, ritual_gaia, ritual_condor
Read first: spec Framework, Registration table (`AlchemicalWizardry#initRituals`, costs from `BloodMagicConfiguration#syncConfig`), AW001 to AW018
Files: planning/mods/blood_magic.contract_b/gen_ritual_fx_one.py

## Comments

### 2026-12-30T00:07:12Z · @test-smith

[test-smith] done: Writer b's contracts of all 18 rituals AW001-AW018, 126 scenarios, from the Java by three leaves. make contract-check: 0 problems; make check-mods: OK; a scratch copy with only these files as the contract gives 0 problems naming these rituals. No scenario has been played.
Files: planning/mods/blood_magic.contract_b/gen_ritual_fx_one.py, planning/mods/blood_magic.contract_b/ritual_fx_one_a.py, planning/mods/blood_magic.contract_b/ritual_fx_one_b.py, planning/mods/blood_magic.contract_b/ritual_fx_one_c.py, planning/mods/blood_magic.contract_b/ritual_water.json, planning/mods/blood_magic.contract_b/ritual_lava.json, planning/mods/blood_magic.contract_b/ritual_green_grove.json, planning/mods/blood_magic.contract_b/ritual_interdiction.json, planning/mods/blood_magic.contract_b/ritual_containment.json, planning/mods/blood_magic.contract_b/ritual_binding.json, planning/mods/blood_magic.contract_b/ritual_unbinding.json, planning/mods/blood_magic.contract_b/ritual_high_jump.json, planning/mods/blood_magic.contract_b/ritual_magnetism.json, planning/mods/blood_magic.contract_b/ritual_crusher.json, planning/mods/blood_magic.contract_b/ritual_speed.json, planning/mods/blood_magic.contract_b/ritual_animal_growth.json, planning/mods/blood_magic.contract_b/ritual_suffering.json, planning/mods/blood_magic.contract_b/ritual_regen.json, planning/mods/blood_magic.contract_b/ritual_feathered_knife.json, planning/mods/blood_magic.contract_b/ritual_feathered_earth.json, planning/mods/blood_magic.contract_b/ritual_gaia.json, planning/mods/blood_magic.contract_b/ritual_condor.json
Level 2, every ritual: starts for exactly its cost, one LP short refused, one stone missing refused, weak crystal refused (tier 2).
Java facts (line references also in each file's notes), RitualEffect*.java:
Water: source at y+1 for 25 LP :97-105; reagents :44-79, :108-129. Lava: offensa 50 + 1000 LP a mob :39-60; lava 500 LP :62-87. Growth: speeds 30/20/15/10 :105-111; essence >= 180, 20 LP a plant :31-82. Magnetic: 40 ticks, 50 LP :72-147; radius 3/7/12/31 :191-197. Crushing: time%10==5, lowest first, 7 LP :36-133. AnimalGrowth: every 20 ticks, +100 age, reductus -40, virtus breeding 50 LP :32-92.
Interdiction: range 5, 0.1 x offset, 1 LP on even time :33-92. Containment: range 5/10, -0.05 toward y+3 :41-72. Jumping: 1.5/3.0, 5 LP :29-66. Leap: range 2, up 1.2/0.6, along 3/6, 5 LP :32-146. FeatheredEarth: 20/30/45/64 out, 30/60 up :30-73, :134-140. Flight: +-20, 20/600 ticks :30-67.
Binding: cooldown 200 :111-113, recipes AlchemicalWizardry.java:3031-3037. Unbinding: sanctus :48-58, armour to 5/8/7/4 sockets :61-102, UnbindingRegistry.java:13-19. WellOfSuffering: 25 ticks, 1 or 2 damage, 10 LP x2 x2 to the altar, 2 LP a hit :33-73. Healing: 50 ticks, range 15, 20 LP a mob (60 virtus) :32-86. FeatheredKnife: 20/10 ticks, stops at 0.3/0.7, altar +100, 20 LP :31-91. BiomeChanger: cooldown 200 :244-246, radius 10 :53-104, items :111-179, biome :188-207.
Untested: sanctus filling a fluid tile (water, lava: no vanilla fluid tile); every branch about a player who is not the owner (reductus in water, lava, condor; magicales in the knife): one player; crusher fortune (random; and the Java never calls isSilkTouch/getFortuneLevel from performEffect, :178-220); gaia's blood stone brick border (biome cells are 4 blocks); without a scenario of their own: potentia (suffering), praesidium (regen), reductus (knife).
Assumed, not proven: potion ids blood_magic:drowning, fire_fuse, planar_binding, feather_fall, flight (the outline names no ids); `insert` on arcane_plinth; motion thresholds computed, not measured. The scenarios set gamerule advance_time true, since the effects read the world's day time. May flake: wheat growth (random), binding output struck by a late lightning bolt.
The brief was cut at its limit of 12,000 tokens (ticket too big).

## Resolution

### 2026-12-30T00:07:12Z · @conductor

Writer b's contracts of all 18 rituals AW001-AW018, 126 scenarios, from the Java by three leaves. make contract-check: 0 problems; make check-mods: OK; a scratch copy with only these files as the cont
