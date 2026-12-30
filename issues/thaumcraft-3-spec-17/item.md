---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec, Iron golem guardian entity: say that the dart rate and range never depend on the core

AIDartAttack's constructor reads golemType for its rate (20 or 30 ticks) and range (16 or 12), but EntityGolemWarrior builds it in a field initialiser while golemType is still 0. The original therefore always uses 30 ticks and 12 blocks; a builder reading only AIDartAttack would port a behaviour the original never shows.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
