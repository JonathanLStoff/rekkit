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

# thaumrust_3: draw the crucible's fluid surface

glue/blocks/render_essentia.rs is still a stub and nothing draws the water. Crucible::fluid_height and colours in src/crucible.rs give the height and the aspects' colours; the block entity's data is synced to the clients. A render ticket may already cover it.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-blocks-loose.
