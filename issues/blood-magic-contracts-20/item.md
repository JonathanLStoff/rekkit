---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:contracts-ritual_fx_two-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Contracts of ritual_fx_two, writer b

Write the scenarios of these features into planning/mods/blood_magic.contract_b/, through the generator planning/mods/blood_magic.contract_b/gen_ritual_fx_two.py: one file per ritual, <ritual id>.json with "for": ["master_ritual_stone"]. Their attributes stand on that block in planning/mods/blood_magic.features.json, each starting with the feature id: every one gets a scenario of its level whose "covers" repeats its text. A ritual scenario builds the real layout, gives the owner LP, activates it with the crystal, and checks the effect and the LP taken; it must fail when the ritual does nothing. Quirks of the original stay and are named (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 4 features. Ids: ritual_falling_tower, ritual_ballad_of_alchemy, ritual_expulsion, ritual_supression, ritual_zephyr, ritual_harvest, ritual_conduit, ritual_ellipsoid, ritual_evaporation, ritual_spawn_ward, ritual_veil_of_evil, ritual_full_stomach, ritual_convocation, ritual_symmetry, ritual_stalling, ritual_crafting, ritual_phantom_hands, ritual_sphere_island.

Size: ~200k tokens.
Covers: ritual_falling_tower, ritual_ballad_of_alchemy, ritual_expulsion, ritual_supression, ritual_zephyr, ritual_harvest, ritual_conduit, ritual_ellipsoid, ritual_evaporation, ritual_spawn_ward, ritual_veil_of_evil, ritual_full_stomach, ritual_convocation, ritual_symmetry, ritual_stalling, ritual_crafting, ritual_phantom_hands, ritual_sphere_island
Read first: spec Framework, Blood Magic rituals AW019-AW036 (slice b)
Files: planning/mods/blood_magic.contract_b/gen_ritual_fx_two.py

## Comments

### 2026-12-30T00:07:14Z · @test-smith

[test-smith] partial: INTERIM, replaced when the leaves return: shared generator and the 18 rune layouts are written (all 18 layouts evaluated from the Java and equal to the outline's). Three leaves are still writing the effect scenarios; no ritual contract is confirmed yet and no check has been run.
Files: planning/mods/blood_magic.contract_b/gen_ritual_fx_two.py, planning/mods/blood_magic.contract_b/fx_two_layouts.py
Pending: fx_two_a.py, fx_two_b.py, fx_two_c.py and the 18 ritual_*.json; contract-check and check-mods not run.

### 2026-12-30T00:10:29Z · @test-smith

[test-smith] done: Writer b's contracts of all 18 ritual_fx_two rituals: 138 scenarios, every outline attribute covered at its own level, validated statically on a scratch copy with 0 problems. Not played in the game.
Files: planning/mods/blood_magic.contract_b/gen_ritual_fx_two.py, planning/mods/blood_magic.contract_b/fx_two_layouts.py, planning/mods/blood_magic.contract_b/fx_two_a.py, planning/mods/blood_magic.contract_b/fx_two_b.py, planning/mods/blood_magic.contract_b/fx_two_c.py, planning/mods/blood_magic.contract_b/ritual_falling_tower.json, planning/mods/blood_magic.contract_b/ritual_ballad_of_alchemy.json, planning/mods/blood_magic.contract_b/ritual_expulsion.json, planning/mods/blood_magic.contract_b/ritual_supression.json, planning/mods/blood_magic.contract_b/ritual_zephyr.json, planning/mods/blood_magic.contract_b/ritual_harvest.json, planning/mods/blood_magic.contract_b/ritual_conduit.json, planning/mods/blood_magic.contract_b/ritual_ellipsoid.json, planning/mods/blood_magic.contract_b/ritual_evaporation.json, planning/mods/blood_magic.contract_b/ritual_spawn_ward.json, planning/mods/blood_magic.contract_b/ritual_veil_of_evil.json, planning/mods/blood_magic.contract_b/ritual_full_stomach.json, planning/mods/blood_magic.contract_b/ritual_convocation.json, planning/mods/blood_magic.contract_b/ritual_symmetry.json, planning/mods/blood_magic.contract_b/ritual_stalling.json, planning/mods/blood_magic.contract_b/ritual_crafting.json, planning/mods/blood_magic.contract_b/ritual_phantom_hands.json, planning/mods/blood_magic.contract_b/ritual_sphere_island.json
Validation: contract_check on a scratch copy (target/fleet/scratch/blood-magic-contracts-20/validate.py; only these 18 files plus the outline): 0 problems for these rituals. make contract-check 0 problems, make check-mods OK (these skip contract_b). NOT PLAYED: every scenario is unproven in the game. All 18 layouts were evaluated from each getRitualComponentList and equal the outline's.
Start scenarios (generated): full layout pays the activation LP; one rune missing, one LP short and (level 2) a weak crystal are refused.
Facts by ritual (Java file:lines; not tested):
falling_tower RitualEffectSummonMeteor:23-81; not tested: low-essence potion (refresh is 0, cannot run), impact, spawn height 257.
ballad RitualEffectAutoAlchemy:26-308; 10 LP per item moved, one output a run, one input per run at worldTime%10==0, potentia drained only while the table works (117-122); not tested: nausea, acceleration value.
conduit RitualEffectLifeConduit:20-66, TEAltar:277-323,715-727; not tested: 15-block horizontal limit, last altar wins.
convocation RitualEffectDemonPortal:51-122, TEAltar:105-107; not tested: lightning. Two scenarios wait 2800 ticks.
symmetry RitualEffectOmegaTest:37-126, OmegaStructureHandler:15-176, OmegaParadigm:35-73, OmegaParadigmWater:18, AlchemicalWizardryEventHooks:93-138,220-229; not tested: exact duration, random enchantments.
stalling RitualEffectOmegaStalling:22-51; the LP drain is the only proof, the stall itself is not readable. Runs the symmetry ritual first.
expulsion RitualEffectExpulsion:36-166; not tested: 300-block virtus teleport, reagent amounts. Non-owner is simulated by master stone NBT (owner, isActive, currentRitualString, direction); the teleport target is random.
zephyr RitualEffectItemSuction:24-76, 5 LP per item entity; not tested: reagent drain per item.
harvest RitualEffectHarvest:21-77.
full_stomach RitualEffectFullStomach:22-78; not tested: 16-block range.
crafting RitualEffectCrafting:34-317; not tested: container items, potentia/virtus amounts.
phantom_hands RitualEffectItemRouting:30-198, RoutingFocus:26-90; not tested: amount limits, other focus logics.
supression RitualEffectSupression:25-118; not tested: both reagents (radius 30).
ellipsoid RitualEffectEllipsoid:25-160; not tested: nausea under 5 LP.
evaporation RitualEffectEvaporation:21-186, TESpectralContainer:32-76; not tested: gold and diamond ranges.
spawn_ward / veil_of_evil RitualEffectSpawnWard:17-60, RitualEffectVeilOfEvil:17-60, AlchemicalWizardryEventHooks:253-320; not tested: vertical range. Assumes a vanilla spawner fires the spawn check (caller not read).
sphere_island RitualEffectSphereCreator:27-137; not tested: slot 1 offset, fluid destination, stored cursor on a second start.
Scenarios assume the port keeps the Java's NBT names (reagentTanks, isActive, demonBloodDuration, meteorID, ticksRemaining). gamerule advance_time is set true because effects gate on worldTime. A scenario of two levels has a copy named '(level 3)', as contract-check counts only covers of the scenario's own level. Writer a's folder was not read, so no comparison with it.

## Resolution

### 2026-12-30T00:10:30Z · @conductor

Writer b's contracts of all 18 ritual_fx_two rituals: 138 scenarios, every outline attribute covered at its own level, validated statically on a scratch copy with 0 problems. Not played in the game.
