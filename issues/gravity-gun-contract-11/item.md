---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: contract scenario uses the step second_player, which the harness does not know

make agent-gate MOD=gravity_gun fails: scenario 'grabablePlayers 1: a player is lifted': unknown step {"second_player": "gg_other", "at": [4, 0, 3]} (planning/harness.md, Scenario steps). The test-smith rewrites the scenario or the harness gains the step.

## Resolution

### 2026-12-28T17:30:16Z · @conductor

Duplicate of harness-second-player.
