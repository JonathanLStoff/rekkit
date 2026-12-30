---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# harness: a second player, to test grabablePlayers

The setting decides whether players can be grabbed; one client cannot show it, so no scenario tests it.

## Comments

### 2026-12-28T17:21:58Z · @conductor

gravity_gun's two grabablePlayers scenarios (settings.json) carry with: harness_second_player_step and a placeholder ctl second-player, so they are skipped, not passed, until a step exists. Until then a person tests grabbing a player.
