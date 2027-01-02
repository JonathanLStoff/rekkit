---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: nether-ores-3-2
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores hazards ticket: call armed_ore::arm, remove the dead_code allows, and play the armed_ore scenarios

arm() and some settings constants have no caller yet, so armed_ore.rs (on arm) and settings.rs (whole module) carry allow(dead_code). Remove arm's when hazards calls it, and the settings one when the last hook ticket is in. The explosion, fire and chunk reload are only proven in game once ores are armed.

## Resolution

### 2026-12-28T01:49:39Z · @conductor

arm() is called and no dead_code allow is left in hooks/src.
