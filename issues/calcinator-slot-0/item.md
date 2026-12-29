---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# Calcinator slot 0 accepts any item, not only a blood orb

TEAlchemicCalcinator.func_94041_b (:273-275) returns true for every slot; only tickProgress checks IBloodOrb (:104). The outline and features say slot 0 takes only blood orbs.
