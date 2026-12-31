---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: contract infusion_altar, infusion_crafting: `item replace block .. container.N` uses the Java tile's slot numbers

For the test-smith. The commands put the grid at container.0-8 and the wand at container.10, but gui.slots, click_slot and expect_slot use output 0, wand 1, grid 2-10 (ContainerInfusionWorkbench:17-24), and the engine has one numbering for both. As written, container.0 fills the output slot, so most altar scenarios fail. Change container.0-8 to container.2-10 and container.10 to container.1. The same was reported for arcane_worktable.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
