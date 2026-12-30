---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: redstone dust does not turn to the arcane bore and its base

Medium. Owner: hook-engineer. hooks/src/glue/blocks/arcane_bore.rs:83 (impl BlockPart for Bore) and arcane_bore_base.rs:38 (Base) have no should_redstone_wire_connect_to. Java BlockWoodenDevice#canConnectRedstone:365-371 is true for meta 4 and 5, so dust that runs past a bore or base bends to it and powers it. In the port only dust that already points at them does, so an original layout can leave the bore off. Fix: the same method as arcane_levitator.rs:131-137 on both blocks, with a contract scenario: a dust line passing beside the base starts the bore.

## Resolution

### 2026-12-28T21:57:38Z · @conductor

In tc3-washed-away / tc3-bore-dust.
