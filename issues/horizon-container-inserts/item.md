---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: thaumcraft-3
labels: [horizon]
---

# horizon: container inserts are not saved; a discarded item entity can still merge

`horizon-ctl container <x> <y> <z> <item> <n>` (insert) does not mark the chunk as changed: six of nine stacks put into a vanilla dispenser were gone after the chunk was unloaded and loaded again, when an autosave fell between the inserts (seen in scenario clay_golem keeps home..., 192 of 576 left). A `data merge block` keeps them. Also: a discarded item entity still ticks, merges with its neighbours and is taken by hoppers until the next sweep (native_leaves_flush), so a mod that takes an item in a hook must set the pickup delay first.
