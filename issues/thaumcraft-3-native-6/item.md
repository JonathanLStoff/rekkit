---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: native code that makes a golem placer stack with a core must also set custom_model_data strings[0]

The core overlay is drawn from minecraft:custom_model_data strings[0] ("1" to "4"). The casting wand's reclaim, and anything else that makes a placer with core 1-4, has to set it beside custom_data.core, or the overlay is missing and the stack will not merge with the creative one. Set none for core 0.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket it-wand-service.
