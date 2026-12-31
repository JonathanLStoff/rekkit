---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 contract wizard_tower: 'every block of the tower is in its place [b]' counts air

It expects 32, 31 and 9 minecraft:air blocks, but the harness's blocks answer lists no air, so it got 0. Its other checks passed.
