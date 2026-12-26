---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: refinery runs only with 25 MJ (contract activation), Java gates on recipe energy 12

the contract says needs 25 MJ to run, so tick gates on Power::works; the Java checks stored >= recipe.energy (12). Human to confirm which one the port keeps

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: 12 MJ, the recipe's energy, is all it checks. The outline now says so.
