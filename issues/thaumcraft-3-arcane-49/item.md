---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: arcane_pressure_plate test the_sprite_follows_the_setting fails and stops agent-gate

mods/thaumrust_3/src/arcane_pressure_plate.rs:267: for powered=true,setting=0 the texture of face up is Null, expected thaumrust_3:block/arcane_pressure_plate_all. The test looks for textures up/down/north/... in the model or its direct parent; the model files or the test must change (cause not looked into).

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
