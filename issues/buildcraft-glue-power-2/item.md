---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: glue for the power pipe actions

The glue must tick each conductive pipe once per server game tick, apply ToPipe and Request to the neighbour on the opposite side, deliver ToMachine to the receiver, and remove the pipe and explode on Explode or when receive returns true.

## Comments

### 2026-12-24T23:33:47Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
