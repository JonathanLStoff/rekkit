---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: setting displayAllFilledTanks for the creative tab

The original has it (default true); src/base/config.rs does not, so the filled tanks are always listed.

## Resolution

### 2026-12-30T09:25:26Z · @conductor

tanks.displayAllFluids decides the search list, as BlockTank.java:102; seen on (decor4) and off (decs3).
