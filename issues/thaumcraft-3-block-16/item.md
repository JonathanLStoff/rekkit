---
created: 2026-12-27
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- block
- mod:thaumrust_3
- step:3
closed: 2026-12-30
closed_by: conductor
---

# thaumrust_3: block cinderpearl

Differs from the original (live 3_look, live 4_open), for domain-builder:
- {'error': 'no face of block [52, 100, 0] is visible from here'}
- {'error': 'no face of block [52, 100, 0] is visible from here'}
- {'error': 'no face of block [52, 100, 0] is visible from here'}

Recheck: make contract-check MOD=thaumrust_3

## Reopen Notes — 2026-12-30

_Add rationale for reopening here._

## Comments

### 2026-12-30T09:32:02Z · @conductor

Differs from the original: see its description

### 2026-12-30T09:33:47Z · @conductor

Not a difference from the original: the stock check looks at a block that is rightly gone. The cinderpearl cannot live on the plot's stone and goes at its next random tick; the Portable Hole's gap closes after 120 ticks. Declared in planning/mods/thaumrust_3.setup.json (covered), with the scenario that proves the same in the right place; same for the shimmerleaf and the two saplings.

## Resolution

### 2026-12-30T10:04:08Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
