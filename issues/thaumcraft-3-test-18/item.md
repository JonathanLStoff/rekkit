---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a test that every recipe id of the book has a file

The book.rs tests call missing() with a stand-in for the loaded ids, so 25 misnamed golem files passed. Call it with the ids under content/data/thaumrust_3/recipe.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
