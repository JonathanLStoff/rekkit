---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# outline: xp part fluid key does not match the jar

planning/mods/openblocks.parts/xp.md names fluid_type.openblocks.xpjuice; the jar has fluid.OpenBlocks.xpjuice. Both keys are in en_us.json.

## Resolution

### 2026-12-30T00:47:18Z · @conductor

Settled: fluid.openblocks.xpjuice, as thermal_expansion names its fluids; the text is the jar's.
