---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm spec: a cart's kind, fuse and primed flag live in the attachment rustbm:explosive_cart, not in entity NBT

spec (planning/mods/icbm.md): the attribute 'persistence: kind saved as haoMa, fuse as yinXin, primed as isPrimed' names NBT keys that are not in entity NBT; rewrite it as the attachment rustbm:explosive_cart (kind, fuse, primed), then the scenario title follows.
