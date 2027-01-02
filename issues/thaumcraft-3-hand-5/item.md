---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: deferred
priority: normal
epic: thaumcraft-3
---

# thaumrust_3: a hand mirror can be shift-clicked out of the hand mirror's screen

ContainerHandMirror#b:56 refuses a hand mirror in both directions; ours refuses it only on the way in. Rare, as the slot is sent off within a tick unless the other side keeps it. Needs the horizon hook above.

## Comments

### 2026-12-29T05:20:18Z · @conductor

Deferred: rare, and it needs the engine hook in horizon-menu-quick-2.
