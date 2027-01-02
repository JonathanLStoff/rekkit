---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: advanced-machines-2-2
labels:
- key:machines-test-b
- mod:advanced_rustchines
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# advanced_rustchines: Contracts (contract_b): an independent second set

Write the four contract files from the Java and the outline without reading the first set (advanced_rustchines.contract). Fixes of section 8 and the defaults of section 11 count as the original. Done: every attribute covered; make contract-compare runs.

Size: ~120k tokens.
Covers: rotary_macerator, singularity_compressor, centrifuge_extractor, refined_iron_dust
Read first: spec 2.1 Speed, progress and energy, 2.5 Upgrades, 2.3 Supplements (Rotary Macerator), 3. Machines / devices
Java: TileEntityAdvancedMachine#n_, TileEntityAdvancedMachine#operate, TileEntityAdvancedMachine#setOverclockRates, TileEntityRotaryMacerator#getSpecialResultFor
Files: planning/mods/advanced_rustchines.contract_b/rotary_macerator.json, planning/mods/advanced_rustchines.contract_b/singularity_compressor.json, planning/mods/advanced_rustchines.contract_b/centrifuge_extractor.json, planning/mods/advanced_rustchines.contract_b/refined_iron_dust.json

## Comments

### 2026-12-29T22:51:01Z · @test-smith

[test-smith] done: Second, independent contract set written for the three machines and the refined iron dust: 139 scenarios, every outlined attribute covered. contract-compare runs: 19 differences, all fields only the first set gives; none where the two disagree.
Files: planning/mods/advanced_rustchines.contract_b/rotary_macerator.json, planning/mods/advanced_rustchines.contract_b/singularity_compressor.json, planning/mods/advanced_rustchines.contract_b/centrifuge_extractor.json, planning/mods/advanced_rustchines.contract_b/refined_iron_dust.json
COMPARE (make contract-compare MOD=advanced_rustchines): 19 differences, all 'only A says'; no field where the two sets disagree. 'make' exits 1 on them until merged. Each settled for A:
- gui.texts, 3 machines: GuiRotaryMacerator#d, GuiSingularityCompressor#d, GuiCentrifugeExtractor#d: A is right (Inventory at 166-96+2 = 72; format strings from the TileEntity*Extractor/Compressor/Macerator constructors).
- gui.texture, 3 machines: Gui*#a(float,int,int): A is right.
- hardness 2.0, sound metal, 3 machines: BlockAdvancedMachines constructor (c(2.0F), a(i)): hardness read as 2.0; the sound constant is an obfuscated name, metal by its material and the outline.
- tool pickaxe, 3 machines: no harvest level is set in BlockAdvancedMachines' constructor or mod_IC2AdvancedMachines#load; it follows from the iron material (acn.f).
- max_stack 64, 3 machines: ItemAdvancedMachine constructor sets none, so 64: A is right.
- type item, refined_iron_dust: a field of the format, not of the Java.
AGREE on the two earlier misreadings: west/left = row 4 (#64+n), east/right = row 5 (#80+n) for a machine facing north (IC2 BlockMultiID#sideAndFacingToSpriteOffset[4][2]=4, [5][2]=5; the same table is the fallback in mod_IC2AdvancedMachines#load); a click on a begun supplement uses one, clears the count, then does what the click does (ContainerRotaryMacerator#a(int,int,boolean,yw)); with operations left an input the supplement does nothing for has no result, the machine waits and spins down (TileEntityRotaryMacerator#getResultFor).
BEHAVIOUR: read A's scenario names and the steps of 17 of its rotary/compressor scenarios after mine were written: no expectation contradicts mine. Going by A's scenario names and those 17 (its other steps were not read), only B seems to test: shift-click ranges, outputs refusing items by hand, six sides at all four facings, exact 1512 EU, coasting without energy, storage-upgrade control, 22 overclockers, 512 EU against a transformer upgrade, breaking without a pickaxe, wrench turning, right/shift click on the supplement, count begun before any work, split output counting two, rotary's dead charge slot, 7 of 8 copper.
FOR THE CODE TICKETS:
1. NBT names used: energy, speed, progress, eu_capacity, Items; block state facing and active (IC2's port's names).
2. The supplement count is set as soon as a fitting pair lies in slots 0 and 8, with no energy or work at all (canOperate calls getResultFor each tick): a click then already costs one supplement.
3. onFinishedProcessingItem runs once per output filled: a result split over both outputs takes two off the count.
4. The order in a tick matters: charge, operate, can, rates/speed, progress. The spin-down of 4 also applies while it coasts on an item without energy.
5. After the last item the block goes inactive at once at full speed; after a signal is removed it stays active until speed 0.
6. The original's buffer reads 5000 until the machine first runs or takes a packet (setOverclockRates is only called there), 5031 after. Scenarios accept 5000 to 5031 for one redstone dust and 10000 to 10062 for two.
7. Shift-click quirk not in the outline: Container*#a(int) treats every slot under 9 as the machine's; the compressor has 7, so its first two inventory cells never shift into it (they move within the inventory), and the target range 9 to 37 leaves the last hotbar cells out. No scenario tests it; the lead decides.
NOT CHECKED: no scenario was played (there is no port); by the lead's instruction no cargo test, e2e-gen or dry run was run.

## Resolution

### 2026-12-29T22:51:01Z · @conductor

Second, independent contract set written for the three machines and the refined iron dust: 139 scenarios, every outlined attribute covered. contract-compare runs: 19 differences, all fields only the f
