---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# outline: enchant part keys are unlocalized Java names, jar keys are enchantment.*

enchant.md names openblocks.explosive / laststand / flimflam; the jar has enchantment.openblocks.explosive / laststand / flimflam. Both are in en_us.json.

## Resolution

### 2026-12-30T00:47:18Z · @conductor

Settled: the game reads enchantment.openblocks.explosive, last_stand and flim_flam; the texts are the jar's.
