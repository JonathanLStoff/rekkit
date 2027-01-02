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

# thaumrust_3: finish the wisp: wire lib.rs, asset map, checks

The code is written but its hooks are not called from hooks/src/lib.rs, so no wisp scenario can pass and a summoned wisp's Type is overwritten with flux. The lines to add are in target/fleet/progress/thaumcraft-3-wisp.md.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-wire-4.
