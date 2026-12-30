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

# thaumrust_3: research_table_screen must draw the aspects, buttons and tooltips

glue/blocks/research_table_screen.rs is empty. Its register must call research_table::look_with, read Shown::from_data(event.data) and ask button_usable; until then the screen shows only its panel and slots, though its two buttons already take clicks.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-wire-5.
