---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: trade_set/wizard.json must exist before the mod is next run in a world

villager.rs names the trade set thaumrust_3:wizard, which thaumcraft-3-wizard-5 writes. Until then prepare_professions answers 'villager professions refused: UnknownTradeSet', which by the source fails the world's tables. Do wizard-4 and wizard-5 before any play test; wizard-4 cannot see its files load before wizard-5 is done. The same set is used for levels 1 to 5, so its amount should be 1 for one offer at the start and one more per level.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

In the ticket sg-trades-a.
