---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: decide IPipeEntry neighbours and the engine front/wood join rule

IPipeEntry joins item pipes in Java but has no Neighbour variant; engine joins are power-only until TileEngine is read

## Comments

### 2026-12-24T23:41:31Z · @conductor

Read in the Java 2026-12-24: only TileGenericPipe is an IPipeEntry, so it is the pipe case already there.
