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

# thaumrust_3: contract_b/crucible.json says an item without aspects is swallowed; the spec's port rule says it is thrown back

The spec's 'Crucible block entity' port rule (2026-12-27) deliberately throws the item back whole. The file's notes still describe the original's behaviour; check whether any of its scenarios does too.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
