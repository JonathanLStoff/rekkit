---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: glue must implement Around (beside, lit) and Nearby (wire) and call Gate::resolve, Gate::tick and Wires::update per tick

The new gate, wire and pulser modules are pure; the pipe tile must answer the trait methods from the world (isNearbyTriggerActive, neighbour tiles, isWireConnectedTo via wire_joins) and apply the returned Resolved, Pulse and Spread. Not my file.

## Comments

### 2026-12-24T23:33:46Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
