---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: declare library.rs in builders/mod.rs

library.rs is written but not in the module tree, so it is neither compiled nor linted; add the module line in mod.rs (owner of that file).

## Comments

### 2026-12-24T23:33:45Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
