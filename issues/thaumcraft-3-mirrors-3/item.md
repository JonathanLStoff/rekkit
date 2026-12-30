---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: mirrors show about 4 motes on decreased particles, not 3

Low. ClientProxy#particleCount:566-572 gives 3 on decreased. Counting on the client needs a new message, whose arm goes in hooks/src/glue/net.rs (not in this ticket's paths), and the engine would still drop a third of what a client adds (add_particle applies the setting), leaving about 2. Exact only with a way to add a particle past the setting.

## Resolution

### 2026-12-28T22:55:59Z · @conductor

Taken into the contract, or noted.
