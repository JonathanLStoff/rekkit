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

# thaumrust_3: golem fez range test fails now and then

glue::entities::golems::gather::tests::the_fez_widens_its_range_to_twelve_blocks failed in one full run of the hooks tests and not in the next. Cause not looked into: perhaps state shared between tests, or another ticket's edit in between.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-golem-loose.
