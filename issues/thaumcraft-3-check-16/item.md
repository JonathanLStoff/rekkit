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

# thaumrust_3: check that every recipe of the book is loaded

Once the recipe files and pages.json exist, call book::missing with the real recipe ids, in a test or at load. Today only the keys are checked, not that the files are there. The tin, silver and lead crucible recipes are rightly absent without the metal.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-recipes-rest.
