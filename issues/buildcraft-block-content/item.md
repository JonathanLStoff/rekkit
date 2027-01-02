---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-content-blocks
- mod:buildrust
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@buildcraft-engine-content']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Block content: every block but the engines and pipes

A data table in mods/buildrust/gen_blocks.py that writes, through mods/buildrust/gen_lib.py as gen_engines.py does, the block or item JSON, blockstates, models, loot tables, English names and planning/mods/buildrust.contract/<id>.json of: advanced_crafting_table, architect_table, assembly_table, auto_workbench, blueprint_library, bucket_fuel, bucket_oil, builder, eternal_spring, filler, frame, fuel, hopper, laser, marker, mining_pipe, mining_well, oil_flowing, oil_still, path_marker, pump, quarry, refinery, tank. The art is already sliced in content/assets/buildrust/textures. Done: make contract-check reports only scenario problems for these ids.

Size: ~200k tokens.
Covers: advanced_crafting_table, architect_table, assembly_table, auto_workbench, blueprint_library, bucket_fuel, bucket_oil, builder, eternal_spring, filler, frame, fuel, hopper, laser, marker, mining_pipe, mining_well, oil_flowing, oil_still, path_marker, pump, quarry, refinery, tank
Read first: spec 6.1 Blocks, 6.2 Items
Files: mods/buildrust/gen_blocks.py

## Comments

### 2026-12-24T22:13:04Z · @content-author

[content-author] partial: gen_blocks.py written for quarry, pump, tank, laser; the other 19 blocks not written (no Java reads for sprites, hardness, shape or recipes).
Files: mods/buildrust/gen_blocks.py, planning/mods/buildrust.contract/quarry.json, planning/mods/buildrust.contract/pump.json, planning/mods/buildrust.contract/tank.json, planning/mods/buildrust.contract/laser.json
COUNTS: 4 blocks, 0 items, 0 recipes, 0 loot tables written by hand (block() writes loot tables). CHECK: pack_mod --check-only passes; check-mods not run. Contract faces: pump passes with 'all' plus up/down; quarry, tank and laser still report faces not in contract, and content-gen writes no models for them. Only the 'has no scenario' findings remain for these ids, per the coordinator's correction, and attributes= was removed. Sprites read from the brief and viewed for 039, 098, 099 only. Tank 97 variant and the lower face of the mining well not written. Not read: 19 blocks' Java (sprites, hardness, shape, recipes); obfuscated method names needed a#-style lookup and the texture method was not found for oil, frame, marker, filler, builder, architect. Inferred: none beyond the brief's obfuscated names.

### 2026-12-24T22:13:04Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-24T22:18:29Z · @conductor

gen_blocks.py writes 20 blocks from the Java; no look, shape or recipe problem left. Oil and its buckets go with the oil tickets. The mod must draw the hopper's funnel and the refinery's magnets.
