---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: a broken brain in a jar also drops the block itself

planning/mods/thaumrust_3.md, 'Brain in a Jar block entity', says only that its xp drops. BlockJar#getBlockDropped:85-87 falls through to the default drop for meta 1, so the jar item (without xp) drops too. The contract tests it.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
