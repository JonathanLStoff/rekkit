---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# spec: crucible accepts any liquid as water

TileCrucible#fill lets pipes fill an empty crucible with any liquid, which then counts as water. The spec records this; decide whether the port keeps it or takes only water.

## Comments

### 2026-12-27T22:35:16Z · @conductor

Decided: keep the original (any piped liquid counts as water). The port is the original and planning/classic-bug-policy.md lists no fix for it; it is not a crash or a dupe.
