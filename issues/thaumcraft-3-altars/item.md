---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the altar's block entity must call infusion_altar_sources

thaumcraft-3-infusion-7 (glue/blocks/infusion_altar.rs) must call tick, find, take, load and store; until then no altar scenario with aspects can run and the functions are reported as never used. Also settle the slot order: structure.rs has the output at 9, while the contract's GUI lists output and wand first, as the arcane worktable does (output 0, wand 1).

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-wire-5.
