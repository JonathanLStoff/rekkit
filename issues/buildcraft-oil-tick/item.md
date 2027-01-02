---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: oil tick_delay from BuildRustCore.oilModel

the flow speed was not read; the engine default is used

## Comments

### 2026-12-24T23:41:31Z · @conductor

Read in the Java 2026-12-24: oil has the water material, so water's 5 ticks, which is the fluid file's default.
