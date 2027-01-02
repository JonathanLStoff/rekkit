---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# config: add respawn_with_debuff (respawnWithDebuff) to mods/blood_magic/src/config.rs

player_respawned uses a hard-coded RESPAWN_WITH_DEBUFF = true until the config key exists.
