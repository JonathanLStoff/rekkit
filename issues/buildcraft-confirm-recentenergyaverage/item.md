---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm recentEnergyAverage is the mean of the 20-tick ring, set in the base tile

Ledger::average assumes the mean truncated to an int; the field is set outside the methods that were read.

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: the sum over 20 ticks of mj x 100 / 19, as Ledger::average.
