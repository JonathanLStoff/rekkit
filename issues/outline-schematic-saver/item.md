---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# outline: schematic saver attribute is wrong

TESchematicSaver#rightClickBlock writes a schematic JSON to config/BloodMagic/schematics; it does not set the save area from the clicked side.
