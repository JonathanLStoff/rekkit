---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: compact-solars-3-2
labels:
- key:solar-hooks-array
- mod:compact_solars
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@compact-solars-blocks', '@compact-solars-rules']
closed: 2026-12-30
---

# compact_solrust: The arrays in the game

Block entity, charging through EU_ITEM, packets out by six sides, screen and sun, slot rule, automation, wrench, setting. Done: every scenario of the three block contracts passes with inrustrialcraft_2 beside it.

Size: ~170k tokens.
Covers: low_voltage_solar_array, medium_voltage_solar_array, high_voltage_solar_array, config
Read first: spec 2.2 Tick, 2.3 On the EU network, 2.4 Screen, 2.5 Automation and saving, 2.6 Settings, 9. Hooks needed, 10. Uses from rekkit_core
Files: mods/compact_solars/hooks/src/lib.rs, mods/compact_solars/hooks/src/glue/mod.rs, mods/compact_solars/hooks/src/glue/array.rs, mods/compact_solars/hooks/src/glue/screen.rs, mods/compact_solars/hooks/src/glue/settings.rs
