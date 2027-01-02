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

# thaumrust_3: agent-gate stops at unformatted files (src/crucible.rs, earlier src/arcane_bore_dig.rs)

cargo fmt --check fails on files owned by other tickets, so the gate's later steps do not run. Format them once those tickets are done and run the gate again.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
