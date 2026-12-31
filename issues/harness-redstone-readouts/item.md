---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# harness: redstone readouts count as placeholders

contract-check flags scenarios that read only a vanilla wire or lamp next to the mod's block (same gate issue as openblocks target). The expectations come from the Java; the gate needs a rule or a readout step.

## Resolution

### 2026-12-30T00:42:36Z · @conductor

Checked in contract_check.py: a neighbour's reading counts when its regex holds a [, as in redstone_lamp.*lit[^a-z]+true. In planning/mods/openblocks.steps.md.
