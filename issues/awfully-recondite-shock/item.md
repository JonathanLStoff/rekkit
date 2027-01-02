---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-6
labels:
- key:assets-items
- mod:thermal_foundation
- role:asset-smith
- step:6
- ticket
blocked_by: ['@thermal-foundation-dust', '@thermal-foundation-ingot', '@thermal-foundation-nugget', '@thermal-foundation-gear', '@thermal-foundation-fuel']
---

# thermal_foundation: Item art: dusts, ingots, nuggets, gears and fuel

Original sprites for the 71 material item ids. Done: make contract-check clean for the material ids; the art scenario reads each sprite in game.

Size: ~120k tokens.
Read first: spec ItemBase materials (`itemMaterial`, tab `tabCommon`, one row per `addItem` / `addOreDictItem` call on `itemMaterial` in `TFItems.preInit`)
Files: mods/thermal_foundation/content/assets/thermal_foundation/textures/items/obsidian_dust.png
