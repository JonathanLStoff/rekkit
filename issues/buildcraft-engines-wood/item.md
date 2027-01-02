---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-engine-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
blocked_by: ['@buildcraft-mj-power']
closed: 2026-12-24
closed_by: claude
---

# buildrust: Engines: wood, stone, iron; heat and iron fuel

Engine rules on the power provider. Wood: 1000 MJ, receive 50, +1 per 20 ticks when redstone-powered, explosion range 1. Stone: 10000 MJ, extract 100, receive 200, range 4, burns one fuel item at 1 MJ per tick. Iron: 100000 MJ, extract 500, receive 2000, range 8, heat with 100000 max, coolant threshold 49000, fuel tables (lava 1.0 burn 20000; oil 1000 mB 3.0 burn 20000; Fuel 1000 mB 6.0 burn 100000). Stage colours from energy or heat percent. Done: scenarios for engine_wood, engine_stone, engine_iron, engine_heat and iron_engine_fuel pass at their levels.

Size: ~120k tokens.
Covers: engine_wood, engine_stone, engine_iron, engine_heat, iron_engine_fuel
Read first: spec 2.1 Energy System: Minecraft Joules (MJ), 7.2 Machines & Engines
Java: EngineWood, EngineStone, EngineIron, TileEngine#g
Files: mods/buildrust/src/energy/mod.rs, mods/buildrust/src/energy/engine.rs, mods/buildrust/src/energy/iron.rs
