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

# harness: read a tile field (target strength) or accept a mod-owned readout

make contract-check flags 6 hit/lamp scenarios of target as placeholders: strength is only visible through a vanilla redstone wire or lamp, and the checker accepts only mod-owned block states, data or messages. The scenarios are correct per the Java; the gate needs a rule or a read step (scripts/contract_check.py and planning/harness.md).

## Resolution

### 2026-12-30T00:42:37Z · @conductor

Not needed: the strength is read as the power of a wire beside the target, with a regex that holds a [. In planning/mods/openblocks.steps.md.
