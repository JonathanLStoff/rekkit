---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: advanced-machines-2-2
labels:
- key:machines-test-a
- mod:advanced_rustchines
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# advanced_rustchines: Contracts (contract): recheck the four files

The spec step wrote these files with a scenario for every attribute. Check every number against the Java and correct what differs. Done: make contract-check names only 'not in the port', make test-gaps names nothing.

Size: ~80k tokens.
Covers: rotary_macerator, singularity_compressor, centrifuge_extractor, refined_iron_dust
Read first: spec 2.1 Speed, progress and energy, 2.5 Upgrades, 2.3 Supplements (Rotary Macerator), 3. Machines / devices
Java: TileEntityAdvancedMachine#n_, TileEntityAdvancedMachine#operate, TileEntityAdvancedMachine#setOverclockRates, TileEntityRotaryMacerator#getSpecialResultFor
Files: planning/mods/advanced_rustchines.contract/rotary_macerator.json, planning/mods/advanced_rustchines.contract/singularity_compressor.json, planning/mods/advanced_rustchines.contract/centrifuge_extractor.json, planning/mods/advanced_rustchines.contract/refined_iron_dust.json

## Comments

### 2026-12-29T22:42:07Z · @test-smith

[test-smith] done: All four contract files compared with the Java. left/right faces were swapped in all three machines (idle and active): fixed. Rotary Macerator gained two attributes with scenarios (a click on a half used supplement uses one up; leftover operations block an input that does not fit). refined_iron_dust was right. contract-check: 4 problems, all 'not in the port'; test-gaps names nothing.
Files: planning/mods/advanced_rustchines.contract/rotary_macerator.json, planning/mods/advanced_rustchines.contract/singularity_compressor.json, planning/mods/advanced_rustchines.contract/centrifuge_extractor.json, planning/mods/advanced_rustchines.features.json, planning/mods/advanced_rustchines.md
Outline lines corrected: 2.3 (click on slot 8), 2.5 (ramp cost saturates from 30 overclockers; buffer room needs i64), 3 (which side is sprite row 4 and 5; shift-click reaches only the first three upgrade slots; the original's side ranges do not refuse insertion into outputs, the port does), 11.3. For the code: compute maxEnergy - energy in i64 and saturate the ramp cost; the supplement click rule belongs to the menu, not to hoppers or commands; a split output counts two supplement operations; charge slot of the Rotary Macerator stays inert (open question 1). The IC2 wrench turning the machine has no attribute: the harness's use step cannot name the clicked side. Shift-click and smoke have no attribute either. Not run: cargo test, e2e-gen, e2e-mod dry run (told to run no suites and edit nothing under mods/); the two new scenarios were never played.

## Resolution

### 2026-12-29T22:42:07Z · @conductor

All four contract files compared with the Java. left/right faces were swapped in all three machines (idle and active): fixed. Rotary Macerator gained two attributes with scenarios (a click on a half u
