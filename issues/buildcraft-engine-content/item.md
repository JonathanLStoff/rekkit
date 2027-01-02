---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-engine-content
- mod:buildrust
- role:content-author
- step:3
- ticket
closed: 2026-12-24
closed_by: claude
---

# buildrust: Engine content: three engine blocks

Block JSON for engine_wood (Redstone Engine), engine_stone (Stirling Engine, name from the language file) and engine_iron (Combustion Engine): facing, no GUI on wood, GUI ids 21 stone and 20 iron, face sprites per the contracts. Contracts give shape, face sprites, GUI slots and a scenario per attribute. Done: make contract-check clean for engine_wood, engine_stone and engine_iron.

Size: ~80k tokens.
Covers: engine_wood, engine_stone, engine_iron
Read first: spec 6.1 Blocks
Java: BlockEngine, RenderEngine#inventoryRender
Files: mods/buildrust/content/data/buildrust/horizon/block/engine_wood.json, mods/buildrust/content/data/buildrust/horizon/block/engine_stone.json, mods/buildrust/content/data/buildrust/horizon/block/engine_iron.json, planning/mods/buildrust.contract/engine_wood.json, planning/mods/buildrust.contract/engine_stone.json, planning/mods/buildrust.contract/engine_iron.json
