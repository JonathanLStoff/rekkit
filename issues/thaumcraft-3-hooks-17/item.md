---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: hooks/src/lib.rs does not call mound::tick and mound::stopped, so agent-gate fails for every ticket

tc3-mound-feature left worldgen/mound.rs unused because lib.rs is not in its owned paths (see its progress file). The gate treats dead code as an error.

## Resolution

### 2026-12-29T05:12:19Z · @conductor

Done by tc3-mound-feature.
