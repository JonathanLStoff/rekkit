---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:blocks-ore-generation
- mod:thermal_foundation
- role:content-author
- step:3
- ticket
blocked_by: ['@thermal-foundation-contract-67', '@thermal-foundation-contract-68']
---

# thermal_foundation: Ore generation: vein counts, sizes and heights

Ore generation for every ore in the outline, with the per-ore config switches and default vein sizes. Done: make contract-check clean for ore_generation; its level 1, 3 and 5 scenarios pass, and ores generate in a fresh world.

Size: ~70k tokens.
Covers: ore_generation
Read first: spec World generation & resources, World generation (`assets/thermalfoundation/world/ThermalFoundation-Ores.json`), Config options (ThermalFoundation.java, `configOptions`)
Java: ThermalFoundation#configOptions
Files: mods/thermal_foundation/content/data/thermal_foundation/worldgen/ore_generation.json, planning/mods/thermal_foundation.contract/ore_generation.json
