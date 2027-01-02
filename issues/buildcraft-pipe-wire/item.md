---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-content
- mod:buildrust
- role:content-author
- step:3
- ticket
blocked_by: ['@buildcraft-engine-content']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Pipe, wire, gate and facade content

A data table in mods/buildrust/gen_pipes.py that writes, through mods/buildrust/gen_lib.py as gen_engines.py does, the block or item JSON, blockstates, models, loot tables, English names and planning/mods/buildrust.contract/<id>.json of: pipe, pipe_facade, pipe_gate, pipe_gate_autarchic, pipe_gate_autarchic_diamond_and, pipe_gate_autarchic_diamond_or, pipe_gate_autarchic_gold_and, pipe_gate_autarchic_gold_or, pipe_gate_autarchic_iron_and, pipe_gate_autarchic_iron_or, pipe_gate_diamond_and, pipe_gate_diamond_or, pipe_gate_gold_and, pipe_gate_gold_or, pipe_gate_iron_and, pipe_gate_iron_or, pipe_items_cobblestone, pipe_items_diamond, pipe_items_emerald, pipe_items_gold, pipe_items_iron, pipe_items_obsidian, pipe_items_sandstone, pipe_items_stone, pipe_items_void, pipe_items_wood, pipe_liquids_cobblestone, pipe_liquids_emerald, pipe_liquids_gold, pipe_liquids_iron, pipe_liquids_sandstone, pipe_liquids_stone, pipe_liquids_void, pipe_liquids_wood, pipe_power_gold, pipe_power_stone, pipe_power_wood, pipe_structure_cobblestone, pipe_waterproof, pipe_wire_blue, pipe_wire_green, pipe_wire_red, pipe_wire_yellow. The art is already sliced in content/assets/buildrust/textures. Done: make contract-check reports only scenario problems for these ids.

Size: ~200k tokens.
Covers: pipe, pipe_facade, pipe_gate, pipe_gate_autarchic, pipe_gate_autarchic_diamond_and, pipe_gate_autarchic_diamond_or, pipe_gate_autarchic_gold_and, pipe_gate_autarchic_gold_or, pipe_gate_autarchic_iron_and, pipe_gate_autarchic_iron_or, pipe_gate_diamond_and, pipe_gate_diamond_or, pipe_gate_gold_and, pipe_gate_gold_or, pipe_gate_iron_and, pipe_gate_iron_or, pipe_items_cobblestone, pipe_items_diamond, pipe_items_emerald, pipe_items_gold, pipe_items_iron, pipe_items_obsidian, pipe_items_sandstone, pipe_items_stone, pipe_items_void, pipe_items_wood, pipe_liquids_cobblestone, pipe_liquids_emerald, pipe_liquids_gold, pipe_liquids_iron, pipe_liquids_sandstone, pipe_liquids_stone, pipe_liquids_void, pipe_liquids_wood, pipe_power_gold, pipe_power_stone, pipe_power_wood, pipe_structure_cobblestone, pipe_waterproof, pipe_wire_blue, pipe_wire_green, pipe_wire_red, pipe_wire_yellow
Read first: spec 6.1 Blocks, 6.2 Items
Files: mods/buildrust/gen_pipes.py

## Resolution

### 2026-12-24T22:18:29Z · @conductor

gen_pipes.py writes 22 pipes, gen_items.py the wires, gates and facade. Scenarios come with the glue tickets.
