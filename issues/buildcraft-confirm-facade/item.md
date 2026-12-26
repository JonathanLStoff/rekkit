---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm facade recipe numbers (3 pipes, 6 facades, 8000 MJ) against the Java

The values come from silicon/recipes.rs consts and were not re-read in the Java.

## Comments

### 2026-12-24T23:37:00Z · @conductor

Read in the Java 2026-12-24: ItemFacade 125-135: 3 structure pipes and 1 block, 8000 MJ, 6 facades.
