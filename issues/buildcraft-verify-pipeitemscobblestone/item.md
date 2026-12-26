---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: verify PipeItemsCobblestone readjustSpeed and PipeTransportItems allowBouncing in the Java

java-show could not resolve these members; the port assumes default speed for cobblestone and bouncing on dead ends.

## Comments

### 2026-12-24T23:37:02Z · @conductor

Read in the Java 2026-12-24: cobblestone has no speed rule of its own; only iron pipes bounce, as routing.rs has it.
