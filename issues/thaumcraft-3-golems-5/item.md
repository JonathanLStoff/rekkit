---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: golems take fall damage

EntityGolemBase extends pa (EntityGolem), whose fall does nothing. The golems use the zombie template, whose Flags.fall_immune is false (species.rs:1216), and living.rs:1864 reads that flag, not the fall_damage_immune tag. The mod's living_fall hook (hooks/src/lib.rs:463) only calls flux_goo::fall: cancel it there for golems::never(event.kind). Found by reading, not seen in game.

## Resolution

### 2026-12-28T21:37:47Z · @conductor

Scenario taken over, or in tc3-mob-harm.
