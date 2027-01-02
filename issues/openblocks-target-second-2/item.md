---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks target: second-collision rule is not the only hit path

BlockTarget#func_149670_a counts a second collision in a row, but TileEntityTarget#predictOtherProjectiles calls onTargetHit every tick for any projectile whose ray meets the board. Confirm in the port which path the live game takes before the port copies the rule.

## Resolution

### 2026-12-30T00:42:35Z · @conductor

Checked: predictOtherProjectiles selects only EXTRA_PROJECTILE_CLASSES, which holds Flan's Mod's bullet alone. An arrow scores by collision only. Decision 10.
