---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:mobs-render
- mod:thermal_foundation
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thermal-foundation-blizz']
---

# thermal_foundation: Mob client drawing: models and textures

Client drawing for the three mob models and their particle layer from the outline, using the art from assets-mobs. Done: make contract-check clean once the mob tickets close; the render scenario reads the model and texture off the running game.

Size: ~110k tokens.
Read first: spec Model and textures, Movement (`func_70636_d`, same routine in all three, differing only in particles)
Files: mods/thermal_foundation/hooks/src/mobs/render.rs
