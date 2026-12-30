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

# thaumrust_3: draw the jar of essentia's fluid at its amount and colour

models/item/jar_of_essentia.json is the warded jar's model with no contents. ItemJarFilledRenderer#renderItem:20-37 draws the fluid (ss_world.png#18, 4..12 wide, from y 1 up by amount/64 x 10 pixels, tinted). Fits thaumcraft-3-jar, whose ticket names the look.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket it-jar-item.
