---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: fill the research entries' texts from research.xml

Entries in entries_a.rs and entries_b.rs never call .texts(), so name, long_text and popup_text are empty; the map, popup, recipe pages and held notes show them. The part A and B tickets do not list texts. A text search of the thaumcraft-3 issues for research.xml found no ticket for it; close this if one exists under other words.

## Resolution

### 2026-12-28T05:25:38Z · @conductor

Now part of tc3-research-loose-ends.
