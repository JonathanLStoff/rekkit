---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: decide whether literal includes of content/ outside tests are allowed

Item 2 of tc3-fix-rows-build forbids them, but the packager inlines literal paths and the packed crate compiles with the five that remain (listed in the notes). Either accept them and reword the rule to 'no non-literal include path', or ticket their removal.

## Resolution

### 2026-12-29T20:10:53Z · @conductor

Accepted: a literal include path is packed with the bundle (it builds and plays); only a path made by a macro is not. The gate gap is gate-code-includes.
