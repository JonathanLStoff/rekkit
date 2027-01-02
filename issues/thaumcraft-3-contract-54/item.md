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

# thaumrust_3 contract: arcane_worktable and arcane_crafting scenarios fill the wrong slots (container.N)

For the test-smith. The steps `item replace block .. container.N` use the Java tile's numbers (0-8 grid, 9 output, 10 wand), while click_slot/expect_slot 300-310 and gui.slots use the menu's order (ContainerArcaneWorkbench:16-23: output, wand, grid). In the engine both are the same items[N], with no remapping, so both cannot hold. As written, container.0 puts the first ingredient into the output slot. Change container.0-8 to container.2-10, container.9 to container.0 and container.10 to container.1, in both contract files. Any other step that names a slot of the block entity needs the same check.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
