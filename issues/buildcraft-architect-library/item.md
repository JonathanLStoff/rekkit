---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part03-blueprints-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-builder-glue', '@buildcraft-architect-blueprint', '@buildcraft-block-content', '@buildcraft-item-content', '@buildcraft-engine-glue']
closed: 2026-12-24
---

# buildrust: Architect, library, template and blueprint glue: GUIs and item menus

Glue for the architect (tick runs initializeComputing, slots 55,35 and 114,35), the library (four slots, page commands from the GUI) and the template and blueprint item menus. Done: contract-check clean for architect_table, blueprint_library, template and blueprint; their L2 and L4 scenarios pass.

Size: ~150k tokens.
Covers: architect_table, blueprint_library, template, blueprint
Read first: spec 5. Hazards and Hooks, 6.1 Blocks
Java: TileArchitect:271-286, ContainerTemplate:11-27, TileBlueprintLibrary:37-42
Files: mods/buildrust/hooks/src/glue/builders.rs

## Comments

### 2026-12-24T23:33:44Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
