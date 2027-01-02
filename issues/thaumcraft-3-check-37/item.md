---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: check that the golem dart is drawn as the original's arrow model

RenderDart draws the vanilla arrow model tinted 0.5/0.5/0.6 and shortened to 0.75. entity_type/golem_dart.json names an item and a search of hooks/src found no golem_dart renderer, so it probably shows as the flat item icon.
