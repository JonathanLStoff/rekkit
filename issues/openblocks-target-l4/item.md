---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks target: L4 mentions bluewire, OpenBlocks has none

The lamp or door gets vanilla redstone power from BlockTarget#func_149709_b and func_149748_c. 'bluewire' is a RedPower block; the attribute should read 'a neighbouring redstone lamp or door'.

## Resolution

### 2026-12-30T00:42:35Z · @conductor

Corrected in redstone.features.json: a neighbouring redstone lamp. Decision 10.
