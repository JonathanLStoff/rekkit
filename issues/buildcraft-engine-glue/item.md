---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-engine-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-engines-wood', '@buildcraft-engine-content', '@buildcraft-mj-power']
closed: 2026-12-24
closed_by: claude
---

# buildrust: Engine glue: tick, wrench, redstone, GUIs, output

Engine block entity tick on the engine logic, wrench switches orientation to a powered face, redstone change re-checks power, right-click opens GUI 21 (stone) or 20 (iron), break removes contents, output pushes into the receptor at progress 0.5. Fluid and fuel slots as the contract. Done: contract-check clean for the three engines; their L2, L3 and L4 scenarios pass.

Size: ~150k tokens.
Covers: engine_wood, engine_stone, engine_iron
Read first: spec 2.1 Energy System: Minecraft Joules (MJ), 5. Hazards and Hooks
Java: TileEngine#g, BlockEngine, GuiEngine
Files: mods/buildrust/hooks/src/glue/energy.rs
