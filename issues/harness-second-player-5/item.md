---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: gravity-gun
labels: [tooling]
closed: 2026-12-28
closed_by: conductor
---

# harness: a second player for scenarios

planning/mods/gravity_gun.contract/settings.json: "grabablePlayers 1: a player is lifted" and "grabablePlayers 0: a player is not lifted" need a second player in the world ({"second_player": name, "at": [..]}), which the harness does not have. They carry "with": ["harness_second_player_step"], so they are skipped, not passed. Until the step exists, a person must test grabbing a player.

## Resolution

### 2026-12-28T17:21:58Z · @conductor

Duplicate of harness-second-player.
