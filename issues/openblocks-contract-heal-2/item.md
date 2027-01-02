---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks contract heal: both L3 scenarios use the damage step, which heals the player again and sets creative

The trace shows instant_health and creative mode straight after it. Use {"command": "damage @s 10 minecraft:generic"} in survival instead. Contracts that contain a damage step and may have the same fault: crane_backpack, crayon_glasses, explosive, last_stand, pencil_glasses, serious_glasses, technicolor_glasses.

## Resolution

### 2026-12-30T04:06:40Z · @conductor

Corrected and played.
