---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# arcane_worktable and arcane_crafting contracts: container.N in commands must use the menu's slot order

The scenarios use click_slot/expect_slot 300 output, 301 wand, 302-310 grid, which is ContainerArcaneWorkbench:16-23 and gui.slots, but `item replace block ... container.N` and `execute if items block ... container.N` use TileArcaneWorkbench's indices (0-8 grid, 9 output, 10 wand). In the engine both are the same index. For the test-smith: container.0-8 becomes container.2-10 and container.10 becomes container.1. infusion_altar lists its slots in the same output, wand, grid order, so check its commands too.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
