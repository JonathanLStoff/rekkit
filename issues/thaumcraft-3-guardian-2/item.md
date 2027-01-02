---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: guardian scenarios with a husk find it still alive, and no Visor experience

iron_golem_guardian_entity run: 'without the intelligence core has no switches', 'set to attack players kills a husk but not its owner' and 'kill gives no experience, and a husk's 5 once it wears a Visor' (xp 0, expected 5) all fail as the tagged husk is not dead in time. This ticket changed only damage dealt to golems, not by them, but there is no run without it to compare. Cause not looked into.

## Resolution

### 2026-12-29T05:12:28Z · @conductor

Test fault, corrected: the guardian could not see over the stone it was placed against. All three pass on build 732256509bdf (probe R39).
