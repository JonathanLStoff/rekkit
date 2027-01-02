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

# thaumrust_3: call bonus::with_contents in the aspect look-up (aspects/derive.rs)

ItemAspects::of returns the table's and recipes' aspects only. getObjectTags:407-476 adds a filled jar's essentia and a potion's effects to every look-up, ingredients included, so of() should pass its result through bonus::with_contents. Its doc comment says they are not in it. Scenarios with potions fail until then.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-java-config.
