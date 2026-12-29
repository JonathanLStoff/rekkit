---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
labels:
- horizon
- mod:rusty_nether_ores
---

# horizon: /kill and /tp do nothing to a mod's general entity

## Description

Seen live on native-050b304 with rusty_nether_ores:armed_ore: /kill answers 'Killed 36 entities' and all 36 are still there, ticking. In the engine, kill_target_in_level and place_teleport_in_level (game/administration/commands/mod.rs) have an empty arm for Target::General. Needed: remove the row (RemovalReason Killed) and place it, as for other entities. Workaround in scenarios: take the armed ore's block away until its fuse is over.
