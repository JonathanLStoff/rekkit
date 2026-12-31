---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: fix the component names for a golem item's core and accessories in the spec

The spec says only 'its core and accessories as components'. Contract B uses custom_data {core:<0-4>, deco:"<letters HGBFRVP>"}. The other contract writer and the builder need the same names, or the core and accessory scenarios fail for a naming reason.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
