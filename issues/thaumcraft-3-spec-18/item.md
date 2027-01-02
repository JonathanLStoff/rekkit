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

# thaumrust_3: spec should give the dart launcher's rate and range, and say that cores do not change them

The section 'Iron golem guardian entity' gives neither. AIDartAttack:12-19 reads golemType in its constructor (20 ticks with the speed core, 16 blocks with perception), but EntityGolemWarrior:12 builds it before setup or loading sets the core, so every guardian in the original gets 30 ticks and 12 blocks. The builder needs to know this; no scenario tests the launcher with a core.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
