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

# thaumrust_3: the wand that turns a golem back into its item must write its data with use_items::placer_data

The contracts compare custom_data={core:2} exactly, with an int. bridge::set_custom_data writes new entries as text, so it would fail them and the item would not stack. glue::items::use_items::placer_data(core, &accessories) gives the right compound (None for a plain placer) and has no caller yet. The scenarios with a golem taken back by the wand (keeps its core, Top Hat, accessories) need this.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket it-wand-service.
