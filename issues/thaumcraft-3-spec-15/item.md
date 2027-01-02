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

# thaumrust_3 spec: Shovel of the Earthmover, the struck block costs no wear when not sneaking

ItemElementalShovel:86-124 overrides onBlockDestroyed and returns before super, so only the other blocks of the 3x3 wear it. The spec's 'each costs 1 wear' can be read as 9 for a full 3x3; the Java gives 8.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
