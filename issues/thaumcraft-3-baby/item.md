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

# thaumrust_3: a baby angry zombie should drop nothing (content-author)

Severity low: finalize in mobs/zombies.rs makes no babies, so only a command or NBT gives one. In 1.4.7 a child drops no loot (vanilla behaviour from knowledge, not in the archive). Port: neither angry_zombie.json nor giant_angry_zombie.json has a condition on age, and zombies.rs has no drops hook. Not checked: whether the engine itself skips a baby's loot. Fix if it does not: a not-baby condition on every pool.

## Resolution

### 2026-12-28T21:27:42Z · @conductor

In tc3-mob-tags, the split reviews, or corrected in the contracts.
