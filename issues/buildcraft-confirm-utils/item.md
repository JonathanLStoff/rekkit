---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm Utils.liquidFromBlockId amount and amq.E.cm are 1000 mB and still water

BLOCK_MB and WATER are inferred, not read from the Java

## Comments

### 2026-12-24T23:41:31Z · @conductor

Read in the Java 2026-12-24: Utils 302-315: 1000 mB, still water for both water blocks and still lava for both lava blocks.
