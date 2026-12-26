---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: the filler tile must take the first stack from slots 9..36 and pass the filler's own position to tick

Filler::tick needs the base position, has_stack and the Cell reader from the world; the tile wiring is not in this bead.

## Comments

### 2026-12-24T23:33:46Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
