---
created: 2026-12-29
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: decor and enchant use the formulas in base/config.rs

The decor ticket for trophy_drop.rs asks for the same formula again; config::trophy_drop_result and config::last_stand_cost exist already.

## Resolution

### 2026-12-30T22:05:47Z · @conductor

decor and enchant call config::trophy_drop_result and config::last_stand_cost.
