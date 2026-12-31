---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: downright-abject-wax
labels:
- mod:forestry
- step:1
closed: 2026-12-28
closed_by: conductor
---

# forustry spec slice: alveary

## Description

Part mode on the slice alveary: files in target/fleet/parts/forestry_slices/alveary.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:23:50Z · @spec-writer

[spec-writer] done: Forustry alveary slice written: 3x3x3 multiblock, 8 part blocks, climate sums, swarmer and sieve rules, 10 tickets; make fleet-tickets CHECK=1 has no alveary problems (remaining problems are other slices').
Files: planning/mods/forestry.parts/alveary.md, planning/mods/forestry.parts/alveary.features.json, planning/mods/forestry.tickets/alveary.json
COUNTS: 8 blocks (alveary_plain, alveary_entrance, alveary_swarmer, alveary_fan, alveary_heater, alveary_hygroregulator, alveary_stabiliser, alveary_sieve), 0 items, 0 features, 1 multiblock (alveary), 10 tickets (6 test-smith contract tickets: alveary-contract-1/1b/2/2b/3/3b, each block in contract and contract_b; 4 build tickets: alveary-structure, alveary-swarmer, alveary-sieve, alveary-climate), about 920k tokens aimed. KEYS OF OTHER SLICES in after: bee_housing-beekeeping-logic (controller bee inventory, beekeeping logic, BeeManager queen/mated/inducers), engines-powered-base (fan and heater RF). CORE: rekkit_core::multiblock needs, for this structure: a per-cell layer predicate (top layer and centre plain-only, shell any part) and hook points for the layer above (wood bottom slabs over the 3x3) and the 5x5 air ring at top height (non-opaque); HollowCuboid with shell_ids and interior_ids covers the cube but not those external rings. Exact size 3x3x3 only (min equals max). UNREAD (flagged in the spec, read in the ticket that needs them): TileAlveary.getGui/getContainer body; allowsAutomation bodies of TileAlvearyPlain and the sieve; BlockStructure base texture function; the tank widget size; EnumTemperature and EnumHumidity thresholds; the bee logic's multiplication of modifiers (stabiliser 0.0 depends on it); BeeManager.inducers values; HiveDecorator.genHive and HiveDescriptionSwarmer; EnergyManager side rules and the meaning of its constructor arguments (1000, 2000 taken as capacity and max transfer); the controller's getHealthScaled (health meter value); InventoryAdapterTile sides. Process note: the spec-writer ran past its 18-turn write mark (about 27 calls) because the Java needed several batches; the files were written once and not reread. Lang keys for the messages are listed, not the English text. Open questions: the swarmer's Hive placement uses the bee slice's wild hive code (not read).

## Resolution

### 2026-12-28T07:23:50Z · @conductor

Forustry alveary slice written: 3x3x3 multiblock, 8 part blocks, climate sums, swarmer and sieve rules, 10 tickets; make fleet-tickets CHECK=1 has no alveary problems (remaining problems are other sli
