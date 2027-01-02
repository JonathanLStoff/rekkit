---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: wooden liquid exclusion list (woodenPipe.liquid.exclusion) is not modelled

The original's PipeManager.canExtractLiquids and the config exclusion stop a wooden pipe from pulling from excluded blocks. Not in the pure logic; the glue must pass tank_in_front as false for them.

## Comments

### 2026-12-24T23:37:02Z · @conductor

Read in the Java 2026-12-24: both exclusion lists are empty by default, so nothing is excluded.
