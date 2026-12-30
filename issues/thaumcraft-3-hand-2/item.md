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

# thaumrust_3: the in-hand thaumometer must not draw the still needle under the turning one

models/item/thaumometer.json has the needle as layer1, right for the inventory. In the hand the original turns only the needle (HandheldItemRenderer#renderThaumometer), so the renderer must replace the whole in-hand model, or items/thaumometer.json must select a base-only model for the hand contexts once it draws the needle. I found no reference to the needle texture in mods/thaumrust_3/src.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket o1-held-thaumometer.
