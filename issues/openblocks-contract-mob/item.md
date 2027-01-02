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

# openblocks contract mob_blacklist: set the difficulty to easy first

The scenario summons minecraft:zombified_piglin in Peaceful, where the game refuses it. Add {"command": "difficulty easy"} as the first step.

## Resolution

### 2026-12-30T03:10:16Z · @conductor

Corrected: the scenario sets difficulty easy first; it passes.
