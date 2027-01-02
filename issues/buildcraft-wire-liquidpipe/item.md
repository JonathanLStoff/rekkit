---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: wire LiquidPipe into the eight liquid pipe blocks

liquid.rs has the flow logic but no block calls it: the glue must build a Setup, implement Around, apply Action::Push and Action::Drain, and call charge before tick, then pass contract-check and the level 3 flow-rate scenarios.

## Comments

### 2026-12-24T23:33:50Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
