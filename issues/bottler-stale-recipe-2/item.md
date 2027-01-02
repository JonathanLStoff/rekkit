---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# Bottler: stale recipe for IFluidContainerItem cans

matches() skips the fluid check for IFluidContainerItem, so a recipe can outlive a change of tank fluid.
