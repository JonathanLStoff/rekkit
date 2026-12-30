---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
---

# ritual: RitualEffectSummonMeteor port must call meteor::launch (glue/meteor.rs) after draining 1000 of each present reagent into Reagents, and set the ritual inactive after a launch

Java RitualEffectSummonMeteor.performEffect: reagent flags from canDrainReagent(…, 1000, true), then func_70106_y on the item and setActive(false). The cost is syphoned per refresh.
