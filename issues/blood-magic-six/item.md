---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-inscription-tools
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-activation', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
---

# blood_magic: Six elemental inscription tools

Six inscription tools, ScribeTool with the element argument: water 1, fire 2, earth 3, dusk 5, dawn 6 (air's argument not read in the outline: check the Java). Each sets its element on the ritual stone as the Java does. Hook in ritual_items.rs. Done: make contract-check clean for the six ids; scenarios pass at their levels.

Size: ~150k tokens.
Covers: elemental_inscription_tool_water, elemental_inscription_tool_fire, elemental_inscription_tool_earth, elemental_inscription_tool_air, elemental_inscription_tool_dusk, elemental_inscription_tool_dawn
Read first: spec Blood Magic: item registry (slice: items)
Java: ScribeTool
Files: mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/ritual_items.rs
