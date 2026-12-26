---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: verify the structure pipe id (buildrust:pipe_structure_cobblestone) and the facade item id (buildrust:facade) against the registry

assembly.rs assumes both ids; recipes.rs does not name them, and the facade recipe needs the right pipe id to match a real stack.

## Comments

### 2026-12-24T23:33:50Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
