---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: glue must map slot 0 item to Kind, store Act::Write blueprints in the library and clear slot 0

architect.rs returns the blueprint; TileArchitect.createBpt stores it via getBptRootIndex with lastBptId de-duplication, which the glue owns.

## Comments

### 2026-12-24T23:33:47Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
