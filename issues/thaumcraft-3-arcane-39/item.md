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

# thaumrust_3: arcane ear lit top: extract ss_core.png#60 and use it for powered=true

While redstoneSignal > 0 the ear's top is sprite 60 (BlockWoodenDevice#a:72-76, renderer :73-75). The sprite was never extracted; the blockstate needs a powered=true variant with it.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-models-b.
