---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm the transport powerResistance default

The default 0.05 in transport/power.rs comes from the ticket; the field declaration of PipeTransportPower could not be read with java-show (fields are not members). Confirm it in the decompiled source.

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: PipeTransportPower 31: 0.05.
